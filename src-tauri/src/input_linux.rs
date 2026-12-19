//! Linux (Wayland y X11).
//!
//! - Tiempo sin uso: el del escritorio por D-Bus (GNOME: `org.gnome.Mutter.IdleMonitor`;
//!   KDE y otros: `org.freedesktop.ScreenSaver.GetSessionIdleTime`) y, si no hay, la extensión
//!   MIT-SCREEN-SAVER de X11. Es lo mismo que consulta Chromium/Electron (Slack, Discord, Teams web).
//! - Movimiento: un ratón virtual con `uinput`. Para el compositor es un ratón más, así que funciona
//!   igual en Wayland que en X11. El núcleo descarta los movimientos de 0 píxeles, por eso aquí
//!   siempre es 1 píxel y vuelta.
//! - Pantalla encendida: `org.freedesktop.ScreenSaver.Inhibit`, que dura lo que dure la conexión.

use std::sync::Mutex;
use std::thread::sleep;
use std::time::Duration;

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, EventType, InputEvent, KeyCode, RelativeAxisCode};
use zbus::blocking::Connection;

use super::NudgeError;
use crate::settings::Method;

pub const SUPPORTED: bool = true;

static BUS: Mutex<Option<Connection>> = Mutex::new(None);
static MOUSE: Mutex<Option<VirtualDevice>> = Mutex::new(None);
static INHIBIT: Mutex<Option<u32>> = Mutex::new(None);

fn with_bus<T>(f: impl FnOnce(&Connection) -> Option<T>) -> Option<T> {
    let mut bus = BUS.lock().unwrap();
    if bus.is_none() {
        *bus = Connection::session().ok();
    }
    f(bus.as_ref()?)
}

fn call<B: serde::Serialize + zbus::zvariant::DynamicType, R: for<'d> zbus::zvariant::DynamicDeserialize<'d>>(
    conn: &Connection,
    dest: &str,
    path: &str,
    iface: &str,
    method: &str,
    body: &B,
) -> Option<R> {
    let reply = conn.call_method(Some(dest), path, Some(iface), method, body).ok()?;
    reply.body().deserialize::<R>().ok()
}

fn idle_dbus() -> Option<u64> {
    with_bus(|c| {
        call::<_, u64>(c, "org.gnome.Mutter.IdleMonitor", "/org/gnome/Mutter/IdleMonitor/Core", "org.gnome.Mutter.IdleMonitor", "GetIdletime", &())
            .or_else(|| {
                // KDE lo da en milisegundos.
                call::<_, u32>(c, "org.freedesktop.ScreenSaver", "/org/freedesktop/ScreenSaver", "org.freedesktop.ScreenSaver", "GetSessionIdleTime", &())
                    .map(u64::from)
            })
    })
}

fn idle_x11() -> Option<u64> {
    use x11rb::connection::Connection as _;
    use x11rb::protocol::screensaver::ConnectionExt as _;
    let (conn, screen) = x11rb::connect(None).ok()?;
    let root = conn.setup().roots.get(screen)?.root;
    let info = conn.screensaver_query_info(root).ok()?.reply().ok()?;
    Some(info.ms_since_user_input as u64)
}

pub fn idle_ms() -> u64 {
    idle_dbus().or_else(idle_x11).unwrap_or(0)
}

fn create_mouse() -> std::io::Result<VirtualDevice> {
    let mut axes = AttributeSet::<RelativeAxisCode>::new();
    axes.insert(RelativeAxisCode::REL_X);
    axes.insert(RelativeAxisCode::REL_Y);
    // Sin botones, libinput no lo trata como ratón.
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(KeyCode::BTN_LEFT);
    keys.insert(KeyCode::BTN_RIGHT);
    let device = VirtualDevice::builder()?
        .name("KB Keep Online")
        .with_relative_axes(&axes)?
        .with_keys(&keys)?
        .build()?;
    // El compositor tarda un momento en dar de alta el dispositivo nuevo.
    sleep(Duration::from_millis(400));
    Ok(device)
}

pub fn nudge(_method: Method) -> Result<(), NudgeError> {
    let mut mouse = MOUSE.lock().unwrap();
    if mouse.is_none() {
        *mouse = Some(create_mouse().map_err(|_| NudgeError::NoAccess)?);
    }
    let device = mouse.as_mut().unwrap();
    let step = |d: &mut VirtualDevice, dx: i32| d.emit(&[InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_X.0, dx)]);
    let result = step(device, 1).and_then(|_| {
        sleep(Duration::from_millis(8));
        step(device, -1)
    });
    if result.is_err() {
        *mouse = None;
        return Err(NudgeError::NoAccess);
    }
    Ok(())
}

pub fn keep_awake(on: bool) {
    let mut cookie = INHIBIT.lock().unwrap();
    match (on, *cookie) {
        (true, None) => {
            drop(cookie);
            let got = with_bus(|c| {
                call::<_, u32>(c, "org.freedesktop.ScreenSaver", "/org/freedesktop/ScreenSaver", "org.freedesktop.ScreenSaver", "Inhibit", &("KB Keep Online", "Mantener en línea"))
            });
            *INHIBIT.lock().unwrap() = got;
        }
        (false, Some(c)) => {
            *cookie = None;
            drop(cookie);
            with_bus(|bus| {
                bus.call_method(Some("org.freedesktop.ScreenSaver"), "/org/freedesktop/ScreenSaver", Some("org.freedesktop.ScreenSaver"), "UnInhibit", &(c,)).ok()
            });
        }
        _ => {}
    }
}
