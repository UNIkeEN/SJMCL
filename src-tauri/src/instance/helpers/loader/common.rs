use sjmcl_types::error::{SJMCLError, SJMCLResult};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::AppHandle;
use zip::ZipArchive;

use crate::download::DownloadTask;
use crate::instance::helpers::client_json::{LibrariesValue, McClientInfo};
use crate::instance::helpers::loader::cleanroom::install_cleanroom_loader;
use crate::instance::helpers::loader::fabric::install_fabric_loader;
use crate::instance::helpers::loader::forge::{ProcessorsValue, install_forge_loader};
use crate::instance::helpers::loader::neoforge::install_neoforge_loader;
use crate::instance::helpers::loader::quilt::install_quilt_loader;
use crate::instance::helpers::misc::get_instance_game_config;
use crate::instance::models::misc::{Instance, InstanceError, ModLoader, ModLoaderType};
use crate::launch::helpers::file_validator::merge_library_lists;
use crate::launch::helpers::jre_selector::select_java_runtime;
use crate::launch::helpers::misc::get_separator;
use crate::resource::models::SourceType;
use crate::utils::fs::{extract_zip_dir, extract_zip_file};

pub struct InstallPlan {
  pub tasks: Vec<DownloadTask>,
  pub processors: Vec<ProcessorsValue>,
}

pub fn add_library_entry(
  libraries: &mut Vec<LibrariesValue>,
  lib_path: &str,
  params: Option<LibrariesValue>,
) -> SJMCLResult<()> {
  let new_library = LibrariesValue {
    name: lib_path.to_string(),
    ..params.unwrap_or_default()
  };
  *libraries = merge_library_lists(libraries, &[new_library]);
  Ok(())
}

pub async fn install_mod_loader(
  app: AppHandle,
  priority: &[SourceType],
  game_version: &str,
  loader: &ModLoader,
  lib_dir: PathBuf,
  mods_dir: PathBuf,
  client_info: &mut McClientInfo,
  task_params: &mut Vec<DownloadTask>,
  is_install_fabric_api: Option<bool>,
  is_install_qf_api: Option<bool>,
) -> SJMCLResult<()> {
  match loader.loader_type {
    ModLoaderType::Fabric => {
      install_fabric_loader(
        app,
        priority,
        game_version,
        loader,
        lib_dir,
        mods_dir,
        client_info,
        task_params,
        is_install_fabric_api,
      )
      .await
    }
    ModLoaderType::Quilt => {
      install_quilt_loader(
        app,
        priority,
        game_version,
        loader,
        lib_dir,
        mods_dir,
        client_info,
        task_params,
        is_install_qf_api,
      )
      .await
    }
    ModLoaderType::Forge => {
      install_forge_loader(
        &app,
        priority,
        game_version,
        loader,
        lib_dir.clone(),
        task_params,
      )
      .await
    }
    ModLoaderType::Cleanroom => {
      install_cleanroom_loader(priority, loader, lib_dir.clone(), task_params).await
    }
    ModLoaderType::NeoForge => {
      install_neoforge_loader(priority, loader, lib_dir, task_params).await
    }
    _ => Err(InstanceError::UnsupportedModLoader.into()),
  }
}

pub async fn execute_processors(
  app: &AppHandle,
  instance: &Instance,
  client_info: &McClientInfo,
  processors: &[ProcessorsValue],
) -> SJMCLResult<()> {
  if processors.is_empty() {
    return Ok(());
  }

  let game_config = get_instance_game_config(app, instance);

  let selected_java = select_java_runtime(
    app,
    Some(&game_config.game_java),
    instance,
    client_info
      .java_version
      .as_ref()
      .map_or(0i32, |v| v.major_version),
  )
  .await?;

  for processor in processors {
    let main_class = {
      let mut archive = ZipArchive::new(File::open(processor.jar.clone())?)?;
      let mut manifest = archive.by_name("META-INF/MANIFEST.MF")?;
      let mut manifest_content = String::new();
      manifest.read_to_string(&mut manifest_content)?;
      manifest_content
        .lines()
        .find_map(|line| {
          if line.starts_with("Main-Class: ") {
            Some(line.trim_start_matches("Main-Class: ").trim().to_string())
          } else {
            None
          }
        })
        .ok_or(InstanceError::MainClassNotFound)?
    };
    let mut cmd_base = Command::new(selected_java.exec_path.clone());
    #[cfg(target_os = "windows")]
    {
      use std::os::windows::process::CommandExt;
      cmd_base.creation_flags(0x08000000);
    }

    let processor_path = instance.version_path.join(&processor.jar);
    let mut classpath_arr = processor.classpath.clone();
    classpath_arr.push(processor_path.to_string_lossy().to_string());

    let classpath = classpath_arr.join(get_separator());

    let args = &processor.args;

    cmd_base.arg("-cp").arg(&classpath).arg(&main_class);

    for arg in args {
      cmd_base.arg(arg);
    }

    let output = tokio::task::spawn_blocking(move || cmd_base.output())
      .await
      .map_err(|error| SJMCLError(error.to_string()))??;

    if !output.status.success() {
      eprintln!(
        "[{}] Processor failed with exit code: {:?}",
        instance.name,
        output.status.code()
      );
      return Err(InstanceError::ProcessorExecutionFailed.into());
    }
  }

  Ok(())
}

/// Extracts Maven libraries and the optional client patch from a Forge or NeoForge installer.
pub(super) fn extract_forge_installer_files(
  archive: &mut ZipArchive<File>,
  lib_dir: &Path,
  bin_patch: &Path,
) -> SJMCLResult<()> {
  // Remove "maven/" prefix and join with lib_dir
  extract_zip_dir(archive, Some("maven/"), lib_dir)?;

  if let Some(index) = archive.index_for_name("data/client.lzma")
    && archive.by_index_data(index)?.is_file()
  {
    extract_zip_file(archive.by_index(index)?, bin_patch)?;
  }
  Ok(())
}
