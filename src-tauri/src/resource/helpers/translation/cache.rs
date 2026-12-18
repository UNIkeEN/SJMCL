use crate::APP_DATA_DIR;
use crate::resource::models::OtherResourceSource;
use serde::{Deserialize, Serialize};
use sjmcl_types::storage::Storage;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const RESOURCE_TRANSLATION_CACHE_FILE_NAME: &str = "resource_description_translations.json";
pub const RESOURCE_TRANSLATION_CACHE_EXPIRY_HOURS: u64 = 24 * 30;
const LOCAL_MOD_TRANSLATION_CACHE_FILE_NAME: &str = "local_mod_translations.json";
pub const LOCAL_MOD_TRANSLATION_CACHE_EXPIRY_HOURS: u64 = 24 * 30;
const NEGATIVE_CACHE_EXPIRY_HOURS: u64 = 24;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceTranslationsCache {
  #[serde(flatten)]
  pub translations: HashMap<String, ResourceTranslationEntry>,
}

impl ResourceTranslationsCache {
  pub fn cache_key(source: &OtherResourceSource, resource_id: &str) -> String {
    let source = match source {
      OtherResourceSource::CurseForge => "curseforge",
      OtherResourceSource::Modrinth => "modrinth",
      OtherResourceSource::MultiMc => "multimc",
      OtherResourceSource::Unknown => "unknown",
    };

    format!("{}:{}", source, resource_id)
  }
}

impl Storage for ResourceTranslationsCache {
  fn file_path() -> PathBuf {
    APP_DATA_DIR
      .get()
      .unwrap()
      .join(RESOURCE_TRANSLATION_CACHE_FILE_NAME)
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceTranslationEntry {
  #[serde(default)]
  pub translated_name: Option<String>,
  pub translated_description: Option<String>,
  #[serde(default)]
  pub description_translated: bool,
  pub timestamp: u64,
}

impl ResourceTranslationEntry {
  pub fn new(
    translated_name: Option<String>,
    translated_description: Option<String>,
    description_translated: bool,
  ) -> Self {
    Self {
      translated_name,
      translated_description,
      description_translated,
      timestamp: SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs(),
    }
  }

  pub fn is_expired(&self, max_age_hours: u64) -> bool {
    let current_time = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_secs();
    current_time > self.timestamp + (max_age_hours * 60 * 60)
  }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocalModTranslationsCache {
  #[serde(flatten)]
  pub translations: HashMap<String, LocalModTranslationEntry>,
}

impl Storage for LocalModTranslationsCache {
  fn file_path() -> PathBuf {
    APP_DATA_DIR
      .get()
      .unwrap()
      .join(LOCAL_MOD_TRANSLATION_CACHE_FILE_NAME)
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "LocalModTranslationEntryRaw")]
pub struct LocalModTranslationEntry {
  pub translated_name: Option<String>,
  pub translated_description: Option<String>,
  /// True when both lookups failed; retried much sooner than a successful entry.
  pub failed: bool,
  pub timestamp: u64,
}

#[derive(Deserialize)]
struct LocalModTranslationEntryRaw {
  #[serde(default)]
  translated_name: Option<String>,
  #[serde(default)]
  translated_description: Option<String>,
  #[serde(default)]
  failed: Option<bool>,
  timestamp: u64,
}

impl From<LocalModTranslationEntryRaw> for LocalModTranslationEntry {
  fn from(raw: LocalModTranslationEntryRaw) -> Self {
    let failed = raw
      .failed
      .unwrap_or_else(|| raw.translated_name.is_none() && raw.translated_description.is_none());
    Self {
      translated_name: raw.translated_name,
      translated_description: raw.translated_description,
      failed,
      timestamp: raw.timestamp,
    }
  }
}

impl LocalModTranslationEntry {
  pub fn new(translated_name: Option<String>, translated_description: Option<String>) -> Self {
    let failed = translated_name.is_none() && translated_description.is_none();
    Self {
      translated_name,
      translated_description,
      failed,
      timestamp: SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs(),
    }
  }

  pub fn is_expired(&self, max_age_hours: u64) -> bool {
    // A failed lookup should not block retries for the full cache lifetime.
    let max_age_hours = if self.failed {
      NEGATIVE_CACHE_EXPIRY_HOURS
    } else {
      max_age_hours
    };
    let current_time = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap_or_default()
      .as_secs();
    current_time > self.timestamp + (max_age_hours * 60 * 60)
  }
}
