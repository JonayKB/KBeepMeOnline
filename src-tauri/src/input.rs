//! Lo que toca el sistema: cuánto lleva el equipo sin uso, el movimiento y mantener la pantalla encendida.
//!
//! Teams, Slack, Discord, Outlook y el propio Windows deciden que estás ausente con el mismo dato:
//! cuánto hace del último evento de teclado o ratón (`GetLastInputInfo`; Electron lo expone como
//! `powerMonitor.getSystemIdleTime()` y Chrome/Edge como la Idle Detection API). Un evento inyectado
//! con `SendInput` pone ese contador a cero igual que uno real.

use crate::settings::Method;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum NudgeError {
    /// `SendInput` no aceptó el evento: pantalla bloqueada, UAC o escritorio seguro.
    Blocked,
    /// Linux: sin permiso para crear el ratón virtual (/dev/uinput).
    NoAccess,
}

#[cfg(windows)]
mod imp {
    use super::NudgeError;
    use crate::settings::Method;
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
    };
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetLastInputInfo, SendInput, INPUT, INPUT_0, INPUT_MOUSE, LASTINPUTINFO, MOUSEEVENTF_MOVE,
        MOUSEINPUT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

    pub const SUPPORTED: bool = true;

    pub fn idle_ms() -> u64 {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: estructura inicializada con su tamaño, como pide la API.
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return 0;
        }
        // Ambos son milisegundos de 32 bits desde el arranque: la resta con desbordamiento
        // sigue siendo correcta cuando GetTickCount da la vuelta (cada 49,7 días).
        let now = unsafe { GetTickCount() };
        now.wrapping_sub(info.dwTime) as u64
    }

    fn mouse_move(dx: i32, dy: i32) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx, dy, mouseData: 0, dwFlags: MOUSEEVENTF_MOVE, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    fn send(inputs: &[INPUT]) -> Result<(), NudgeError> {
        // SAFETY: slice válido de INPUT con el tamaño de la estructura.
        let sent = unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
        if sent as usize == inputs.len() {
            Ok(())
        } else {
            Err(NudgeError::Blocked)
        }
    }

    pub fn nudge(method: Method) -> Result<(), NudgeError> {
        match method {
            Method::Invisible => send(&[mouse_move(0, 0)]),
            Method::Pixel => {
                let mut pos = POINT { x: 0, y: 0 };
                let have_pos = unsafe { GetCursorPos(&mut pos) } != 0;
                // Hacia dentro de la pantalla, para que el borde no se coma el primer paso.
                let dx = if have_pos && pos.x > 0 { -1 } else { 1 };
                let result = send(&[mouse_move(dx, 0), mouse_move(-dx, 0)]);
                if have_pos {
                    // La aceleración del puntero puede no devolverlo al píxel exacto.
                    unsafe { SetCursorPos(pos.x, pos.y) };
                }
                result
            }
        }
    }

    pub fn keep_awake(on: bool) {
        let flags = if on { ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED } else { ES_CONTINUOUS };
        // Afecta al hilo que lo llama: se llama siempre desde el hilo del motor, que vive toda la app.
        unsafe { SetThreadExecutionState(flags) };
    }
}

#[cfg(target_os = "linux")]
#[path = "input_linux.rs"]
mod imp;

#[cfg(not(any(windows, target_os = "linux")))]
mod imp {
    //! Fuera de Windows no se toca nada: se simula para poder desarrollar la interfaz.
    use super::NudgeError;
    use crate::settings::Method;
    use std::sync::Mutex;
    use std::time::Instant;

    pub const SUPPORTED: bool = false;
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);

    pub fn idle_ms() -> u64 {
        let mut last = LAST.lock().unwrap();
        last.get_or_insert_with(Instant::now).elapsed().as_millis() as u64
    }

    pub fn nudge(_method: Method) -> Result<(), NudgeError> {
        *LAST.lock().unwrap() = Some(Instant::now());
        Ok(())
    }

    pub fn keep_awake(_on: bool) {}
}

pub const SUPPORTED: bool = imp::SUPPORTED;

/// En Linux el núcleo descarta los movimientos de 0 píxeles: allí «Invisible» se hace como «1 píxel».
pub const ZERO_MOVE_WORKS: bool = cfg!(windows);

pub fn idle_ms() -> u64 {
    imp::idle_ms()
}

pub fn nudge(method: Method) -> Result<(), NudgeError> {
    imp::nudge(method)
}

pub fn keep_awake(on: bool) {
    imp::keep_awake(on)
}

/// Hace el movimiento y comprueba que el sistema lo ha contado como uso.
/// Devuelve el tiempo sin uso de antes y de después.
pub fn nudge_checked(method: Method) -> Result<(u64, u64), NudgeError> {
    let before = idle_ms();
    nudge(method)?;
    // El evento entra por la cola de entrada del sistema; se deja un instante para que se procese.
    std::thread::sleep(std::time::Duration::from_millis(60));
    Ok((before, idle_ms()))
}

/// ¿El contador de inactividad se ha puesto a cero tras el movimiento?
pub fn was_counted(before: u64, after: u64) -> bool {
    after < 1_000 && after < before
}

/// Pruebas reales contra Windows: solo tienen sentido en un escritorio interactivo y sin tocar nada.
/// `cargo test --lib real_idle -- --ignored --nocapture --test-threads=1`
#[cfg(all(test, windows))]
mod real_idle {
    use super::*;
    use std::time::{Duration, Instant};

    fn wait_idle(ms: u64) {
        let start = Instant::now();
        while idle_ms() < ms {
            assert!(start.elapsed() < Duration::from_secs(60), "el equipo no se queda quieto (idle = {} ms)", idle_ms());
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    fn cursor() -> (i32, i32) {
        let mut p = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) };
        (p.x, p.y)
    }

    fn check(method: Method) {
        wait_idle(3_000);
        let pos = cursor();
        let (before, after) = nudge_checked(method).expect("SendInput rechazado");
        println!("{method:?}: idle antes {before} ms, después {after} ms, cursor {pos:?} -> {:?}", cursor());
        assert!(was_counted(before, after), "{method:?} no puso a cero el tiempo sin uso");
        assert_eq!(cursor(), pos, "{method:?} movió el cursor");
    }

    #[test]
    #[ignore]
    fn invisible_resets_idle() {
        check(Method::Invisible);
    }

    #[test]
    #[ignore]
    fn pixel_resets_idle() {
        check(Method::Pixel);
    }
}

/// Lo mismo en Linux: el contador del escritorio (GNOME/KDE por D-Bus, o X11) tras el ratón virtual.
#[cfg(all(test, target_os = "linux"))]
mod real_idle_linux {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore]
    fn uinput_resets_desktop_idle() {
        let start = Instant::now();
        while idle_ms() < 3_000 {
            assert!(start.elapsed() < Duration::from_secs(120), "el equipo no se queda quieto");
            std::thread::sleep(Duration::from_millis(200));
        }
        let (before, after) = nudge_checked(Method::Invisible).expect("sin acceso a /dev/uinput");
        println!("Linux: idle antes {before} ms, después {after} ms");
        assert!(was_counted(before, after));
    }
}
