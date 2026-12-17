use base64::Engine;
use base64::engine::general_purpose;
use serde_json::json;
use sjmcl_types::error::SJMCLResult;
use std::str::FromStr;
use strum::IntoEnumIterator;
use tauri::{AppHandle, Manager};
use uuid::Uuid;

use crate::account::helpers::authlib_injector::models::{MinecraftProfile, TextureInfo};
use crate::account::helpers::authlib_injector::{oauth, password};
use crate::account::helpers::misc::fetch_image;
use crate::account::helpers::offline::load_preset_skin;
use crate::account::models::{
  AccountError, AuthServer, PlayerInfo, PlayerType, PresetRole, SkinModel, Texture, TextureType,
};
use crate::utils::web::AccountClient;

pub async fn retrieve_profile(
  app: &AppHandle,
  auth_server_url: String,
  id: String,
) -> SJMCLResult<MinecraftProfile> {
  let client = app.state::<AccountClient>();
  Ok(
    client
      .get(format!(
        "{}/sessionserver/session/minecraft/profile/{}",
        auth_server_url, id
      ))
      .send()
      .await
      .map_err(|_| AccountError::NetworkError)?
      .json::<MinecraftProfile>()
      .await
      .map_err(|_| AccountError::ParseError)?,
  )
}

pub async fn parse_profile(
  app: &AppHandle,
  profile: &MinecraftProfile,
  access_token: Option<String>,
  refresh_token: Option<String>,
  auth_server_url: Option<String>,
  auth_account: Option<String>,
) -> SJMCLResult<PlayerInfo> {
  let uuid = Uuid::parse_str(&profile.id).map_err(|_| AccountError::ParseError)?;
  let name = profile.name.clone();
  let mut textures: Vec<Texture> = vec![];

  if let Some(texture_info_base64) = profile
    .properties
    .as_ref()
    .and_then(|props| props.iter().find(|property| property.name == "textures"))
  {
    let texture_info = general_purpose::STANDARD
      .decode(texture_info_base64.value.clone())
      .map_err(|_| AccountError::ParseError)?
      .into_iter()
      .map(|b| b as char)
      .collect::<String>();

    if !texture_info.is_empty() {
      let texture_info_value: TextureInfo =
        serde_json::from_str(&texture_info).map_err(|_| AccountError::ParseError)?;

      for texture_type in TextureType::iter() {
        if let Some(skin) = texture_info_value.textures.get(&texture_type.to_string()) {
          let image = match fetch_image(app, skin.url.clone()).await {
            Ok(image) => image,
            Err(error) => {
              log::warn!("Failed to fetch third-party {texture_type} texture: {error:?}");
              continue;
            }
          };
          textures.push(Texture {
            image,
            texture_type,
            model: skin
              .metadata
              .as_ref()
              .and_then(|metadata| metadata.get("model").cloned())
              .map(|model_str| SkinModel::from_str(&model_str).unwrap_or(SkinModel::Default))
              .unwrap_or_default(),
            preset: None,
          });
        }
      }
    }
  }

  if !textures
    .iter()
    .any(|texture| texture.texture_type == TextureType::Skin)
  {
    // Keep a skin first for avatar rendering, even when only a cape was downloaded.
    let mut preset_textures = load_preset_skin(app, PresetRole::Steve)?;
    preset_textures.append(&mut textures);
    textures = preset_textures;
  }

  Ok(
    PlayerInfo {
      id: "".to_string(),
      uuid,
      name: name.to_string(),
      player_type: PlayerType::ThirdParty,
      auth_account,
      access_token,
      access_token_expires: None,
      refresh_token,
      textures,
      auth_server_url,
    }
    .with_generated_id(),
  )
}

pub async fn validate(app: &AppHandle, player: &PlayerInfo) -> SJMCLResult<bool> {
  let client = app.state::<AccountClient>();

  let response = client
    .post(format!(
      "{}/authserver/validate",
      player.auth_server_url.clone().unwrap_or_default()
    ))
    .json(&json!({
      "accessToken": player.access_token.clone()
    }))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  Ok(response.status().is_success())
}

pub async fn refresh(
  app: &AppHandle,
  player: &PlayerInfo,
  auth_server: &AuthServer,
) -> SJMCLResult<PlayerInfo> {
  if player.refresh_token.is_none() || Some("") == player.refresh_token.as_deref() {
    // to be compatible with legacy version of account config
    password::refresh(app, player, false).await
  } else {
    oauth::refresh(
      app,
      player,
      auth_server.client_id.clone(),
      auth_server.features.openid_configuration_url.clone(),
    )
    .await
  }
}
