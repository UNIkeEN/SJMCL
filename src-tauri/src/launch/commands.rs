use sjmcl_types::error::SJMCLResult;
use sjmcl_types::storage::load_json_async;
use std::collections::HashMap;
use std::fs;
use std::io::BufReader;
use std::io::prelude::*;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Mutex, mpsc};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager, State};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::account::helpers::misc::get_selected_player_info;
use crate::account::helpers::offline::yggdrasil_server::YggdrasilServer;
use crate::account::helpers::{authlib_injector, microsoft};
use crate::account::models::PlayerType;
use crate::download::submit_download_group;
use crate::instance::helpers::client_json::{McClientInfo, replace_native_libraries};
use crate::instance::helpers::misc::{
  get_instance_game_config, get_instance_native_libraries_dir, get_instance_subdir_paths,
};
use crate::instance::models::misc::{Instance, InstanceError, InstanceSubdirType, ModLoaderStatus};
use crate::launch::helpers::command_generator::{
  LaunchCommand, export_full_launch_command, generate_launch_command,
};
use crate::launch::helpers::file_validator::{
  extract_native_libraries, get_invalid_assets, get_invalid_library_files, prepare_legacy_assets,
};
use crate::launch::helpers::graphics_handler::{
  build_graphics_environment_variables, parse_environment_variables,
};
use crate::launch::helpers::jre_selector::select_java_runtime;
use crate::launch::helpers::log_parser::parse_crash_report_path_from_log;
use crate::launch::helpers::misc::get_separator;
use crate::launch::helpers::process_monitor::{
  kill_process, monitor_process, set_process_priority,
};
use crate::launch::helpers::security::freetype::prepare_freetype_security_libraries;
use crate::launch::models::{LaunchError, LaunchingState};
use crate::launcher_config::helpers::java::refresh_and_update_javas;
use crate::launcher_config::models::{FileValidatePolicy, LauncherConfig, LauncherVisiablity};
use crate::resource::helpers::misc::get_source_priority_list;
use crate::utils::fs::create_zip_from_dirs;
use crate::utils::logging::get_launcher_log_path;
use crate::utils::shell::{execute_command_line, split_command_line};
use crate::utils::window::create_webview_window;

#[cfg(target_os = "windows")]
use crate::launch::helpers::file_validator::get_invalid_windows_mesa_loader_file;

// Step 1: select suitable java runtime environment.
#[tauri::command]
pub async fn select_suitable_jre(
  app: AppHandle,
  instance_id: String,
  instances_state: State<'_, Mutex<HashMap<String, Instance>>>,
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
) -> SJMCLResult<()> {
  let instance = instances_state
    .lock()?
    .get(&instance_id)
    .ok_or(InstanceError::InstanceNotFoundByID)?
    .clone();
  let game_config = get_instance_game_config(&app, &instance);

  let client_path = instance
    .version_path
    .join(format!("{}.json", instance.name));
  let client_info = load_json_async::<McClientInfo>(&client_path).await?;

  refresh_and_update_javas(&app).await?;

  let selected_java = select_java_runtime(
    &app,
    Some(&game_config.game_java),
    &instance,
    client_info
      .java_version
      .as_ref()
      .map_or(0i32, |v| v.major_version),
  )
  .await?;

  let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
  let mut launching = launching_queue_state.lock()?;
  launching.push(LaunchingState {
    id: timestamp,
    game_config,
    client_info,
    selected_java,
    selected_instance: instance,
    ..LaunchingState::default()
  });

  Ok(())
}

// Step 2: extract native libraries, validate game and dependency files, and prepare legacy game assets (if needed).
#[tauri::command]
pub async fn validate_game_files(
  app: AppHandle,
  launcher_config_state: State<'_, Mutex<LauncherConfig>>,
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
) -> SJMCLResult<()> {
  let (instance, mut client_info, game_config, selected_java) = {
    let mut launching_queue = launching_queue_state.lock()?;
    let launching = launching_queue
      .last_mut()
      .ok_or(LaunchError::LaunchingStateNotFound)?;
    launching.current_step = 2;
    (
      launching.selected_instance.clone(),
      launching.client_info.clone(),
      launching.game_config.clone(),
      launching.selected_java.clone(),
    )
  };
  let workaround = game_config.advanced.workaround.clone();

  if instance.mod_loader.status != ModLoaderStatus::Installed {
    return Err(LaunchError::ModLoaderNotInstalled.into());
  }
  if instance
    .optifine
    .as_ref()
    .is_some_and(|optifine| optifine.status != ModLoaderStatus::Installed)
  {
    return Err(LaunchError::OptifineNotInstalled.into());
  }

  replace_native_libraries(&app, &mut client_info, &instance, &selected_java.arch)
    .await
    .map_err(|_| InstanceError::ClientJsonParseError)?;

  let dirs = get_instance_subdir_paths(
    &app,
    &instance,
    &[
      &InstanceSubdirType::Root,
      &InstanceSubdirType::Libraries,
      &InstanceSubdirType::Assets,
    ],
  )
  .ok_or(InstanceError::InstanceNotFoundByID)?;
  let [root_dir, libraries_dir, assets_dir] = dirs.as_slice() else {
    return Err(InstanceError::InstanceNotFoundByID.into());
  };
  let priority_list = {
    let launcher_config = launcher_config_state.lock()?;
    get_source_priority_list(&launcher_config)
  };

  // Security updates are mandatory even if normal game file validation is disabled.
  let security_downloads = prepare_freetype_security_libraries(
    &mut client_info,
    libraries_dir,
    priority_list[0],
    &selected_java.arch,
  )
  .await?;
  if !security_downloads.is_empty() {
    submit_download_group(
      app,
      format!("patch-files?{}", client_info.id),
      security_downloads,
      true,
    )
    .await?;
    return Err(LaunchError::GameFilesIncomplete.into());
  }

  {
    let mut launching_queue = launching_queue_state.lock()?;
    let launching = launching_queue
      .last_mut()
      .ok_or(LaunchError::LaunchingStateNotFound)?;
    launching.client_info = client_info.clone();
  }

  // extract native libraries
  let natives_dir = get_instance_native_libraries_dir(&instance, &selected_java.arch);
  extract_native_libraries(
    &client_info,
    libraries_dir,
    &natives_dir,
    &selected_java.arch,
    workaround.use_native_glfw,
    workaround.use_native_openal,
  )
  .await?;

  // validate game files
  let incomplete_files = match workaround.game_file_validate_policy {
    FileValidatePolicy::Disable => Vec::new(), // skip
    FileValidatePolicy::Normal => [
      get_invalid_library_files(
        priority_list[0],
        libraries_dir,
        &client_info,
        &selected_java.arch,
        false,
      )
      .await?,
      get_invalid_assets(&app, &client_info, priority_list[0], assets_dir, false).await?,
    ]
    .concat(),
    FileValidatePolicy::Full => [
      get_invalid_library_files(
        priority_list[0],
        libraries_dir,
        &client_info,
        &selected_java.arch,
        true,
      )
      .await?,
      get_invalid_assets(&app, &client_info, priority_list[0], assets_dir, true).await?,
    ]
    .concat(),
  };

  #[cfg(target_os = "windows")]
  let incomplete_files = {
    let check_hash = matches!(
      workaround.game_file_validate_policy,
      FileValidatePolicy::Full
    );
    let mut files = incomplete_files;
    files.extend(
      get_invalid_windows_mesa_loader_file(
        &app,
        priority_list[0],
        libraries_dir,
        &game_config,
        &selected_java.arch,
        check_hash,
      )
      .await?,
    );
    files
  };

  if incomplete_files.is_empty() {
    prepare_legacy_assets(root_dir, assets_dir, &client_info.asset_index.id).await?;
    Ok(())
  } else {
    submit_download_group(
      app,
      format!("patch-files?{}", client_info.id),
      incomplete_files,
      true,
    )
    .await?;
    Err(LaunchError::GameFilesIncomplete.into())
  }
}

// Step 3: validate selected player, if its type is 3rd-party, load server meta for authlib.
// returns Ok(false) if the access token is invalid, Ok(true) if the token is valid.
#[tauri::command]
pub async fn validate_selected_player(
  app: AppHandle,
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
  local_ygg_server_state: State<'_, Mutex<YggdrasilServer>>,
) -> SJMCLResult<bool> {
  let mut player = get_selected_player_info(&app)?;

  if player.player_type == PlayerType::Microsoft {
    if !microsoft::oauth::validate(&app, &player).await? {
      return Ok(false);
    }

    // Validation can refresh the token, so use the persisted player for launch arguments.
    player = get_selected_player_info(&app)?;
  }

  let metadata = if player.player_type == PlayerType::ThirdParty {
    authlib_injector::jar::check_authlib_jar(&app)
      .await
      .map_err(|_| LaunchError::AuthlibInjectorNotReady)?;
    Some(
      authlib_injector::info::get_auth_server_info_by_url(
        &app,
        player.auth_server_url.clone().unwrap_or_default(),
      )?
      .metadata
      .to_string(),
    )
  } else if player.player_type == PlayerType::Offline
    && authlib_injector::jar::check_authlib_jar(&app).await.is_ok()
  {
    let local_ygg_server = local_ygg_server_state.lock()?;
    player.auth_server_url = Some(local_ygg_server.root_url.clone());
    local_ygg_server.apply_player(player.clone());
    Some(local_ygg_server.metadata().to_string())
  } else {
    None
  };

  {
    let mut launching_queue = launching_queue_state.lock()?;
    let launching = launching_queue
      .last_mut()
      .ok_or(LaunchError::LaunchingStateNotFound)?;
    launching.current_step = 3;
    launching.selected_player = Some(player.clone());
    launching.auth_server_meta = metadata;
  }

  match player.player_type {
    PlayerType::ThirdParty => authlib_injector::common::validate(&app, &player).await,
    PlayerType::Microsoft => Ok(true),
    PlayerType::Offline => Ok(true),
  }
}

#[tauri::command]
pub async fn launch_game(
  app: AppHandle,
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
  quick_play_singleplayer: Option<String>,
  quick_play_multiplayer: Option<String>,
) -> SJMCLResult<()> {
  let (id, selected_java, game_config, instance) = {
    let mut launching_queue = launching_queue_state.lock()?;
    let launching = launching_queue
      .last_mut()
      .ok_or(LaunchError::LaunchingStateNotFound)?;
    launching.current_step = 4;
    (
      launching.id,
      launching.selected_java.clone(),
      launching.game_config.clone(),
      launching.selected_instance.clone(),
    )
  };

  let instance_id = instance.id.clone();
  let subdirs = get_instance_subdir_paths(&app, &instance, &[&InstanceSubdirType::Root])
    .ok_or(InstanceError::InstanceNotFoundByID)?;
  let [work_dir] = subdirs.as_slice() else {
    return Err(InstanceError::InstanceNotFoundByID.into());
  };
  let work_dir = work_dir.clone();
  let natives_dir = get_instance_native_libraries_dir(&instance, &selected_java.arch);

  // generate launch command
  let LaunchCommand {
    class_paths,
    args: cmd_args,
  } = generate_launch_command(&app, quick_play_singleplayer, quick_play_multiplayer).await?;

  let wrapper = game_config
    .advanced
    .custom_commands
    .wrapper_launcher
    .clone();

  let mut cmd_base = if let Some(mut c) = split_command_line(&wrapper)? {
    c.arg(&selected_java.exec_path);
    c
  } else {
    Command::new(&selected_java.exec_path)
  };

  let full_cmd = export_full_launch_command(&class_paths, &cmd_args, &selected_java.exec_path);
  println!("[Launch Command] {}", full_cmd);

  let precall_cmd = game_config.advanced.custom_commands.precall_command.clone();
  if !precall_cmd.trim().is_empty() {
    let _ = execute_command_line(&precall_cmd);
  }

  let mut graphics_env_var = build_graphics_environment_variables(
    &game_config.advanced.graphics.api,
    &game_config.advanced.graphics.renderer,
    Some(&natives_dir.join("mesa-loader")),
  );
  graphics_env_var.extend(parse_environment_variables(
    &game_config.advanced.jvm.environment_variable,
  ));

  // execute launch command
  #[cfg(target_os = "windows")]
  cmd_base.creation_flags(0x08000000);

  let child = cmd_base
    .current_dir(&work_dir)
    .env("CLASSPATH", class_paths.join(get_separator()))
    .envs(graphics_env_var)
    .args(cmd_args)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()?;

  let pid = child.id();

  // set process priority (if error, keep silent)
  let _ = set_process_priority(pid, &game_config.performance.process_priority);

  {
    let mut launching_queue = launching_queue_state.lock()?;
    let launching = launching_queue
      .last_mut()
      .ok_or(LaunchError::LaunchingStateNotFound)?;
    launching.pid = pid;
    launching.full_command = full_cmd;
  }

  // wait for the game window, create log window if needed
  let (tx, rx) = mpsc::channel();
  monitor_process(
    app.clone(),
    id,
    child,
    instance_id,
    game_config.display_game_log,
    &game_config.game_window.custom_title,
    game_config.launcher_visibility.clone(),
    tx,
    Some(
      game_config
        .advanced
        .custom_commands
        .post_exit_command
        .clone(),
    ),
  )
  .await?;
  let _ = rx.recv();

  if game_config.launcher_visibility != LauncherVisiablity::Always {
    let _ = app
      .get_webview_window("main")
      .expect("no main window")
      .hide();
  }

  Ok(())
}

#[tauri::command]
pub fn cancel_launch_process(
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
) -> SJMCLResult<()> {
  let mut launching_queue = launching_queue_state.lock()?;

  // kill process if pid exists
  if let Some(launching) = launching_queue.last_mut()
    && launching.pid != 0
  {
    launching.current_step = 0; // mark as manually cancelled to avoid game error window popping up
    kill_process(launching.pid)?;
  }

  Ok(())
}

#[tauri::command]
pub async fn open_game_log_window(app: AppHandle, launching_id: u64) -> SJMCLResult<()> {
  create_webview_window(
    &app,
    &format!("game_log_{launching_id}"),
    "game_log",
    None,
    true,
  )
  .await?;

  Ok(())
}

#[tauri::command]
pub async fn retrieve_game_log(app: AppHandle, launching_id: u64) -> SJMCLResult<Vec<String>> {
  let log_file_dir = app.path().resolve::<PathBuf>(
    format!("game/game_log_{launching_id}.log").into(),
    BaseDirectory::AppLog,
  )?;

  // The log file can be several megabytes; never parse it on the main thread.
  tokio::task::spawn_blocking(move || -> SJMCLResult<Vec<String>> {
    Ok(
      BufReader::new(std::fs::OpenOptions::new().read(true).open(log_file_dir)?)
        .lines()
        .map_while(Result::ok)
        .collect(),
    )
  })
  .await
  .map_err(|e| sjmcl_types::error::SJMCLError(format!("Failed to read game log: {e}")))?
}

#[tauri::command]
pub fn retrieve_game_launching_state(
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
  launching_id: u64,
) -> SJMCLResult<LaunchingState> {
  let launching_queue = launching_queue_state.lock()?;
  if let Some(launching) = launching_queue.iter().find(|l| l.id == launching_id) {
    Ok(launching.clone())
  } else {
    Err(LaunchError::LaunchingStateNotFound.into())
  }
}

#[tauri::command]
pub async fn export_game_crash_info(
  app: AppHandle,
  launching_queue_state: State<'_, Mutex<Vec<LaunchingState>>>,
  launching_id: u64,
  save_path: String,
) -> SJMCLResult<String> {
  // game log
  let game_log_path = app.path().resolve::<PathBuf>(
    format!("game/game_log_{launching_id}.log").into(),
    BaseDirectory::AppLog,
  )?;

  // crash report
  let crash_report_path =
    parse_crash_report_path_from_log(&game_log_path).filter(|path| path.exists());

  // version json and sjmcl instance config
  let (version_info_path, version_config_path, full_command) = {
    let launching_queue = launching_queue_state.lock()?;
    let launching = launching_queue
      .iter()
      .find(|l| l.id == launching_id)
      .ok_or(LaunchError::LaunchingStateNotFound)?;
    let version_info_path = launching
      .selected_instance
      .version_path
      .join(format!("{}.json", launching.selected_instance.name));
    let version_config_path = launching.selected_instance.get_json_cfg_path();
    (
      version_info_path,
      version_config_path,
      launching.full_command.clone(),
    )
  };

  // full launch script
  let launch_script_path = app.path().resolve::<PathBuf>(
    cfg_select! {
      windows => "launch.bat",
      _ => "launch.sh",
    }
    .into(),
    BaseDirectory::Temp,
  )?;
  fs::write(&launch_script_path, &full_command)?;

  // launcher log
  let launcher_log_path = get_launcher_log_path(app.clone());

  let zip_file_path = PathBuf::from(save_path);

  let mut paths_to_zip = vec![
    game_log_path,
    version_info_path,
    version_config_path,
    launch_script_path,
    launcher_log_path,
  ];

  paths_to_zip.extend(crash_report_path);

  // Zipping logs can take a while; keep it off the main thread.
  tokio::task::spawn_blocking(move || create_zip_from_dirs(paths_to_zip, zip_file_path))
    .await
    .map_err(|e| sjmcl_types::error::SJMCLError(format!("Failed to export crash info: {e}")))?
}
