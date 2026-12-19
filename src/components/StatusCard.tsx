import { Status, formatDuration } from '../api';
import { s } from '../styles/s';
import { Glyph } from './Glyphs';
import { Switch } from './Controls';

const TITLE: Record<Status['phase'], string> = {
    watching: 'En línea',
    paused: 'En pausa',
    disabled: 'Desactivado',
    offSchedule: 'Fuera de horario',
};

function subtitle(st: Status): string {
    switch (st.phase) {
        case 'watching':
            return st.idleMs < 3000
                ? 'Estás usando el equipo: no hace falta tocar nada.'
                : `Sin uso desde hace ${formatDuration(st.idleMs)}. El próximo toque, a los ${formatDuration(st.targetMs)}.`;
        case 'paused':
            return st.pausedUntil ? `Vuelve a funcionar solo a las ${st.pausedUntil}.` : 'Pausado.';
        case 'disabled':
            return 'No se mueve nada. Las apps te marcarán ausente como siempre.';
        case 'offSchedule':
            return 'Fuera del horario que has elegido, así que no hace nada.';
    }
}

export default function StatusCard({ status, enabled, onToggle, onPause }: {
    status: Status | null;
    enabled: boolean;
    onToggle: (v: boolean) => void;
    onPause: (minutes: number | null) => void;
}) {
    const st = status;
    const watching = st?.phase === 'watching';
    const pct = st && watching ? Math.min(100, (st.idleMs / Math.max(1, st.targetMs)) * 100) : 0;
    const dot = watching ? 'var(--success)' : st?.phase === 'paused' ? 'var(--warning)' : 'var(--text-muted)';

    return (
        <section style={s.cardAccent} className="fade-in" aria-live="polite">
            <div style={s.rowBetween}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '14px', minWidth: 0 }}>
                    <span style={{ position: 'relative', width: '12px', height: '12px', flexShrink: 0 }}>
                        {watching && (
                            <span style={{ position: 'absolute', inset: 0, borderRadius: '50%', background: dot, animation: 'ping 2.4s ease-out infinite' }} />
                        )}
                        <span style={{ position: 'absolute', inset: 0, borderRadius: '50%', background: dot }} />
                    </span>
                    <div style={{ minWidth: 0 }}>
                        <h1 style={{ fontFamily: 'var(--font-display)', fontSize: '30px', fontWeight: 800, textTransform: 'uppercase', letterSpacing: '-0.01em', lineHeight: 1 }}>
                            {st ? TITLE[st.phase] : '…'}
                        </h1>
                    </div>
                </div>
                <Switch checked={enabled} onChange={onToggle} label="Activar KB Keep Online" />
            </div>

            <p style={{ ...s.hint, marginTop: '10px', minHeight: '40px' }}>{st ? subtitle(st) : ''}</p>

            <div style={{ display: 'flex', alignItems: 'center', gap: '12px', marginTop: '6px' }}>
                <div style={{ flex: 1, height: '6px', background: 'var(--bg-raised)', borderRadius: '3px', overflow: 'hidden' }}>
                    <div style={{ height: '100%', width: `${pct}%`, background: 'var(--red)', borderRadius: '3px', transition: 'width 0.9s linear' }} />
                </div>
                <span style={{ fontFamily: 'var(--font-display)', fontSize: '13px', fontWeight: 700, color: 'var(--text-secondary)', minWidth: '84px', textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}>
                    {st && watching ? `${formatDuration(st.idleMs)} / ${formatDuration(st.targetMs)}` : '—'}
                </span>
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '10px', marginTop: '16px' }}>
                <Stat label="Toques hoy" value={st ? String(st.nudgesToday) : '0'} />
                <Stat label="Último" value={st?.lastNudge ?? '—'} />
            </div>

            {st?.lastResult === 'blocked' && (
                <div style={{ ...notice, borderLeftColor: 'var(--warning)' }}>
                    <span style={{ color: 'var(--warning)' }}><Glyph.lock /></span>
                    El sistema no aceptó el último movimiento. Suele pasar con la pantalla bloqueada: ahí todas las apps te ven ausente igualmente.
                </div>
            )}
            {st?.lastResult === 'noAccess' && (
                <div style={{ ...notice, borderLeftColor: 'var(--warning)' }}>
                    <span style={{ color: 'var(--warning)' }}><Glyph.lock /></span>
                    <span>Sin permiso para el ratón virtual (<code>/dev/uinput</code>). Los paquetes .deb y .rpm lo configuran solos; con el AppImage,
                        ejecuta una vez <code style={{ userSelect: 'text' }}>{UDEV_CMD}</code> y vuelve a iniciar sesión.</span>
                </div>
            )}
            {st?.lastResult === 'fellBack' && (
                <div style={notice}>
                    <span style={{ color: 'var(--red)' }}><Glyph.alert /></span>
                    Este equipo ignoraba el movimiento invisible, así que se ha cambiado a «1 píxel».
                </div>
            )}

            {enabled && (
                <div style={{ display: 'flex', gap: '8px', marginTop: '16px', flexWrap: 'wrap', alignItems: 'center' }}>
                    {st?.phase !== 'paused' && <span style={{ ...s.label, marginRight: '4px' }}>Pausar</span>}
                    {st?.phase === 'paused' ? (
                        <button type="button" style={{ ...s.btnPrimary, display: 'inline-flex', alignItems: 'center', gap: '8px' }} className="hover-red" onClick={() => onPause(null)}>
                            <Glyph.play /> Reanudar
                        </button>
                    ) : (
                        <>
                            <button type="button" style={pauseBtn} className="hover-raise" onClick={() => onPause(30)}><Glyph.pause /> 30 min</button>
                            <button type="button" style={pauseBtn} className="hover-raise" onClick={() => onPause(60)}><Glyph.pause /> 1 hora</button>
                            <button type="button" style={pauseBtn} className="hover-raise" onClick={() => onPause(180)}><Glyph.pause /> 3 horas</button>
                        </>
                    )}
                </div>
            )}
        </section>
    );
}

export const UDEV_CMD = 'echo \'KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"\' | sudo tee /etc/udev/rules.d/70-kb-keep-online.rules';

const pauseBtn = { ...s.btnSecondary, display: 'inline-flex', alignItems: 'center', gap: '6px' };

const notice = {
    display: 'flex',
    gap: '10px',
    alignItems: 'flex-start',
    marginTop: '14px',
    padding: '12px 14px',
    background: 'var(--bg-surface)',
    border: '1px solid var(--border)',
    borderLeft: '3px solid var(--red)',
    borderRadius: '0 8px 8px 0',
    fontSize: '13px',
    color: 'var(--text-soft)',
    lineHeight: 1.5,
};

function Stat({ label, value }: { label: string; value: string }) {
    return (
        <div style={{ background: 'var(--bg-surface)', border: '1px solid var(--border)', borderRadius: '8px', padding: '10px 12px' }}>
            <div style={s.label}>{label}</div>
            <div style={{ fontFamily: 'var(--font-display)', fontSize: '22px', fontWeight: 800, marginTop: '2px', fontVariantNumeric: 'tabular-nums' }}>{value}</div>
        </div>
    );
}
