// Uso: KB_EXE=ruta\kb-keep-online.exe npx electron .
// Espera a que el equipo lleve unos segundos sin uso, lanza un movimiento con cada método y mira
// si powerMonitor.getSystemIdleTime() (lo que consultan las apps Electron para ponerte "Ausente")
// vuelve a cero. Sale con código 1 si algún método no cuenta.
const { app, powerMonitor } = require('electron');
const { execFileSync } = require('child_process');

const exe = process.env.KB_EXE;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitIdle(seconds) {
  for (let i = 0; i < 120 && powerMonitor.getSystemIdleTime() < seconds; i++) await sleep(500);
  return powerMonitor.getSystemIdleTime();
}

app.whenReady().then(async () => {
  let failed = false;
  for (const method of ['invisible', 'pixel']) {
    const before = await waitIdle(6);
    const state = powerMonitor.getSystemIdleState(5);
    execFileSync(exe, ['--nudge', method]);
    await sleep(1200);
    const after = powerMonitor.getSystemIdleTime();
    const afterState = powerMonitor.getSystemIdleState(5);
    const ok = before >= 6 && after <= 1;
    failed ||= !ok;
    console.log(`${ok ? 'OK ' : 'FALLO'} ${method}: idle ${before}s (${state}) -> ${after}s (${afterState})`);
  }
  app.exit(failed ? 1 : 0);
});
