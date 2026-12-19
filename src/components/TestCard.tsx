import { useEffect, useRef, useState } from 'react';
import { api, TestResult } from '../api';
import { s } from '../styles/s';
import { Glyph } from './Glyphs';
import { Section } from './Controls';

const WAIT = 4;
const secs = (ms: number) => (ms / 1000).toFixed(1).replace('.', ',');

/** Comprueba en este equipo que el movimiento cuenta como uso para el sistema (y, por tanto, para Teams y demás). */
export default function TestCard() {
    const [count, setCount] = useState<number | null>(null);
    const [result, setResult] = useState<TestResult | null>(null);
    const timer = useRef<number | null>(null);

    useEffect(() => () => { if (timer.current) window.clearInterval(timer.current); }, []);

    const start = () => {
        setResult(null);
        setCount(WAIT);
        let left = WAIT;
        timer.current = window.setInterval(async () => {
            left -= 1;
            if (left > 0) {
                setCount(left);
                return;
            }
            if (timer.current) window.clearInterval(timer.current);
            setCount(null);
            setResult(await api.testNudge());
        }, 1000);
    };

    const moved = result && !result.blocked && result.idleBeforeMs < (WAIT - 1) * 1000;

    return (
        <Section title="Comprobar en este equipo">
            <p style={s.hint}>
                Pulsa y no toques el ratón ni el teclado durante {WAIT} segundos. Después se hace un toque y se mira si el sistema
                lo cuenta como uso: es el mismo dato que miran Teams, Slack, Discord u Outlook para ponerte «Ausente».
            </p>

            <div style={{ display: 'flex', alignItems: 'center', gap: '14px', marginTop: '14px' }}>
                <button type="button" className="hover-red" style={{ ...s.btnPrimary, minWidth: '150px', opacity: count !== null ? 0.6 : 1 }} disabled={count !== null} onClick={start}>
                    {count !== null ? `No toques nada… ${count}` : 'Probar ahora'}
                </button>
                {count !== null && <div style={s.spinner} />}
            </div>

            {result && (
                <div className="fade-in" style={{
                    marginTop: '14px', padding: '12px 14px', background: 'var(--bg-surface)', border: '1px solid var(--border)',
                    borderLeft: `3px solid ${result.counted ? 'var(--success)' : 'var(--warning)'}`, borderRadius: '0 8px 8px 0',
                    display: 'flex', gap: '10px', fontSize: '13px', lineHeight: 1.5, color: 'var(--text-soft)',
                }}>
                    <span style={{ color: result.counted ? 'var(--success)' : 'var(--warning)', marginTop: '1px' }}>
                        {result.counted ? <Glyph.check /> : <Glyph.alert />}
                    </span>
                    <span>
                        {result.blocked && 'Windows no aceptó el movimiento. ¿Está la pantalla bloqueada o hay una ventana de administrador delante?'}
                        {result.noAccess && 'Sin permiso para crear el ratón virtual (/dev/uinput). Mira el aviso de arriba.'}
                        {!result.blocked && !result.noAccess && moved && 'Has tocado algo durante la cuenta atrás. Vuelve a probar sin moverte.'}
                        {!result.blocked && !result.noAccess && !moved && result.counted &&
                            `Funciona. El equipo llevaba ${secs(result.idleBeforeMs)} s sin uso y tras el toque ${secs(result.idleAfterMs)} s. El cursor no se ha movido.`}
                        {!result.blocked && !result.noAccess && !moved && !result.counted &&
                            'El sistema no lo ha contado como uso. En Windows, cambia el movimiento a «1 píxel» y vuelve a probar.'}
                        {!result.supported && ' (En este sistema la prueba es simulada.)'}
                    </span>
                </div>
            )}
        </Section>
    );
}
