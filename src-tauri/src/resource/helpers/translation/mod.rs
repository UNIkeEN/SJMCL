pub mod cache;

use cache::{
  RESOURCE_TRANSLATION_CACHE_EXPIRY_HOURS, ResourceTranslationEntry, ResourceTranslationsCache,
};
use futures::StreamExt;
use sjmcl_types::error::{SJMCLError, SJMCLResult};
use sjmcl_types::storage::Storage;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

use crate::instance::models::misc::LocalModInfo;
use crate::launcher_config::models::LauncherConfig;
use crate::resource::helpers::curseforge::misc::translate_description_curseforge;
use crate::resource::helpers::curseforge::{
  fetch_remote_resource_by_id_curseforge, fetch_remote_resource_by_local_curseforge,
};
use crate::resource::helpers::mod_db::ModDataBase;
use crate::resource::helpers::modrinth::misc::translate_description_modrinth;
use crate::resource::helpers::modrinth::{
  fetch_remote_resource_by_id_modrinth, fetch_remote_resource_by_local_modrinth,
};
use crate::resource::models::{OtherResourceInfo, OtherResourceSource};
use crate::utils::string::contains_chinese;

pub use cache::{
  LOCAL_MOD_TRANSLATION_CACHE_EXPIRY_HOURS, LocalModTranslationEntry, LocalModTranslationsCache,
};

pub async fn add_local_mod_translations(
  app: &AppHandle,
  mod_info: &mut LocalModInfo,
) -> SJMCLResult<()> {
  let file_path = mod_info.file_path.to_string_lossy().to_string();
  let file_name = mod_info.file_name.clone();

  let cached_entry = {
    let translation_cache_state = app.state::<Mutex<LocalModTranslationsCache>>();
    let cache = translation_cache_state.lock()?;

    cache
      .translations
      .get(&file_path)
      .filter(|entry| !entry.is_expired(LOCAL_MOD_TRANSLATION_CACHE_EXPIRY_HOURS))
      .cloned()
  };

  if let Some(entry) = cached_entry {
    log::info!("Using cached translation for mod: {}", file_name);
    mod_info.translated_name = entry.translated_name.clone();
    mod_info.translated_description = entry.translated_description.clone();
    return Ok(());
  }

  // Try both services concurrently and use the fastest successful response
  let modrinth_result = {
    let app_clone = app.clone();
    let file_path_clone = file_path.clone();
    tokio::spawn(async move {
      let file_info = fetch_remote_resource_by_local_modrinth(&app_clone, &file_path_clone).await?;
      let resource_info =
        fetch_remote_resource_by_id_modrinth(&app_clone, &file_info.resource_id).await?;
      Ok::<_, SJMCLError>(resource_info)
    })
  };

  let curseforge_result = {
    let app_clone = app.clone();
    let file_path_clone = file_path.clone();
    tokio::spawn(async move {
      let file_info =
        fetch_remote_resource_by_local_curseforge(&app_clone, &file_path_clone).await?;
      let resource_info =
        fetch_remote_resource_by_id_curseforge(&app_clone, &file_info.resource_id).await?;
      Ok::<_, SJMCLError>(resource_info)
    })
  };

  let (modrinth_res, curseforge_res) = tokio::join!(modrinth_result, curseforge_result);

  // Prefer Modrinth result if both are successful
  let final_result = match (modrinth_res, curseforge_res) {
    (Ok(Ok(modrinth_data)), _) => Some(modrinth_data),
    (_, Ok(Ok(curseforge_data))) => Some(curseforge_data),
    _ => None,
  };

  if let Some(resource_info) = final_result {
    log::info!("Fetched translation for mod: {}", file_name);
    mod_info.translated_name = resource_info.translated_name.clone();
    mod_info.translated_description = resource_info.translated_description.clone();
  }
  Ok(())
}

pub async fn apply_other_resource_enhancements(
  app: &AppHandle,
  resource_info: &mut OtherResourceInfo,
) -> SJMCLResult<()> {
  // Extract data from cache in a limited scope to avoid holding lock across await
  let (translated_name, mcmod_id) = {
    if let Ok(cache) = app.state::<Mutex<ModDataBase>>().lock() {
      let translated_name = if resource_info._type == "mod" {
        cache.get_translated_name(&resource_info.slug, &resource_info.source)
      } else {
        None
      };
      let mcmod_id = cache.get_mcmod_id(&resource_info.slug, &resource_info.source);
      (translated_name, mcmod_id)
    } else {
      (None, None)
    }
  };

  if let Some(name) = translated_name
    && contains_chinese(&name)
  {
    resource_info.translated_name = Some(name);
  }
  if let Some(id) = mcmod_id {
    resource_info.mcmod_id = id;
  }

  if !should_translate_resource_description(app) {
    return Ok(());
  }

  let translation_cache_key =
    ResourceTranslationsCache::cache_key(&resource_info.source, &resource_info.id);
  if let Ok(cache) = app.state::<Mutex<ResourceTranslationsCache>>().lock()
    && let Some(entry) = cache.translations.get(&translation_cache_key)
    && !entry.is_expired(RESOURCE_TRANSLATION_CACHE_EXPIRY_HOURS)
  {
    if let Some(translated_name) = &entry.translated_name
      && resource_info.translated_name.is_none()
    {
      resource_info.translated_name = Some(translated_name.clone());
    }
    if entry.translated_description.is_some() || entry.description_translated {
      resource_info.translated_description = entry.translated_description.clone();
      return Ok(());
    }
  }

  let translated_desc = translate_resource_description(app, resource_info).await?;
  let description_translated = translated_desc
    .as_deref()
    .is_some_and(|desc| !desc.trim().is_empty());

  if let Ok(mut cache) = app.state::<Mutex<ResourceTranslationsCache>>().lock() {
    cache.translations.insert(
      translation_cache_key,
      ResourceTranslationEntry::new(
        resource_info.translated_name.clone(),
        translated_desc.clone(),
        description_translated,
      ),
    );
    let _ = cache.save();
  }

  if let Some(desc) = translated_desc {
    resource_info.translated_description = Some(desc);
  }

  Ok(())
}

pub async fn apply_other_resource_enhancements_concurrently(
  app: &AppHandle,
  list: &mut Vec<OtherResourceInfo>,
) {
  let concurrency = std::thread::available_parallelism()
    .map(usize::from)
    .unwrap_or(4)
    .min(8);

  let mut enhanced = futures::stream::iter(std::mem::take(list).into_iter().enumerate())
    .map(|(index, mut resource_info)| async move {
      let _ = apply_other_resource_enhancements(app, &mut resource_info).await;
      (index, resource_info)
    })
    .buffer_unordered(concurrency)
    .collect::<Vec<_>>()
    .await;

  enhanced.sort_by_key(|(index, _)| *index);
  *list = enhanced
    .into_iter()
    .map(|(_, resource_info)| resource_info)
    .collect();
}

pub fn should_translate_resource_description(app: &AppHandle) -> bool {
  app
    .state::<Mutex<LauncherConfig>>()
    .lock()
    .map(|config| {
      config.general.general.language == "zh-Hans"
        && config.general.functionality.resource_translation
    })
    .unwrap_or(false)
}

async fn translate_resource_description(
  app: &AppHandle,
  resource_info: &OtherResourceInfo,
) -> SJMCLResult<Option<String>> {
  match resource_info.source {
    OtherResourceSource::Modrinth => translate_description_modrinth(app, &resource_info.id).await,
    OtherResourceSource::CurseForge => {
      translate_description_curseforge(app, &resource_info.id).await
    }
    _ => Ok(None),
  }
}

/// Overlay cached translations onto a mod list. Kept cheap: one lock and an
/// in-memory lookup per mod, no I/O.
pub fn apply_cached_local_mod_translations(app: &AppHandle, mod_infos: &mut [LocalModInfo]) {
  let cache_state = app.state::<Mutex<LocalModTranslationsCache>>();
  let Ok(cache) = cache_state.lock() else {
    return;
  };

  for info in mod_infos.iter_mut() {
    let Some(entry) = cache
      .translations
      .get(&info.file_path.to_string_lossy().to_string())
    else {
      continue;
    };
    if entry.is_expired(LOCAL_MOD_TRANSLATION_CACHE_EXPIRY_HOURS) {
      continue;
    }
    info.translated_name = entry.translated_name.clone();
    info.translated_description = entry.translated_description.clone();
  }
}

/// Tracks instances whose translation warmup is already running, so repeatedly
/// opening a page does not spawn duplicate background requests.
#[derive(Default)]
pub struct LocalModTranslationWarmup(Mutex<HashSet<String>>);

impl LocalModTranslationWarmup {
  pub fn try_claim(&self, instance_id: &str) -> bool {
    self
      .0
      .lock()
      .map(|mut set| set.insert(instance_id.to_string()))
      .unwrap_or(false)
  }

  pub fn release(&self, instance_id: &str) {
    if let Ok(mut set) = self.0.lock() {
      set.remove(instance_id);
    }
  }
}

/// Fills the translation cache in the background and notifies the frontend when
/// new entries are available. The mod list itself is returned immediately.
pub fn spawn_local_mod_translation_warmup(
  app: AppHandle,
  instance_id: String,
  targets: Vec<(PathBuf, String)>,
) {
  let pending: Vec<(PathBuf, String)> = {
    let cache_state = app.state::<Mutex<LocalModTranslationsCache>>();
    let Ok(cache) = cache_state.lock() else {
      app
        .state::<LocalModTranslationWarmup>()
        .release(&instance_id);
      return;
    };

    targets
      .into_iter()
      .filter(|(path, _)| {
        cache
          .translations
          .get(&path.to_string_lossy().to_string())
          .is_none_or(|entry| entry.is_expired(LOCAL_MOD_TRANSLATION_CACHE_EXPIRY_HOURS))
      })
      .collect()
  };

  if pending.is_empty() {
    app
      .state::<LocalModTranslationWarmup>()
      .release(&instance_id);
    return;
  }

  tokio::spawn(async move {
    // Each lookup performs two remote requests and reads the jar twice, so keep
    // this deliberately small to avoid starving the UI or the disk.
    let concurrency = std::thread::available_parallelism()
      .map(|count| count.get().clamp(1, 2))
      .unwrap_or(1);

    let mut stream = futures::stream::iter(pending.into_iter().map(|(file_path, file_name)| {
      let app = app.clone();
      async move {
        let mut info = LocalModInfo {
          file_path,
          file_name,
          ..Default::default()
        };
        add_local_mod_translations(&app, &mut info).await.ok()?;
        Some(info)
      }
    }))
    .buffer_unordered(concurrency);

    // Store and publish each finished translation right away so an open page
    // can patch the affected rows instead of waiting for the whole warmup.
    let mut completed = 0usize;
    while let Some(Some(info)) = stream.next().await {
      completed += 1;
      let file_path = info.file_path.to_string_lossy().to_string();
      if let Ok(mut cache) = app.state::<Mutex<LocalModTranslationsCache>>().lock() {
        cache.translations.insert(
          file_path.clone(),
          LocalModTranslationEntry::new(
            info.translated_name.clone(),
            info.translated_description.clone(),
          ),
        );
      }
      let _ = app.emit(
        "instance:local-mods-translated",
        serde_json::json!({
          "instanceId": instance_id,
          "translations": [{
            "filePath": file_path,
            "translatedName": info.translated_name,
            "translatedDescription": info.translated_description,
          }],
        }),
      );
    }

    if completed > 0
      && let Ok(mut cache) = app.state::<Mutex<LocalModTranslationsCache>>().lock()
    {
      let _ = cache.save();
    }

    app
      .state::<LocalModTranslationWarmup>()
      .release(&instance_id);
    // Give the page a moment to register its listener after the list response,
    // then let it reconcile once so nothing emitted earlier is missed.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let _ = app.emit(
      "instance:local-mods-translated",
      serde_json::json!({ "instanceId": instance_id }),
    );
  });
}
