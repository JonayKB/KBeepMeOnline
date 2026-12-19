use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};

use crate::engine::{Phase, Shared, Status};
use crate::input;

const TRAY_ID: &str = "main";

struct Items {
    state: MenuItem<Wry>,
    enabled: CheckMenuItem<Wry>,
    pause30: MenuItem<Wry>,
    pause60: MenuItem<Wry>,
    resume: MenuItem<Wry>,
}

fn icon(phase: Phase) -> Image<'static> {
    let bytes: &[u8] = match phase {
        Phase::Watching => include_bytes!("../icons/tray-on.png"),
        _ => include_bytes!("../icons/tray-off.png"),
    };
    Image::from_bytes(bytes).expect("icono de bandeja no válido")
}

fn label(status: &Status) -> String {
    match status.phase {
        Phase::Watching => "Activo: te mantiene en línea".into(),
        Phase::Paused => match &status.paused_until {
            Some(t) => format!("En pausa hasta las {t}"),
            None => "En pausa".into(),
        },
        Phase::Disabled => "Desactivado".into(),
        Phase::OffSchedule => "Fuera de horario".into(),
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let state = MenuItem::with_id(app, "state", "KB Keep Online", false, None::<&str>)?;
    let enabled = CheckMenuItem::with_id(app, "enabled", "Activado", true, true, None::<&str>)?;
    let pause30 = MenuItem::with_id(app, "pause30", "Pausar 30 minutos", true, None::<&str>)?;
    let pause60 = MenuItem::with_id(app, "pause60", "Pausar 1 hora", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "Reanudar", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "open", "Configuración…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &state,
            &PredefinedMenuItem::separator(app)?,
            &enabled,
            &pause30,
            &pause60,
            &resume,
            &PredefinedMenuItem::separator(app)?,
            &open,
            &quit,
        ],
    )?;
    app.manage(Items { state, enabled, pause30, pause60, resume });

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon(Phase::Watching))
        .tooltip("KB Keep Online")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let engine = app.state::<Shared>();
            match event.id.as_ref() {
                "enabled" => {
                    let mut e = engine.lock().unwrap();
                    let mut s = e.settings.clone();
                    s.enabled = !s.enabled;
                    let _ = e.set_settings(s.clone());
                    let _ = app.emit("settings", &s);
                }
                "pause30" => engine.lock().unwrap().pause(Some(30)),
                "pause60" => engine.lock().unwrap().pause(Some(60)),
                "resume" => engine.lock().unwrap().pause(None),
                "open" => crate::show_main_window(app),
                "quit" => {
                    input::keep_awake(false);
                    app.exit(0);
                    return;
                }
                _ => return,
            }
            let status = engine.lock().unwrap().status(input::idle_ms());
            refresh(app, &status);
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                crate::show_main_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn refresh(app: &AppHandle, status: &Status) {
    let text = label(status);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let tray: TrayIcon = tray;
        let _ = tray.set_icon(Some(icon(status.phase)));
        let _ = tray.set_tooltip(Some(format!("KB Keep Online · {text}")));
    }
    if let Some(items) = app.try_state::<Items>() {
        let _ = items.state.set_text(text);
        let _ = items.enabled.set_checked(status.phase != Phase::Disabled);
        let can_pause = status.phase != Phase::Disabled;
        let _ = items.pause30.set_enabled(can_pause);
        let _ = items.pause60.set_enabled(can_pause);
        let _ = items.resume.set_enabled(status.phase == Phase::Paused);
    }
}
