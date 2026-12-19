mod engine;
mod input;
mod settings;
mod tray;
mod updates;

use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{Manager, State, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

use engine::{Engine, Shared, Status};
use settings::Settings;

/// Argumento con el que arranca al iniciar Windows: sin ventana, solo el icono.
const MINIMIZED_ARG: &str = "--minimized";

#[tauri::command]
fn get_settings(engine: State<Shared>) -> Settings {
    engine.lock().unwrap().settings.clone()
}

#[tauri::command]
fn save_settings(app: tauri::AppHandle, engine: State<Shared>, settings: Settings) -> Result<Settings, String> {
    let mut e = engine.lock().unwrap();
    e.set_settings(settings)?;
    let status = e.status(input::idle_ms());
    let saved = e.settings.clone();
    drop(e);
    tray::refresh(&app, &status);
    Ok(saved)
}

#[tauri::command]
fn get_status(engine: State<Shared>) -> Status {
    engine.lock().unwrap().status(input::idle_ms())
}

#[tauri::command]
fn pause(app: tauri::AppHandle, engine: State<Shared>, minutes: Option<u32>) -> Status {
    let mut e = engine.lock().unwrap();
    e.pause(minutes);
    let status = e.status(input::idle_ms());
    drop(e);
    tray::refresh(&app, &status);
    status
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TestResult {
    idle_before_ms: u64,
    idle_after_ms: u64,
    counted: bool,
    blocked: bool,
    no_access: bool,
    supported: bool,
}

/// Prueba del movimiento elegido: la interfaz pide no tocar nada unos segundos antes de llamarla.
#[tauri::command]
fn test_nudge(engine: State<Shared>) -> TestResult {
    let method = engine.lock().unwrap().settings.method;
    match input::nudge_checked(method) {
        Ok((before, after)) => TestResult {
            idle_before_ms: before,
            idle_after_ms: after,
            counted: input::was_counted(before, after),
            blocked: false,
            no_access: false,
            supported: input::SUPPORTED,
        },
        Err(e) => TestResult {
            idle_before_ms: 0,
            idle_after_ms: 0,
            counted: false,
            blocked: e == input::NudgeError::Blocked,
            no_access: e == input::NudgeError::NoAccess,
            supported: input::SUPPORTED,
        },
    }
}

#[tauri::command]
fn get_autostart(app: tauri::AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<bool, String> {
    let launcher = app.autolaunch();
    if enabled { launcher.enable() } else { launcher.disable() }.map_err(|e| e.to_string())?;
    launcher.is_enabled().map_err(|e| e.to_string())
}

/// Un único movimiento, para pruebas desde fuera (`--nudge`).
pub fn nudge_once(method: &str) -> bool {
    let method = if method == "pixel" { settings::Method::Pixel } else { settings::Method::Invisible };
    input::nudge(method).is_ok()
}

pub fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Debe ir primero: si ya está abierta, la segunda copia solo muestra la ventana y se cierra.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main_window(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![MINIMIZED_ARG])))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let path = app.path().app_config_dir()?.join("settings.json");
            let engine: Shared = Arc::new(Mutex::new(Engine::new(path.clone())));
            app.manage(engine.clone());

            // Primera vez: que arranque con Windows. Después manda lo que elija el usuario.
            let first_run = !path.exists();
            if first_run {
                let _ = engine.lock().unwrap().settings.save(&path);
                let _ = app.autolaunch().enable();
            }

            tray::create(app.handle())?;
            engine::spawn(app.handle().clone(), engine, tray::refresh);
            updates::spawn(app.handle().clone());

            let minimized = std::env::args().any(|a| a == MINIMIZED_ARG);
            if !minimized {
                show_main_window(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Cerrar la ventana no cierra la app: sigue en el área de notificación.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            get_status,
            pause,
            test_nudge,
            get_autostart,
            set_autostart,
            updates::check_update,
            updates::install_update,
        ])
        .run(tauri::generate_context!())
        .expect("error al arrancar KB Keep Online");
}
