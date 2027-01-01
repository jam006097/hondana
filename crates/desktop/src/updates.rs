use std::time::Duration;

use hondana_adapters::desktop::{UpdateError, updater_pubkey};
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Runtime};
use tauri_plugin_updater::{Config, Update, UpdaterExt};

use crate::checking::{UPDATE_CHECK, checking};

const DOWNLOAD_LIMIT: Duration = Duration::from_secs(600);
const SHORT_DOWNLOAD_LIMIT: Duration = Duration::from_secs(5);
const UPDATE_CHECK_LIMIT: Duration = Duration::from_secs(15);
const UPDATER_PUBKEY: &str = include_str!("../updater.pub");

pub fn updater<R: Runtime>() -> TauriPlugin<R, Config> {
    let pubkey = updater_pubkey(UPDATER_PUBKEY).unwrap_or_default();
    tauri_plugin_updater::Builder::new().pubkey(pubkey).build()
}

fn download_limit() -> Duration {
    if checking(UPDATE_CHECK) {
        SHORT_DOWNLOAD_LIMIT
    } else {
        DOWNLOAD_LIMIT
    }
}

async fn find_update(app: &AppHandle) -> Result<Option<Update>, UpdateError> {
    if updater_pubkey(UPDATER_PUBKEY).is_none() {
        return Ok(None);
    }
    let updater = app
        .updater_builder()
        .timeout(UPDATE_CHECK_LIMIT)
        .build()
        .map_err(|_| UpdateError::CheckFailed)?;
    updater.check().await.map_err(|_| UpdateError::CheckFailed)
}

#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
) -> Result<Option<String>, UpdateError> {
    Ok(find_update(&app).await?.map(|update| update.version))
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), UpdateError> {
    let mut update = find_update(&app).await?.ok_or(UpdateError::NoUpdate)?;
    update.timeout = Some(download_limit());
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| UpdateError::InstallFailed)?;
    app.restart()
}
