use serde_json::{Value, json};
use sjmcl_types::error::SJMCLError;
use sjmcl_types::error::SJMCLResult;
use sjmcl_types::storage::Storage;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};
use tauri_plugin_http::reqwest;
use tauri_plugin_opener::reveal_item_in_dir;

use crate::download::{has_active_downloads, submit_java_download_group};
use crate::instance::helpers::misc::refresh_instances;
use crate::launcher_config::helpers::graphics::supported_graphics_renderers;
use crate::launcher_config::helpers::java::{
  MojangJavaVersion, build_mojang_java_download_params, get_java_info_from_command,
  get_java_info_from_release_file, get_mojang_java_versions, refresh_and_update_javas,
};
use crate::launcher_config::helpers::misc::ConfigPersist;
use crate::launcher_config::helpers::updater::{
  self, download_target_version, fetch_latest_version,
};
use crate::launcher_config::models::{
  BuildType, GameDirectory, GraphicsApi, JavaInfo, LauncherConfig, LauncherConfigError,
  VersionMetaInfo,
};
use crate::utils::fs::{generate_unique_filename, get_subdirectories};
use crate::utils::string::camel_to_snake_case;

#[tauri::command]
pub fn retrieve_launcher_config(app: AppHandle) -> SJMCLResult<LauncherConfig> {
  let binding = app.state::<Mutex<LauncherConfig>>();
  let state = binding.lock()?;
  Ok(state.clone())
}

#[tauri::command]
pub fn update_launcher_config(app: AppHandle, key_path: String, value: String) -> SJMCLResult<()> {
  let config_binding = app.state::<Mutex<LauncherConfig>>();
  let mut config_state = config_binding.lock()?;
  let key_path = camel_to_snake_case(key_path.as_str());
  config_state.partial_update(&app, &key_path, &value)?;
  drop(config_state);

  // Persist on a short debounce instead of writing the whole file per change.
  app.state::<ConfigPersist>().mark_dirty();
  Ok(())
}

#[tauri::command(async)]
pub fn reset_launcher_config(app: AppHandle) -> SJMCLResult<LauncherConfig> {
  let mut default_config = LauncherConfig::default();
  default_config.setup_with_app(&app)?;

  let binding = app.state::<Mutex<LauncherConfig>>();
  let mut state = binding.lock()?;

  let preserved_fields = &["run_count"];
  state.replace_with_preserved(default_config, preserved_fields);
  state.save()?;
  Ok(state.clone())
}

#[tauri::command]
pub async fn export_launcher_config(
  app: AppHandle,
  client: tauri::State<'_, reqwest::Client>,
) -> SJMCLResult<String> {
  let binding = app.state::<Mutex<LauncherConfig>>();
  let state = { binding.lock()?.clone() };
  match client
    .post("https://mc.sjtu.cn/api-sjmcl/settings")
    .json(&json!({
      "version": app.package_info().version.to_string(),
      "json_data": state,
    }))
    .send()
    .await
  {
    Ok(response) => {
      let status = response.status();
      let json: Value = response
        .json()
        .await
        .map_err(|_| LauncherConfigError::FetchError)?;
      if status.is_success() {
        let code = json["code"]
          .as_str()
          .ok_or(LauncherConfigError::FetchError)?
          .to_string();

        Ok(code)
      } else {
        Err(LauncherConfigError::FetchError.into())
      }
    }
    Err(_) => Err(LauncherConfigError::FetchError.into()),
  }
}

#[tauri::command]
pub async fn import_launcher_config(
  app: AppHandle,
  client: tauri::State<'_, reqwest::Client>,
  code: String,
) -> SJMCLResult<LauncherConfig> {
  match client
    .post("https://mc.sjtu.cn/api-sjmcl/validate")
    .json(&json!({
      "version": app.package_info().version.to_string(),
      "code": code,
    }))
    .send()
    .await
  {
    Ok(response) => {
      let status = response.status();
      let json: serde_json::Value = response
        .json()
        .await
        .map_err(|_| LauncherConfigError::FetchError)?;
      if status.is_success() {
        let new_config: LauncherConfig =
          serde_json::from_value(json).map_err(|_| LauncherConfigError::FetchError)?;
        let binding = app.state::<Mutex<LauncherConfig>>();
        let mut state = binding.lock()?;

        let preserved_fields = &["run_count", "local_game_directories", "extra_java_paths"];
        state.replace_with_preserved(new_config, preserved_fields);
        state.save()?;

        Ok(state.clone())
      } else {
        let message = json["message"]
          .as_str()
          .ok_or(LauncherConfigError::FetchError)?;
        match message {
          "Invalid code" => Err(LauncherConfigError::InvalidCode.into()),
          "Code expired" => Err(LauncherConfigError::CodeExpired.into()),
          "Version mismatch" => Err(LauncherConfigError::VersionMismatch.into()),
          _ => Err(LauncherConfigError::FetchError.into()),
        }
      }
    }
    Err(_err) => Err(LauncherConfigError::FetchError.into()),
  }
}

#[tauri::command]
pub fn reveal_launcher_config() -> SJMCLResult<()> {
  let file_path = LauncherConfig::file_path();
  reveal_item_in_dir(file_path).map_err(SJMCLError::from)
}

#[tauri::command(async)]
pub fn retrieve_custom_background_list(app: AppHandle) -> SJMCLResult<Vec<String>> {
  let custom_bg_dir = app
    .path()
    .resolve::<PathBuf>("UserContent/Backgrounds".into(), BaseDirectory::AppData)?;

  if !custom_bg_dir.exists() {
    return Ok(Vec::new());
  }

  let valid_extensions = ["jpg", "jpeg", "png", "gif", "webp"];

  let file_names: Vec<String> = fs::read_dir(custom_bg_dir)?
    .filter_map(|entry| entry.ok())
    .filter_map(|entry| {
      let file_name = entry.file_name().into_string().ok()?;
      let extension = Path::new(&file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase());

      if extension.is_some() && valid_extensions.contains(&extension.unwrap().as_str()) {
        Some(file_name)
      } else {
        None
      }
    })
    .collect();

  Ok(file_names)
}

#[tauri::command(async)]
pub fn add_custom_background(app: AppHandle, source_src: String) -> SJMCLResult<String> {
  let source_path = Path::new(&source_src);
  if !source_path.exists() || !source_path.is_file() {
    return Ok(String::new());
  }

  // Copy to custom background dir under tauri's pre-defined app_data dir
  let custom_bg_dir = app
    .path()
    .resolve::<PathBuf>("UserContent/Backgrounds".into(), BaseDirectory::AppData)?;

  if !custom_bg_dir.exists() {
    fs::create_dir_all(&custom_bg_dir)?;
  }

  let file_name = source_path.file_name().unwrap();
  let dest_path = generate_unique_filename(&custom_bg_dir, file_name);
  fs::copy(source_path, &dest_path)?;

  Ok(dest_path.file_name().unwrap().to_string_lossy().to_string())
}

#[tauri::command(async)]
pub fn delete_custom_background(app: AppHandle, file_name: String) -> SJMCLResult<()> {
  let custom_bg_dir = app
    .path()
    .resolve::<PathBuf>("UserContent/Backgrounds".into(), BaseDirectory::AppData)?;
  let file_path = custom_bg_dir.join(file_name);

  if file_path.exists() && file_path.is_file() {
    fs::remove_file(&file_path)?;
  }
  Ok(())
}

#[tauri::command]
pub async fn retrieve_java_list(app: AppHandle) -> SJMCLResult<Vec<JavaInfo>> {
  refresh_and_update_javas(&app).await?; // firstly refresh and update
  let binding = app.state::<Mutex<Vec<JavaInfo>>>();
  let state = binding.lock()?;
  Ok(state.clone())
}

#[tauri::command]
pub async fn validate_java(java_path: String) -> SJMCLResult<()> {
  if get_java_info_from_release_file(&java_path)
    .1
    .or_else(|| get_java_info_from_command(&java_path).1)
    .is_some()
  {
    Ok(())
  } else {
    Err(LauncherConfigError::JavaExecInvalid.into())
  }
}

#[tauri::command]
pub async fn fetch_mojang_java_versions(app: AppHandle) -> SJMCLResult<Vec<String>> {
  get_mojang_java_versions(&app).await
}

#[tauri::command]
pub async fn download_mojang_java(app: AppHandle, version: String) -> SJMCLResult<()> {
  let version = version
    .parse()
    .map_err(|_| LauncherConfigError::MojangJavaUnavailable)?;
  let (version, download_params) =
    build_mojang_java_download_params(&app, MojangJavaVersion::Exact(version)).await?;

  submit_java_download_group(app, format!("mojang-java?{}", version), download_params).await?;

  Ok(())
}

#[tauri::command]
pub async fn check_game_directory(app: AppHandle, dir: String) -> SJMCLResult<String> {
  let local_game_directories: Vec<_>;
  {
    let binding = app.state::<Mutex<LauncherConfig>>();
    let state = binding.lock()?;
    local_game_directories = state.local_game_directories.clone();
  }
  let directory = PathBuf::from(&dir);

  if local_game_directories.iter().any(|d| d.dir == directory) {
    return Err(LauncherConfigError::GameDirAlreadyAdded.into());
  }
  if !directory.exists() {
    return Err(LauncherConfigError::GameDirNotExist.into());
  }

  if !refresh_instances(&GameDirectory {
    dir: directory.clone(),
    name: "".to_string(),
  })
  .await
  .unwrap_or_default()
  .is_empty()
  {
    return Ok("".to_string());
  }

  let sub_dirs = get_subdirectories(&directory).unwrap_or_default();
  for sub_dir in sub_dirs.into_iter().filter(|d| {
    matches!(
      d.file_name().and_then(|n| n.to_str()),
      Some(".minecraft") | Some("minecraft")
    )
  }) {
    if !refresh_instances(&GameDirectory {
      dir: sub_dir.clone(),
      name: "".to_string(),
    })
    .await
    .unwrap_or_default()
    .is_empty()
    {
      return Ok(sub_dir.to_str().unwrap().to_string());
    }
  }

  Ok("".to_string())
}

#[tauri::command]
pub async fn clear_download_cache(app: AppHandle) -> SJMCLResult<()> {
  let launcher_config = app.state::<Mutex<LauncherConfig>>();
  if has_active_downloads(&app).await? {
    return Err(LauncherConfigError::HasActiveDownloadTasks.into());
  }

  let cache_path = {
    let config = launcher_config.lock()?;
    config.download.cache.directory.clone()
  };

  std::fs::remove_dir_all(&cache_path).map_err(|_| LauncherConfigError::FileDeletionFailed)?;
  // recreate the cache directory
  std::fs::create_dir_all(&cache_path).map_err(|_| LauncherConfigError::FileDeletionFailed)?;

  Ok(())
}

#[tauri::command]
pub async fn check_launcher_update(app: AppHandle) -> SJMCLResult<VersionMetaInfo> {
  let config_binding = app.state::<Mutex<LauncherConfig>>();
  let (current_version, build_type) = {
    let config_state = config_binding.lock()?;
    (
      config_state.basic_info.launcher_version.clone(),
      config_state.basic_info.build_type.clone(),
    )
  };

  // skip non-release builds, then validate the version is a proper semver
  if build_type != BuildType::Release || semver::Version::parse(&current_version).is_err() {
    return Ok(VersionMetaInfo::default());
  }

  if let Ok(Some((new_version, fname, release_notes, published_at))) =
    fetch_latest_version(&app).await
    && let (Ok(current), Ok(latest)) = (
      semver::Version::parse(&current_version),
      semver::Version::parse(&new_version),
    )
  {
    return Ok(match latest.cmp(&current) {
      std::cmp::Ordering::Greater => VersionMetaInfo {
        version: new_version,
        file_name: fname,
        release_notes,
        published_at,
      },
      std::cmp::Ordering::Equal => VersionMetaInfo {
        version: "up2date".to_string(),
        ..Default::default()
      },
      std::cmp::Ordering::Less => VersionMetaInfo::default(),
    });
  }

  Ok(VersionMetaInfo::default())
}

#[tauri::command]
pub async fn download_launcher_update(app: AppHandle, version: VersionMetaInfo) -> SJMCLResult<()> {
  if version.version.is_empty() || version.version == "up2date" {
    Ok(())
  } else {
    // TODO: handle already downloaded case
    return download_target_version(&app, version.version, version.file_name).await;
  }
}

#[tauri::command]
pub async fn install_launcher_update(
  app: AppHandle,
  downloaded_filename: String,
  restart: bool,
) -> SJMCLResult<()> {
  #[cfg(target_os = "windows")]
  {
    updater::install_update_windows(&app, downloaded_filename, restart).await
  }
  #[cfg(target_os = "macos")]
  {
    updater::install_update_macos(&app, downloaded_filename, restart).await
  }
  #[cfg(target_os = "linux")]
  {
    Ok(()) // No supported
  }
}

#[tauri::command]
pub fn retrieve_supported_graphics_renderers(api: String) -> SJMCLResult<Vec<String>> {
  let api = match api.trim().to_ascii_lowercase().as_str() {
    "opengl" => GraphicsApi::Opengl,
    "vulkan" => GraphicsApi::Vulkan,
    _ => GraphicsApi::Default,
  };

  Ok(supported_graphics_renderers(&api))
}
