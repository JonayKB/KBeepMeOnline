// Vista de la interfaz sin Tauri, con datos de ejemplo, para sacar capturas de la web:
// npm run dev  →  http://localhost:1420/tools/preview/?s=watching&scroll=0
import { mockIPC } from '@tauri-apps/api/mocks';

const p = new URLSearchParams(location.search);
const scenario = p.get('s') ?? 'watching';

const settings = {
    enabled: scenario !== 'disabled',
    intervalSecs: Number(p.get('interval') ?? 120),
    jitter: true,
    method: p.get('method') ?? 'invisible',
    keepAwake: true,
    schedule: { enabled: scenario === 'schedule', start: 480, end: 1080, days: [true, true, true, true, true, false, false] },
};

const status = {
    phase: scenario === 'paused' ? 'paused' : scenario === 'disabled' ? 'disabled' : 'watching',
    idleMs: Number(p.get('idle') ?? 74000),
    targetMs: 108000,
    nudgesToday: Number(p.get('n') ?? 37),
    lastNudge: '11:42:08',
    lastResult: 'ok',
    pausedUntil: scenario === 'paused' ? '13:30' : null,
    supported: true,
};

mockIPC((cmd, args) => {
    switch (cmd) {
        case 'get_settings': return settings;
        case 'save_settings': return (args as { settings: unknown }).settings;
        case 'get_status': return status;
        case 'get_autostart': return true;
        case 'test_nudge': return { idleBeforeMs: 4012, idleAfterMs: 62, counted: true, blocked: false, supported: true };
        case 'plugin:app|version': return '1.0.0';
        case 'plugin:event|listen': return 1;
        default: return null;
    }
});

await import('../../src/main');

const scroll = Number(p.get('scroll') ?? 0);
const auto = p.get('test') === '1';
setTimeout(() => {
    document.querySelector('[style*="overflow-y: auto"]')?.scrollTo(0, scroll);
    if (auto) {
        const btn = [...document.querySelectorAll('button')].find((b) => b.textContent?.includes('Probar ahora'));
        btn?.click();
    }
}, 300);
