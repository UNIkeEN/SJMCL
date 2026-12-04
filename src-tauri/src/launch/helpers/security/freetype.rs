//! [Minecraft2Shell](https://wurst.wiki/minecraft2shell): remote code execution
//! through vulnerable FreeType builds used by Minecraft.
//!
//! Affected: Minecraft instances using vulnerable LWJGL FreeType dependencies;
//! see the advisory for the full affected range.
//!
//! Mitigation: replace FreeType Java and native JARs for LWJGL 3.4.1 and 3.4.3
//! with Mojang's patched builds and require SHA-1 validation before launch.
//!
//! - Covers Linux x86_64, macOS x86_64/ARM64, and Windows x86_64/ARM64.
//!   Windows x86 is covered for 3.4.1 only.
//! - LWJGL 3.3.3 is deferred to a separate update. Windows x86 retains
//!   the original dependencies for LWJGL 3.4.3 because no corresponding
//!   Mojang-patched native is available.
//! - Other platforms (including Linux ARM64) retain their existing library
//!   selection and are not covered by this mitigation.
//!
//! References: [HMCL #7360](https://github.com/HMCL-dev/HMCL/pull/7360)
//! and [HMCL #7370](https://github.com/HMCL-dev/HMCL/pull/7370).

use serde::Deserialize;
use sjmcl_types::error::{SJMCLError, SJMCLResult};
use std::collections::HashMap;
use std::path::Path;

use crate::download::DownloadTask;
use crate::instance::helpers::client_json::{
  DownloadsArtifact, FeaturesInfo, IsAllowed, LibrariesDownloads, LibrariesValue, McClientInfo,
};
use crate::launch::helpers::file_validator::{
  convert_library_name_to_path, get_invalid_library_files,
};
use crate::resource::helpers::misc::get_download_api;
use crate::resource::models::{ResourceType, SourceType};

const FREETYPE_COORDINATE: &str = "org.lwjgl:lwjgl-freetype:";
const FREETYPE_SECURITY_PATCHES: &str =
  include_str!("../../../../assets/game/freetype-patches.json");

#[derive(Deserialize)]
struct FreeTypePatch {
  version: String,
  artifacts: HashMap<String, (String, i64)>,
}

fn freetype_coordinate_parts(name: &str) -> Option<(&str, &str)> {
  let name = name.strip_suffix("@jar").unwrap_or(name);
  let coordinate = name.strip_prefix(FREETYPE_COORDINATE)?;
  Some(coordinate.split_once(':').unwrap_or((coordinate, "")))
}

fn apply_freetype_patches(
  client_info: &mut McClientInfo,
  os: &str,
  arch: &str,
) -> SJMCLResult<Vec<LibrariesValue>> {
  if !matches!(
    (os, arch),
    ("linux", "x86_64")
      | ("macos", "x86_64" | "aarch64")
      | ("windows", "x86" | "x86_64" | "aarch64")
  ) {
    return Ok(Vec::new());
  }

  let patches: HashMap<String, FreeTypePatch> = serde_json::from_str(FREETYPE_SECURITY_PATCHES)?;
  let official = get_download_api(SourceType::Official, ResourceType::Libraries)?;
  let mut patched_libraries = Vec::new();
  let windows_x86 = os == "windows" && arch == "x86";
  if os == "windows" && !windows_x86 {
    // Some manifests still list this unpublished classifier for every Windows JVM.
    client_info.libraries.retain(|library| {
      !matches!(
        freetype_coordinate_parts(&library.name),
        Some(("3.4.3" | "3.4.3-mojang-2.15.0", "natives-windows-x86"))
      )
    });
  }

  for library in &mut client_info.libraries {
    let Some((version, classifier)) = freetype_coordinate_parts(&library.name) else {
      continue;
    };
    let Some(patch) = patches
      .get(version)
      .or_else(|| patches.values().find(|patch| patch.version == version))
    else {
      continue;
    };
    // Keep the original Java and native pair when no patched x86 native is available.
    if windows_x86 && !patch.artifacts.contains_key("natives-windows-x86") {
      continue;
    }
    if !library.is_allowed(&FeaturesInfo::default(), arch)? {
      continue;
    }
    let (sha1, size) = patch
      .artifacts
      .get(classifier)
      .filter(|_| library.natives.is_none())
      .ok_or_else(|| SJMCLError(format!("No patched FreeType artifact for {}", library.name)))?;
    let mut name = format!("{FREETYPE_COORDINATE}{}", patch.version);
    if !classifier.is_empty() {
      name.push(':');
      name.push_str(classifier);
    }
    let path = convert_library_name_to_path(&name, None)?;
    let url = official.join(&path)?.into();

    // Keep the original rules and classifier, but use only the pinned patched artifact.
    library.name = name;
    library.downloads = Some(LibrariesDownloads {
      artifact: Some(DownloadsArtifact {
        path,
        url,
        sha1: sha1.clone(),
        size: *size,
      }),
      ..Default::default()
    });
    patched_libraries.push(library.clone());
  }

  Ok(patched_libraries)
}

pub async fn prepare_freetype_security_libraries(
  client_info: &mut McClientInfo,
  library_path: &Path,
  source: SourceType,
  arch: &str,
) -> SJMCLResult<Vec<DownloadTask>> {
  let os = tauri_plugin_os::type_().to_string();
  let libraries = apply_freetype_patches(client_info, &os, arch)?;
  if libraries.is_empty() {
    return Ok(Vec::new());
  }
  let security_info = McClientInfo {
    libraries,
    ..Default::default()
  };
  get_invalid_library_files(source, library_path, &security_info, arch, true).await
}
