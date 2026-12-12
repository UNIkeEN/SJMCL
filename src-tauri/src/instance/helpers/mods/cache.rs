use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Instant, UNIX_EPOCH};

use crate::APP_DATA_DIR;
use crate::instance::models::misc::{LocalModInfo, ModLoaderType};

const CACHE_SCHEMA_VERSION: u32 = 1;
const CACHE_DIR_NAME: &str = "mod_list_cache";
const MAX_MEMORY_ENTRIES: usize = 8;
const MAX_DISK_ENTRIES: usize = 16;

/// Cheap identity of the mods directory contents. Any add/remove/rename/mtime
/// change invalidates the cached metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModFileStamp {
  pub relative_path: PathBuf,
  pub len: u64,
  pub modified_ns: u128,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModListFingerprint {
  pub mods_dir: PathBuf,
  pub loader_type: ModLoaderType,
  pub game_version: String,
  pub files: Vec<ModFileStamp>,
}

struct MemoryEntry {
  fingerprint: ModListFingerprint,
  mods: Vec<LocalModInfo>,
  last_used: Instant,
}

/// In-memory copy of recently scanned mod lists, backed by one JSON file per
/// instance so a restart does not need to parse every jar again.
#[derive(Default)]
pub struct ModListCache {
  entries: Mutex<HashMap<String, MemoryEntry>>,
}

impl ModListCache {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn get(
    &self,
    instance_id: &str,
    fingerprint: &ModListFingerprint,
  ) -> Option<Vec<LocalModInfo>> {
    let mut entries = self.entries.lock().ok()?;

    let stale = entries
      .get(instance_id)
      .is_some_and(|entry| entry.fingerprint != *fingerprint);
    if stale {
      entries.remove(instance_id);
      return None;
    }

    let entry = entries.get_mut(instance_id)?;
    entry.last_used = Instant::now();
    Some(entry.mods.clone())
  }

  pub fn insert(
    &self,
    instance_id: String,
    fingerprint: ModListFingerprint,
    mods: Vec<LocalModInfo>,
  ) {
    let Ok(mut entries) = self.entries.lock() else {
      return;
    };

    if entries.len() >= MAX_MEMORY_ENTRIES && !entries.contains_key(&instance_id) {
      if let Some(oldest) = entries
        .iter()
        .min_by_key(|(_, entry)| entry.last_used)
        .map(|(id, _)| id.clone())
      {
        entries.remove(&oldest);
      }
    }

    entries.insert(
      instance_id,
      MemoryEntry {
        fingerprint,
        mods,
        last_used: Instant::now(),
      },
    );
  }

  pub fn remove(&self, instance_id: &str) {
    if let Ok(mut entries) = self.entries.lock() {
      entries.remove(instance_id);
    }
  }
}

/// Serializes scans so two views opening at once do not parse the same jars twice.
pub struct ModListScanLock(pub tokio::sync::Mutex<()>);

impl Default for ModListScanLock {
  fn default() -> Self {
    Self(tokio::sync::Mutex::new(()))
  }
}

pub fn build_fingerprint(
  mods_dir: &Path,
  loader_type: ModLoaderType,
  game_version: &str,
  paths: &[PathBuf],
) -> ModListFingerprint {
  let mut files = Vec::with_capacity(paths.len());
  for path in paths {
    let Ok(metadata) = std::fs::metadata(path) else {
      continue;
    };
    let modified_ns = metadata
      .modified()
      .ok()
      .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
      .map(|duration| duration.as_nanos())
      .unwrap_or(0);
    files.push(ModFileStamp {
      relative_path: path.strip_prefix(mods_dir).unwrap_or(path).to_path_buf(),
      len: metadata.len(),
      modified_ns,
    });
  }
  files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

  ModListFingerprint {
    mods_dir: mods_dir.to_path_buf(),
    loader_type,
    game_version: game_version.to_string(),
    files,
  }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DiskCacheFile {
  schema: u32,
  fingerprint: ModListFingerprint,
  mods: Vec<LocalModInfo>,
}

fn cache_dir() -> Option<PathBuf> {
  APP_DATA_DIR.get().map(|dir| dir.join(CACHE_DIR_NAME))
}

fn cache_file(instance_id: &str) -> Option<PathBuf> {
  let dir = cache_dir()?;
  let hash = hex::encode(Sha256::digest(instance_id.as_bytes()));
  Some(dir.join(format!("{hash}.json")))
}

pub fn load_from_disk(
  instance_id: &str,
  fingerprint: &ModListFingerprint,
) -> Option<Vec<LocalModInfo>> {
  let path = cache_file(instance_id)?;
  let content = std::fs::read_to_string(path).ok()?;
  let file: DiskCacheFile = serde_json::from_str(&content).ok()?;
  if file.schema != CACHE_SCHEMA_VERSION || file.fingerprint != *fingerprint {
    return None;
  }
  Some(file.mods)
}

/// Writes the cache in the background; failures are non-fatal.
pub fn save_to_disk(instance_id: &str, fingerprint: ModListFingerprint, mods: Vec<LocalModInfo>) {
  let Some(path) = cache_file(instance_id) else {
    return;
  };

  std::thread::spawn(move || {
    let Some(dir) = path.parent() else {
      return;
    };
    if std::fs::create_dir_all(dir).is_err() {
      return;
    }

    let payload = DiskCacheFile {
      schema: CACHE_SCHEMA_VERSION,
      fingerprint,
      mods,
    };
    let Ok(json) = serde_json::to_string(&payload) else {
      return;
    };

    let tmp_path = path.with_extension("tmp");
    if std::fs::write(&tmp_path, json).is_err() {
      return;
    }
    if std::fs::rename(&tmp_path, &path).is_err() {
      let _ = std::fs::remove_file(&tmp_path);
      return;
    }

    prune_disk_cache(dir);
  });
}

pub fn remove(instance_id: &str) {
  if let Some(path) = cache_file(instance_id) {
    let _ = std::fs::remove_file(path);
  }
}

fn prune_disk_cache(dir: &Path) {
  let Ok(entries) = std::fs::read_dir(dir) else {
    return;
  };

  let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
    .filter_map(|entry| {
      let entry = entry.ok()?;
      let modified = entry.metadata().ok()?.modified().ok()?;
      Some((modified, entry.path()))
    })
    .collect();

  if files.len() <= MAX_DISK_ENTRIES {
    return;
  }

  files.sort_by_key(|(modified, _)| *modified);
  for (_, path) in files.iter().take(files.len() - MAX_DISK_ENTRIES) {
    let _ = std::fs::remove_file(path);
  }
}
