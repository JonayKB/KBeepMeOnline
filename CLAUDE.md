# KB Keep Online — instrucciones para Claude

App para Windows y Linux (Tauri 2 + Rust + React/TS) que evita que Teams y similares marquen "ausente":
cuando el equipo lleva el intervalo sin uso, inyecta un movimiento de ratón de 0 px con `SendInput`.

## Commits

- Conventional Commits en inglés. Autor `JonayKB <jonaykb@gmail.com>`. Sin autoría de Claude.

## Estructura

- `src-tauri/src/input.rs`: todo lo que toca Windows (`GetLastInputInfo`, `SendInput`, `SetThreadExecutionState`).
  Linux en `input_linux.rs` (D-Bus/X11 para el tiempo sin uso, `uinput` para el movimiento, regla udev en `src-tauri/linux/`). Pruebas reales `real_idle` (ignoradas, solo Windows).
- `src-tauri/src/engine.rs`: bucle de 1 s, decide cuándo tocar, cambia a "1 píxel" si el invisible no cuenta.
- `src-tauri/src/settings.rs`: ajustes en `settings.json` (carpeta de config de la app) y horario.
- `src-tauri/src/tray.rs`, `updates.rs` (updater de Tauri, se instala solo), `lib.rs` (comandos).
- `src/`: una sola pantalla. Estilo de KB Slot Engine (rojo `#E8192C`, Barlow / Barlow Condensed locales,
  estilos en objetos `CSSProperties` en `styles/s.ts`). Sin emojis ni librerías de iconos (`components/Glyphs.tsx`).
- `presentacion/`: web estática (GitHub Pages, online.jonaykb.com), misma estructura que la de KB Teeth.
  Capturas en `img/` sacadas de `tools/preview/` (interfaz con datos falsos). Si cambia la interfaz, actualízalas.
- `tools/idle-probe/`: comprobación con Electron `powerMonitor` (lo que usan Teams clásico/Slack/Discord).

## Releases

Igual que KB Slot Engine y KB MC Launcher: versión en `tauri.conf.json` → push a `main` → borrador →
publicar → `release keep-online` en el VPS (`https://me.jonaykb.com/keep-online/latest.json`).
