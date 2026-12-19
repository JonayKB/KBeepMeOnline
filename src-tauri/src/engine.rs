//! Bucle que decide cuándo mover el ratón. Solo actúa cuando el equipo lleva `interval` sin
//! ningún uso, así que mientras escribes o juegas no hace nada.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, Local, NaiveDate};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::input::{self, NudgeError};
use crate::settings::{Method, Settings};

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Vigilando: moverá el ratón cuando el equipo lleve el tiempo configurado sin uso.
    Watching,
    Paused,
    Disabled,
    /// Fuera del horario configurado.
    OffSchedule,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LastResult {
    Ok,
    /// El movimiento invisible no puso a cero el contador; se usó 1 píxel.
    FellBack,
    /// Windows no aceptó el evento (pantalla bloqueada).
    Blocked,
    /// Linux: sin permiso para /dev/uinput.
    NoAccess,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub phase: Phase,
    pub idle_ms: u64,
    /// Tiempo sin uso al que toca el siguiente movimiento.
    pub target_ms: u64,
    pub nudges_today: u32,
    pub last_nudge: Option<String>,
    pub last_result: Option<LastResult>,
    pub paused_until: Option<String>,
    /// `false` donde el movimiento solo se simula.
    pub supported: bool,
    /// "windows" | "linux" | otro.
    pub platform: &'static str,
}

pub struct Engine {
    pub settings: Settings,
    pub settings_path: PathBuf,
    paused_until: Option<DateTime<Local>>,
    target_ms: u64,
    nudges_today: u32,
    day: NaiveDate,
    last_nudge: Option<DateTime<Local>>,
    last_result: Option<LastResult>,
    awake: Option<bool>,
}

pub type Shared = Arc<Mutex<Engine>>;

impl Engine {
    pub fn new(settings_path: PathBuf) -> Self {
        let settings = Settings::load(&settings_path);
        let target_ms = pick_target(&settings);
        Self {
            settings,
            settings_path,
            paused_until: None,
            target_ms,
            nudges_today: 0,
            day: Local::now().date_naive(),
            last_nudge: None,
            last_result: None,
            awake: None,
        }
    }

    pub fn set_settings(&mut self, settings: Settings) -> Result<(), String> {
        let settings = settings.sanitized();
        settings.save(&self.settings_path)?;
        let interval_changed = settings.interval_secs != self.settings.interval_secs || settings.jitter != self.settings.jitter;
        self.settings = settings;
        if interval_changed {
            self.target_ms = pick_target(&self.settings);
        }
        Ok(())
    }

    pub fn pause(&mut self, minutes: Option<u32>) {
        self.paused_until = minutes.map(|m| Local::now() + chrono::Duration::minutes(m as i64));
    }

    pub fn phase(&self, now: DateTime<Local>) -> Phase {
        if !self.settings.enabled {
            Phase::Disabled
        } else if self.paused_until.is_some_and(|until| now < until) {
            Phase::Paused
        } else if !self.settings.schedule.contains(now.naive_local()) {
            Phase::OffSchedule
        } else {
            Phase::Watching
        }
    }

    pub fn status(&self, idle_ms: u64) -> Status {
        let now = Local::now();
        Status {
            phase: self.phase(now),
            idle_ms,
            target_ms: self.target_ms,
            nudges_today: self.nudges_today,
            last_nudge: self.last_nudge.map(|t| t.format("%H:%M:%S").to_string()),
            last_result: self.last_result,
            paused_until: self.paused_until.filter(|u| now < *u).map(|t| t.format("%H:%M").to_string()),
            supported: input::SUPPORTED,
            platform: std::env::consts::OS,
        }
    }

    /// Una vuelta del bucle. Devuelve el estado para la interfaz y el icono.
    pub fn tick(&mut self) -> Status {
        let now = Local::now();
        if now.date_naive() != self.day {
            self.day = now.date_naive();
            self.nudges_today = 0;
        }
        if self.paused_until.is_some_and(|until| now >= until) {
            self.paused_until = None;
        }

        let phase = self.phase(now);
        let want_awake = phase == Phase::Watching && self.settings.keep_awake;
        if self.awake != Some(want_awake) {
            input::keep_awake(want_awake);
            self.awake = Some(want_awake);
        }

        let mut idle = input::idle_ms();
        if phase == Phase::Watching && idle >= self.target_ms {
            idle = self.nudge(now);
        }
        self.status(idle)
    }

    fn nudge(&mut self, now: DateTime<Local>) -> u64 {
        let method = self.settings.method;
        let result = match input::nudge_checked(method) {
            Ok((before, after)) if input::was_counted(before, after) => (LastResult::Ok, after),
            Ok(_) if method == Method::Invisible && input::ZERO_MOVE_WORKS => {
                // Hay equipos (algunos escritorios remotos, por ejemplo) que descartan un movimiento
                // de 0 píxeles. Se prueba con 1 píxel y, si funciona, se queda en ese modo.
                match input::nudge_checked(Method::Pixel) {
                    Ok((before, after)) if input::was_counted(before, after) => {
                        self.settings.method = Method::Pixel;
                        let _ = self.settings.save(&self.settings_path);
                        (LastResult::FellBack, after)
                    }
                    Ok((_, after)) => (LastResult::Blocked, after),
                    Err(e) => (err_result(e), input::idle_ms()),
                }
            }
            Ok((_, after)) => (LastResult::Blocked, after),
            Err(e) => (err_result(e), input::idle_ms()),
        };
        self.last_result = Some(result.0);
        let failed = matches!(result.0, LastResult::Blocked | LastResult::NoAccess);
        if !failed {
            self.nudges_today += 1;
            self.last_nudge = Some(now);
        }
        // Con la pantalla bloqueada no sirve de nada insistir cada segundo: se espera otra vuelta entera.
        self.target_ms = if failed {
            result.1 + pick_target(&self.settings)
        } else {
            pick_target(&self.settings)
        };
        result.1
    }
}

fn err_result(e: NudgeError) -> LastResult {
    match e {
        NudgeError::Blocked => LastResult::Blocked,
        NudgeError::NoAccess => LastResult::NoAccess,
    }
}

/// Espera hasta el siguiente movimiento. Con variación se acorta (nunca se alarga) hasta un 25 %,
/// para no pasarse nunca del tiempo que eliges.
fn pick_target(settings: &Settings) -> u64 {
    let base = settings.interval_secs as u64 * 1000;
    if settings.jitter {
        base - fastrand::u64(0..=base / 4)
    } else {
        base
    }
}

pub fn spawn(app: AppHandle, engine: Shared, on_change: impl Fn(&AppHandle, &Status) + Send + 'static) {
    std::thread::Builder::new()
        .name("keep-online".into())
        .spawn(move || {
            let mut last: Option<(Phase, Option<String>)> = None;
            loop {
                let status = engine.lock().unwrap().tick();
                let key = (status.phase, status.paused_until.clone());
                if last.as_ref() != Some(&key) {
                    on_change(&app, &status);
                    last = Some(key);
                }
                let _ = app.emit("status", &status);
                std::thread::sleep(Duration::from_secs(1));
            }
        })
        .expect("no se pudo arrancar el hilo del motor");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_never_exceeds_interval() {
        let s = Settings { interval_secs: 240, jitter: true, ..Default::default() };
        for _ in 0..1000 {
            let t = pick_target(&s);
            assert!(t <= 240_000 && t >= 180_000, "{t}");
        }
        let s = Settings { jitter: false, ..s };
        assert_eq!(pick_target(&s), 240_000);
    }
}
