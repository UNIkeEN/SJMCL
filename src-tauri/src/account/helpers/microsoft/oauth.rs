use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use sjmcl_types::error::SJMCLResult;
use std::str::FromStr;
use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_http::reqwest;
use uuid::Uuid;

use crate::account::helpers::microsoft::constants::{
  CLIENT_ID, DEVICE_AUTH_ENDPOINT, MINECRAFT_TOKEN_ENDPOINT, OAUTH_TOKEN_ENDPOINT,
  PROFILE_ENDPOINT, SCOPE, XSTS_AUTH_ENDPOINT,
};
use crate::account::helpers::microsoft::models::{
  MinecraftProfile, XstsErrorResponse, XstsResponse,
};
use crate::account::helpers::misc::{self, fetch_image, oauth_polling};
use crate::account::helpers::offline::load_preset_skin;
use crate::account::models::{
  AccountError, DeviceAuthResponse, DeviceAuthResponseInfo, OAuthTokens, PlayerInfo, PlayerType,
  PresetRole, SkinModel, Texture, TextureType,
};
use crate::utils::web::AccountClient;

pub async fn device_authorization(app: &AppHandle) -> SJMCLResult<DeviceAuthResponseInfo> {
  let client = app.state::<AccountClient>();
  let response = client
    .post(DEVICE_AUTH_ENDPOINT)
    .form(&[("client_id", CLIENT_ID), ("scope", SCOPE)])
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?
    .json::<DeviceAuthResponse>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let device_code = response.device_code;
  let user_code = response.user_code;
  let verification_uri = response
    .verification_uri_complete
    .unwrap_or(response.verification_uri);
  let interval = response.interval;
  let expires_in = response.expires_in;

  app.clipboard().write_text(user_code.clone())?;

  Ok(DeviceAuthResponseInfo {
    device_code,
    user_code,
    verification_uri,
    interval,
    expires_in,
  })
}

async fn fetch_xbl_token(app: &AppHandle, microsoft_token: String) -> SJMCLResult<String> {
  let client = app.state::<AccountClient>();

  let response = client
    .post("https://user.auth.xboxlive.com/user/authenticate")
    .body(
      json!({
        "Properties": {
          "AuthMethod": "RPS",
          "SiteName": "user.auth.xboxlive.com",
          "RpsTicket": format!("d={}", microsoft_token)
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
      })
      .to_string(),
    )
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?
    .json::<Value>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  Ok(response["Token"].as_str().unwrap_or("").to_string())
}

async fn fetch_xsts_token(app: &AppHandle, xbl_token: String) -> SJMCLResult<(String, String)> {
  let client = app.state::<AccountClient>();

  let response = client
    .post(XSTS_AUTH_ENDPOINT)
    .body(
      json!({
        "Properties": {
          "SandboxId": "RETAIL",
          "UserTokens": [
            xbl_token
          ]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
      })
      .to_string(),
    )
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  // ref: https://github.com/PrismarineJS/prismarine-auth/blob/b795199dc5fa26059655bb1bc91c7f7f2733b232/src/common/Constants.js#L51
  if !response.status().is_success() {
    let err_body = response
      .json::<XstsErrorResponse>()
      .await
      .map_err(|_| AccountError::ParseError)?;
    return Err(
      match err_body.x_err {
        2148916227 => AccountError::XstsBanned,
        2148916229 | 2148916237 => AccountError::XstsParentalRestriction,
        2148916233 => AccountError::XstsNoXboxAccount,
        2148916234 => AccountError::XstsTermsNotAccepted,
        2148916235 => AccountError::XstsRegionBanned,
        2148916236 | 2148916238 | 2148916239 => AccountError::XstsChildAccount,
        _ => AccountError::XstsUnknownError,
      }
      .into(),
    );
  }

  let xsts_response = response
    .json::<XstsResponse>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let xsts_userhash = xsts_response
    .display_claims
    .xui
    .first()
    .map(|xui| xui.uhs.clone())
    .ok_or(AccountError::ParseError)?;

  Ok((xsts_userhash, xsts_response.token))
}

async fn fetch_minecraft_token(
  app: &AppHandle,
  xsts_userhash: String,
  xsts_token: String,
) -> SJMCLResult<(String, Timestamp)> {
  let client = app.state::<AccountClient>();

  let response: Value = client
    .post(MINECRAFT_TOKEN_ENDPOINT)
    .json(&serde_json::json!({
      "identityToken": format!("XBL3.0 x={};{}", xsts_userhash, xsts_token),
    }))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?
    .json::<Value>()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let access_token = response["access_token"].as_str().unwrap_or("").to_string();
  let expires_in = Timestamp::now()
    + SignedDuration::from_secs(
      response["expires_in"].as_i64().unwrap_or(3600), // 1 hour default if no expires_in is provided
    );
  Ok((access_token, expires_in))
}

pub async fn fetch_minecraft_profile(
  app: &AppHandle,
  minecraft_token: String,
) -> SJMCLResult<MinecraftProfile> {
  let client = app.state::<AccountClient>();

  let response = client
    .get(PROFILE_ENDPOINT)
    .header("Authorization", format!("Bearer {}", minecraft_token))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  Ok(
    response
      .json::<MinecraftProfile>()
      .await
      .map_err(|_| AccountError::NoMinecraftProfile)?,
  )
}

async fn parse_profile(app: &AppHandle, tokens: &OAuthTokens) -> SJMCLResult<PlayerInfo> {
  let xbl_token = fetch_xbl_token(app, tokens.access_token.clone()).await?;
  let (xsts_userhash, xsts_token) = fetch_xsts_token(app, xbl_token).await?;
  let (minecraft_token, minecraft_token_expires_in) =
    fetch_minecraft_token(app, xsts_userhash, xsts_token).await?;
  let profile = fetch_minecraft_profile(app, minecraft_token.clone()).await?;

  let mut textures = vec![];
  if let Some(skins) = &profile.skins {
    for skin in skins {
      if skin.state == "ACTIVE" {
        textures.push(Texture {
          texture_type: TextureType::Skin,
          image: fetch_image(app, skin.url.clone()).await?,
          model: skin.variant.clone().unwrap_or_default(),
          preset: None,
        });
      }
    }
  }
  if let Some(capes) = &profile.capes {
    for cape in capes {
      if cape.state == "ACTIVE" {
        textures.push(Texture {
          texture_type: TextureType::Cape,
          image: fetch_image(app, cape.url.clone()).await?,
          model: SkinModel::Default,
          preset: None,
        });
      }
    }
  }

  if textures.is_empty() {
    // this player didn't have a texture, use preset Steve skin instead
    textures = load_preset_skin(app, PresetRole::Steve)?;
  }

  Ok(
    PlayerInfo {
      id: "".to_string(),
      uuid: Uuid::from_str(&profile.id).map_err(|_| AccountError::ParseError)?,
      name: profile.name.clone(),
      player_type: PlayerType::Microsoft,
      auth_account: Some(profile.name.clone()),
      access_token: Some(minecraft_token.clone()),
      access_token_expires: Some(minecraft_token_expires_in),
      refresh_token: Some(tokens.refresh_token.clone()),
      textures,
      auth_server_url: None,
    }
    .with_generated_id(),
  )
}

pub async fn login(app: &AppHandle, auth_info: DeviceAuthResponseInfo) -> SJMCLResult<PlayerInfo> {
  let client = app.state::<AccountClient>();
  let sender = client.post(OAUTH_TOKEN_ENDPOINT).form(&[
    ("client_id", CLIENT_ID),
    ("device_code", &auth_info.device_code),
    ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
  ]);
  let tokens = oauth_polling(app, sender, auth_info).await?;
  parse_profile(app, &tokens).await
}

pub async fn refresh(app: &AppHandle, player: &PlayerInfo) -> SJMCLResult<PlayerInfo> {
  let client = app.state::<AccountClient>();

  let token_response = client
    .post(OAUTH_TOKEN_ENDPOINT)
    .form(&[
      ("client_id", CLIENT_ID),
      (
        "refresh_token",
        player.refresh_token.clone().unwrap_or_default().as_str(),
      ),
      ("grant_type", "refresh_token"),
    ])
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  if !token_response.status().is_success() {
    return Err(AccountError::Expired.into());
  }

  let tokens: OAuthTokens = token_response
    .json()
    .await
    .map_err(|_| AccountError::ParseError)?;

  let mut refreshed_player = parse_profile(app, &tokens).await?;
  // Retain the internal player ID so a profile rename does not invalidate selected_player_id (#1350).
  refreshed_player.id = player.id.clone();
  Ok(refreshed_player)
}

pub async fn validate(app: &AppHandle, player: &PlayerInfo) -> SJMCLResult<bool> {
  let access_token = match get_access_token(app, player).await {
    Ok(access_token) => access_token,
    Err(error) if error == AccountError::Expired.into() => return Ok(false),
    Err(error) => return Err(error),
  };
  let status = validate_access_token(app, &access_token).await?;

  if status == reqwest::StatusCode::UNAUTHORIZED {
    let current_player = misc::get_player_by_id(app, &player.id)?.ok_or(AccountError::NotFound)?;
    let refreshed_player = match refresh(app, &current_player).await {
      Ok(refreshed_player) => refreshed_player,
      Err(error) if error == AccountError::Expired.into() => return Ok(false),
      Err(error) => return Err(error),
    };
    let access_token = refreshed_player
      .access_token
      .clone()
      .ok_or(AccountError::Invalid)?;
    misc::update_player_by_id(app, &player.id, refreshed_player)?;

    return Ok(
      validate_access_token(app, &access_token)
        .await?
        .is_success(),
    );
  }

  Ok(status.is_success())
}

async fn validate_access_token(
  app: &AppHandle,
  access_token: &str,
) -> SJMCLResult<reqwest::StatusCode> {
  let client = app.state::<AccountClient>();
  let response = client
    .get(PROFILE_ENDPOINT)
    .header("Authorization", format!("Bearer {access_token}"))
    .send()
    .await
    .map_err(|_| AccountError::NetworkError)?;

  Ok(response.status())
}

/// Returns the access token for the player, refreshing it if necessary.
pub async fn get_access_token(app: &AppHandle, player: &PlayerInfo) -> SJMCLResult<String> {
  if player.player_type != PlayerType::Microsoft {
    return Err(AccountError::Invalid.into());
  }

  let need_refresh = player.access_token.is_none()
    || player
      .access_token_expires
      .map(|x| x <= Timestamp::now())
      .unwrap_or(true);

  if need_refresh {
    let refreshed_player = refresh(app, player).await?;
    let access_token = refreshed_player
      .access_token
      .clone()
      .ok_or(AccountError::Invalid)?;
    misc::update_player_by_id(app, &player.id, refreshed_player)?;

    Ok(access_token)
  } else {
    Ok(player.access_token.clone().ok_or(AccountError::Invalid)?)
  }
}
