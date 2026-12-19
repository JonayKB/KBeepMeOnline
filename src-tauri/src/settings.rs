use std::fs;
use std::path::PathBuf;

use chrono::{Datelike, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};

/// Cómo se "toca" el ratón cuando toca hacerlo.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    /// Evento de movimiento de 0 píxeles: el cursor no se mueve, pero Windows lo cuenta como uso.
    Invisible,
    /// 1 píxel y vuelta en el mismo instante: el cursor termina donde estaba.
    Pixel,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct Schedule {
    pub enabled: bool,
    /// Minutos desde medianoche.
    pub start: u32,
    pub end: u32,
    /// Lunes primero.
    pub days: [bool; 7],
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            enabled: false,
            start: 8 * 60,
            end: 18 * 60,
            days: [true, true, true, true, true, false, false],
        }
    }
}

impl Schedule {
    /// ¿Está `now` dentro del horario? Si el horario está desactivado, siempre.
    /// Admite horarios que pasan de medianoche (22:00 → 06:00): el día que cuenta es el de inicio.
    pub fn contains(&self, now: NaiveDateTime) -> bool {
        if !self.enabled {
            return true;
        }
        let minute = now.hour() * 60 + now.minute();
        let today = now.weekday().num_days_from_monday() as usize;
        let yesterday = (today + 6) % 7;
        if self.start == self.end {
            return self.days[today];
        }
        if self.start < self.end {
            self.days[today] && minute >= self.start && minute < self.end
        } else {
            (self.days[today] && minute >= self.start) || (self.days[yesterday] && minute < self.end)
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub enabled: bool,
    /// Tiempo sin usar el equipo tras el que se hace un movimiento.
    pub interval_secs: u32,
    /// Acorta cada espera un poco al azar (hasta un 25 %) para que no sea un patrón fijo.
    pub jitter: bool,
    pub method: Method,
    /// Impide que la pantalla se apague y que el equipo entre en suspensión mientras está activo.
    pub keep_awake: bool,
    pub schedule: Schedule,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            interval_secs: 120,
            jitter: true,
            method: Method::Invisible,
            keep_awake: true,
            schedule: Schedule::default(),
        }
    }
}

pub const MIN_INTERVAL: u32 = 15;
pub const MAX_INTERVAL: u32 = 30 * 60;

impl Settings {
    pub fn sanitized(mut self) -> Self {
        self.interval_secs = self.interval_secs.clamp(MIN_INTERVAL, MAX_INTERVAL);
        self.schedule.start = self.schedule.start.min(24 * 60 - 1);
        self.schedule.end = self.schedule.end.min(24 * 60 - 1);
        self
    }

    pub fn load(path: &PathBuf) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
            .unwrap_or_default()
            .sanitized()
    }

    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Se escribe aparte y se renombra: un corte a mitad no deja el archivo roto.
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, text).map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn at(day: u32, h: u32, m: u32) -> NaiveDateTime {
        // 2026-12-14 es lunes
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap().and_hms_opt(h, m, 0).unwrap()
    }

    #[test]
    fn disabled_schedule_is_always_on() {
        let s = Schedule { enabled: false, ..Default::default() };
        assert!(s.contains(at(20, 3, 0)));
    }

    #[test]
    fn office_hours() {
        let s = Schedule { enabled: true, ..Default::default() };
        assert!(s.contains(at(14, 8, 0)));
        assert!(s.contains(at(14, 17, 59)));
        assert!(!s.contains(at(14, 18, 0)));
        assert!(!s.contains(at(14, 7, 59)));
        // sábado
        assert!(!s.contains(at(19, 10, 0)));
    }

    #[test]
    fn overnight_uses_start_day() {
        let s = Schedule { enabled: true, start: 22 * 60, end: 6 * 60, days: [false, false, false, false, true, false, false] };
        // viernes 23:00 sí, sábado 05:00 sí (empezó el viernes), sábado 23:00 no
        assert!(s.contains(at(18, 23, 0)));
        assert!(s.contains(at(19, 5, 0)));
        assert!(!s.contains(at(19, 23, 0)));
        assert!(!s.contains(at(18, 5, 0)));
    }

    #[test]
    fn old_or_partial_files_get_defaults() {
        let s: Settings = serde_json::from_str(r#"{"intervalSecs": 5}"#).unwrap();
        let s = s.sanitized();
        assert_eq!(s.interval_secs, MIN_INTERVAL);
        assert!(s.enabled);
        assert_eq!(s.method, Method::Invisible);
    }
}
