# KB Keep Online

App para **Windows y Linux** (.exe/.msi, .rpm para Fedora, .deb y AppImage) que evita que Teams, Slack, Discord u Outlook te marquen como **ausente**.
Solo actúa cuando el equipo lleva el tiempo que elijas sin ningún uso, y entonces envía un movimiento de
ratón de **0 píxeles**: el cursor no se mueve, los juegos no reciben giro de cámara y, mientras escribes
o juegas, no hace nada.

Web: https://online.jonaykb.com · Descarga: [última versión](https://github.com/JonayKB/KBeepMeOnline/releases/latest)

## Cómo funciona

Windows guarda cuándo fue el último evento de teclado o ratón (`GetLastInputInfo`). Las apps de escritorio
lo usan para saber si sigues delante: Electron lo expone como `powerMonitor.getSystemIdleTime()`, que es
lo que usan Teams clásico, Slack y Discord. Un evento inyectado con `SendInput` pone ese contador a cero
igual que uno real.

1. Cada segundo mira el tiempo sin uso.
2. Si llega al intervalo (2 min por defecto, acortado al azar hasta un 25 % si «Variar» está activo), hace el toque.
3. Comprueba que el contador ha vuelto a cero. Si el modo invisible no ha contado, pasa solo a «1 píxel»
   (1 px y vuelta en el mismo `SendInput`, y el cursor se recoloca en su sitio).
4. Con la pantalla bloqueada Windows rechaza el evento: se avisa y se espera otra vuelta.

Además: horario (horas y días), mantener la pantalla encendida (`SetThreadExecutionState`), inicio con
Windows (sin ventana), icono en la bandeja con pausa de 30 min / 1 h, y prueba «Probar ahora» en la propia app.

## Linux

- Tiempo sin uso: GNOME (`org.gnome.Mutter.IdleMonitor`) o KDE (`org.freedesktop.ScreenSaver`) por D-Bus; si no, X11.
- Movimiento: ratón virtual con `uinput` (vale en Wayland y X11). El núcleo descarta los movimientos de 0 px,
  así que siempre es 1 px y vuelta.
- Permiso: los .deb/.rpm instalan `/usr/lib/udev/rules.d/70-kb-keep-online.rules` (`TAG+="uaccess"`) y cargan
  `uinput`. Con el AppImage, la app enseña el comando para crear la regla.
- Pantalla encendida: `org.freedesktop.ScreenSaver.Inhibit`.
- En GNOME el icono de bandeja necesita la extensión «AppIndicator and KStatusNotifierItem Support».

Probado en Fedora con GNOME en Wayland: `cargo test --lib real_idle_linux -- --ignored --nocapture`
(58,9 s → 0,06 s) y `tools/idle-probe` con `--ozone-platform=wayland` (6 s → 0 s).

## Comprobado en Windows

El workflow [`idle-check.yml`](.github/workflows/idle-check.yml) lo prueba en un Windows real de GitHub Actions
en cada cambio de `input.rs`:

- `cargo test --lib real_idle -- --ignored`: espera a que el equipo lleve 3 s sin uso, hace el toque con cada
  método y comprueba con `GetLastInputInfo` que el contador vuelve a cero y que el cursor no se ha movido.
- `tools/idle-probe`: una app Electron lee `powerMonitor.getSystemIdleTime()` antes y después de lanzar
  `kb-keep-online.exe --nudge invisible|pixel`.

## Desarrollo

```bash
npm install
npm run tauri dev        # fuera de Windows el movimiento se simula
npm run type-check
cd src-tauri && cargo test --lib
```

Capturas de la interfaz sin Tauri: `npm run dev` y abre `http://localhost:1420/tools/preview/?s=watching`.

## Publicar una versión

1. Sube la versión en `src-tauri/tauri.conf.json` (y `package.json` / `Cargo.toml`).
2. Push a `main`: `release.yml` crea el tag `vX.Y.Z` y un release en **borrador** con el instalador NSIS/MSI firmado.
3. Publica el borrador en GitHub: `publishUpdate.yml` ejecuta `release keep-online` en el VPS, que sirve
   `latest.json` en `https://me.jonaykb.com/keep-online/` para el auto-updater.

Secrets: `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (clave propia, en `~/.tauri/kb-keep-online.key` de tu equipo),
`WG_CONFIG`, `VPS_DEPLOY_KEY`, `VPS_KNOWN_HOSTS` y la variable `VPS_HOST`.

La web (`presentacion/`) se publica en GitHub Pages con `pages.yml`.
