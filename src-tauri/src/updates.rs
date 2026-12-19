//! Actualizaciones con el updater de Tauri (mismo servidor que KB Slot Engine y KB MC Launcher:
//! el VPS sirve `latest.json` y los instaladores firmados en me.jonaykb.com/keep-online/).
//!
//! Como es una app de bandeja que pasa días abierta, se busca al arrancar y cada 12 horas, y si hay
//! versión nueva se instala sola (el instalador de Windows en modo pasivo) y se vuelve a abrir.

use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

const FIRST_CHECK: Duration = Duration::from_secs(20);
const EVERY: Duration = Duration::from_secs(12 * 60 * 60);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current: String,
    pub available: Option<String>,
}

async fn install(app: &AppHandle) -> Result<bool, String> {
    let Some(update) = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())? else {
        return Ok(false);
    };
    let _ = app.emit("update-installing", &update.version);
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    app.restart();
}

pub fn spawn(app: AppHandle) {
    // Sin servidor de actualizaciones en desarrollo.
    if cfg!(debug_assertions) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            if let Err(e) = install(&app).await {
                log::warn!("no se pudo buscar actualización: {e}");
            }
            tokio::time::sleep(EVERY).await;
        }
    });
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(UpdateInfo { current, available: update.map(|u| u.version) })
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<bool, String> {
    install(&app).await
}
