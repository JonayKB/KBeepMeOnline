import { useCallback, useEffect, useState } from 'react';
import { getVersion } from '@tauri-apps/api/app';
import { api, formatInterval, fromHHMM, Method, Settings, Status, toHHMM } from './api';
import { s } from './styles/s';
import { LogoMark, Glyph } from './components/Glyphs';
import { Choice, Chip, Row, Section, Switch } from './components/Controls';
import StatusCard from './components/StatusCard';
import TestCard from './components/TestCard';

/** Pasos del deslizador de intervalo, en segundos. */
const STEPS = [15, 30, 45, 60, 90, 120, 150, 180, 210, 240, 270, 300, 420, 600, 900, 1200, 1800];
const PRESETS = [60, 120, 180, 240];
const DAYS = ['L', 'M', 'X', 'J', 'V', 'S', 'D'];
const DAY_NAMES = ['lunes', 'martes', 'miércoles', 'jueves', 'viernes', 'sábado', 'domingo'];
/** Teams (y Slack) marcan «Ausente» a los 5 minutos sin uso. */
const AWAY_AFTER = 300;

const METHODS = [
    { value: 'invisible' as Method, title: 'Invisible', hint: 'Movimiento de 0 píxeles. El cursor no se mueve nada.' },
    { value: 'pixel' as Method, title: '1 píxel', hint: 'Un píxel y vuelta al instante. Por si tu equipo ignora el invisible.' },
];

export default function App() {
    const [settings, setSettings] = useState<Settings | null>(null);
    const [status, setStatus] = useState<Status | null>(null);
    const [autostart, setAutostart] = useState(false);
    const [version, setVersion] = useState('');
    const [update, setUpdate] = useState<{ state: 'idle' | 'checking' | 'none' | 'available' | 'installing' | 'error'; version?: string; error?: string }>({ state: 'idle' });

    useEffect(() => {
        api.getSettings().then(setSettings);
        api.getStatus().then(setStatus);
        api.getAutostart().then(setAutostart).catch(() => setAutostart(false));
        getVersion().then(setVersion);
        const offStatus = api.onStatus(setStatus);
        const offSettings = api.onSettings(setSettings);
        return () => {
            offStatus.then((f) => f());
            offSettings.then((f) => f());
        };
    }, []);

    const save = useCallback((next: Settings) => {
        setSettings(next);
        api.saveSettings(next).then(setSettings).catch(console.error);
    }, []);

    const checkUpdate = async () => {
        setUpdate({ state: 'checking' });
        try {
            const info = await api.checkUpdate();
            setUpdate(info.available ? { state: 'available', version: info.available } : { state: 'none' });
        } catch (e) {
            setUpdate({ state: 'error', error: String(e) });
        }
    };

    const installUpdate = async () => {
        setUpdate((u) => ({ ...u, state: 'installing' }));
        try {
            await api.installUpdate();
        } catch (e) {
            setUpdate({ state: 'error', error: String(e) });
        }
    };

    if (!settings) {
        return <div style={{ height: '100%', display: 'grid', placeItems: 'center' }}><div style={s.spinner} /></div>;
    }

    const step = STEPS.reduce((best, v, i) => (Math.abs(v - settings.intervalSecs) < Math.abs(STEPS[best] - settings.intervalSecs) ? i : best), 0);
    const fill = `${(step / (STEPS.length - 1)) * 100}%`;
    const tooLong = settings.intervalSecs >= AWAY_AFTER;

    return (
        <div style={s.page}>
            <header style={{ position: 'sticky', top: 0, zIndex: 2, background: 'var(--bg-base)', padding: '18px 0 14px', maxWidth: '560px', margin: '0 auto' }}>
                <div style={s.rowBetween}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                        <LogoMark size={28} off={status?.phase !== 'watching'} />
                        <div style={{ display: 'flex', alignItems: 'baseline', gap: '6px', fontFamily: 'var(--font-display)', fontWeight: 800, fontSize: '18px', letterSpacing: '0.06em' }}>
                            <span style={{ color: 'var(--red)' }}>KB</span>
                            <span style={{ color: 'var(--text-muted)' }}>·</span>
                            <span>KEEP ONLINE</span>
                        </div>
                    </div>
                    <span style={s.badge('gray')}>v{version}</span>
                </div>
            </header>

            <main style={s.stack}>
                {status && !status.supported && (
                    <div style={{ ...s.badge('warning'), alignSelf: 'flex-start' }}>Modo simulado: este sistema no está soportado</div>
                )}

                <StatusCard
                    status={status}
                    enabled={settings.enabled}
                    onToggle={(enabled) => save({ ...settings, enabled })}
                    onPause={(m) => api.pause(m).then(setStatus)}
                />

                <Section title="Cada cuánto" right={<span style={s.badge(tooLong ? 'warning' : 'red')}>{formatInterval(settings.intervalSecs)}</span>}>
                    <p style={{ ...s.hint, marginBottom: '14px' }}>
                        Tiempo sin tocar el equipo tras el que hace un toque. Mientras lo usas (escribes, juegas, mueves el ratón) no hace nada.
                    </p>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: '8px', marginBottom: '16px' }}>
                        {PRESETS.map((p) => (
                            <Chip key={p} active={settings.intervalSecs === p} onClick={() => save({ ...settings, intervalSecs: p })}>{p / 60} min</Chip>
                        ))}
                    </div>
                    <input
                        type="range"
                        min={0}
                        max={STEPS.length - 1}
                        value={step}
                        aria-label="Intervalo"
                        aria-valuetext={formatInterval(settings.intervalSecs)}
                        style={{ ['--fill' as string]: fill }}
                        onChange={(e) => save({ ...settings, intervalSecs: STEPS[Number(e.target.value)] })}
                    />
                    <div style={{ ...s.rowBetween, marginTop: '6px' }}>
                        <span style={s.label}>15 s</span>
                        <span style={s.label}>30 min</span>
                    </div>
                    {tooLong && (
                        <p style={{ ...s.hint, color: 'var(--warning)', marginTop: '10px' }}>
                            Teams y Slack te ponen «Ausente» a los 5 minutos. Con este intervalo pueden llegar a hacerlo antes del toque.
                        </p>
                    )}
                    <div style={s.divider} />
                    <Row title="Variar un poco" hint="Acorta cada espera hasta un 25 % al azar, para que no sea siempre igual. Nunca la alarga.">
                        <Switch checked={settings.jitter} onChange={(jitter) => save({ ...settings, jitter })} label="Variar el intervalo" />
                    </Row>
                </Section>

                <Section title="Movimiento">
                    {status?.platform === 'linux' ? (
                        <p style={s.hint}>
                            En Linux usa un ratón virtual que se mueve 1 píxel y vuelve al instante (el sistema ignora los movimientos de 0 píxeles).
                            Funciona igual en Wayland y en X11, y no se nota.
                        </p>
                    ) : (
                        <>
                            <Choice value={settings.method} options={METHODS} onChange={(method) => save({ ...settings, method })} />
                            <p style={{ ...s.hint, marginTop: '12px' }}>
                                Ninguno de los dos se nota: el cursor acaba donde estaba y los juegos no reciben giro de cámara.
                            </p>
                        </>
                    )}
                </Section>

                <Section title="Horario" right={<Switch checked={settings.schedule.enabled} onChange={(enabled) => save({ ...settings, schedule: { ...settings.schedule, enabled } })} label="Usar horario" />}>
                    <p style={s.hint}>
                        {settings.schedule.enabled ? 'Solo te mantiene en línea en estas horas y días.' : 'Desactivado: funciona a cualquier hora, todos los días.'}
                    </p>
                    {settings.schedule.enabled && (
                        <div className="fade-in" style={{ marginTop: '14px', display: 'flex', flexDirection: 'column', gap: '14px' }}>
                            <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                                <span style={s.label}>De</span>
                                <input type="time" aria-label="Hora de inicio" value={toHHMM(settings.schedule.start)} onChange={(e) => save({ ...settings, schedule: { ...settings.schedule, start: fromHHMM(e.target.value) } })} />
                                <span style={s.label}>a</span>
                                <input type="time" aria-label="Hora de fin" value={toHHMM(settings.schedule.end)} onChange={(e) => save({ ...settings, schedule: { ...settings.schedule, end: fromHHMM(e.target.value) } })} />
                            </div>
                            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(7, 1fr)', gap: '6px' }}>
                                {DAYS.map((d, i) => (
                                    <Chip key={d} label={DAY_NAMES[i]} active={settings.schedule.days[i]} onClick={() => {
                                        const days = [...settings.schedule.days];
                                        days[i] = !days[i];
                                        save({ ...settings, schedule: { ...settings.schedule, days } });
                                    }}>{d}</Chip>
                                ))}
                            </div>
                        </div>
                    )}
                </Section>

                <Section title="Sistema">
                    <div style={{ display: 'flex', flexDirection: 'column', gap: '14px' }}>
                        <Row title={status?.platform === 'linux' ? 'Iniciar con la sesión' : 'Iniciar con Windows'} hint="Arranca sin ventana, solo con el icono junto al reloj.">
                            <Switch checked={autostart} onChange={(v) => api.setAutostart(v).then(setAutostart)} label="Iniciar con el sistema" />
                        </Row>
                        <Row title="Mantener la pantalla encendida" hint="Mientras está activo, la pantalla no se apaga y el equipo no se suspende.">
                            <Switch checked={settings.keepAwake} onChange={(keepAwake) => save({ ...settings, keepAwake })} label="Mantener la pantalla encendida" />
                        </Row>
                    </div>
                </Section>

                <TestCard />

                <footer style={{ ...s.rowBetween, padding: '4px 2px', flexWrap: 'wrap' }}>
                    <span style={{ ...s.hint, fontSize: '12px' }}>
                        {update.state === 'idle' && 'Se actualiza solo.'}
                        {update.state === 'checking' && 'Buscando…'}
                        {update.state === 'none' && 'Tienes la última versión.'}
                        {update.state === 'available' && `Versión ${update.version} disponible.`}
                        {update.state === 'installing' && `Instalando ${update.version}…`}
                        {update.state === 'error' && 'No se pudo comprobar.'}
                    </span>
                    {update.state === 'available' ? (
                        <button type="button" className="hover-red" style={s.btnPrimary} onClick={installUpdate}>Actualizar</button>
                    ) : (
                        <button type="button" className="hover-raise" style={{ ...s.btnSecondary, display: 'inline-flex', alignItems: 'center', gap: '6px' }} disabled={update.state === 'checking' || update.state === 'installing'} onClick={checkUpdate}>
                            <Glyph.refresh /> Buscar actualizaciones
                        </button>
                    )}
                </footer>
            </main>
        </div>
    );
}
