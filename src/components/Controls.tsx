import { CSSProperties, ReactNode } from 'react';
import { s } from '../styles/s';

export function Switch({ checked, onChange, disabled, label }: { checked: boolean; onChange: (v: boolean) => void; disabled?: boolean; label: string }) {
    return (
        <button
            type="button"
            role="switch"
            aria-checked={checked}
            aria-label={label}
            disabled={disabled}
            onClick={() => onChange(!checked)}
            style={{
                width: '36px',
                height: '20px',
                borderRadius: '10px',
                border: 'none',
                padding: '2px',
                display: 'flex',
                alignItems: 'center',
                justifyContent: checked ? 'flex-end' : 'flex-start',
                background: checked ? 'var(--red)' : 'var(--bg-raised)',
                cursor: disabled ? 'default' : 'pointer',
                opacity: disabled ? 0.5 : 1,
                transition: 'background 0.15s',
                flexShrink: 0,
            }}
        >
            <span style={{ width: '16px', height: '16px', borderRadius: '50%', background: '#fff', boxShadow: '0 1px 2px rgba(0,0,0,0.3)' }} />
        </button>
    );
}

export function Section({ title, children, right }: { title: string; children: ReactNode; right?: ReactNode }) {
    return (
        <section style={s.card} className="fade-in">
            <div style={{ ...s.rowBetween, marginBottom: '14px' }}>
                <h2 style={s.sectionTitle}>{title}</h2>
                {right}
            </div>
            {children}
        </section>
    );
}

export function Row({ title, hint, children }: { title: string; hint?: ReactNode; children: ReactNode }) {
    return (
        <div style={s.rowBetween}>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '3px', minWidth: 0 }}>
                <span style={s.rowTitle}>{title}</span>
                {hint && <span style={s.hint}>{hint}</span>}
            </div>
            {children}
        </div>
    );
}

export function Chip({ active, onClick, children, style, label }: { active: boolean; onClick: () => void; children: ReactNode; style?: CSSProperties; label?: string }) {
    return (
        <button
            type="button"
            aria-pressed={active}
            aria-label={label}
            onClick={onClick}
            className={active ? undefined : 'hover-raise'}
            style={{
                fontFamily: 'var(--font-display)',
                fontSize: '13px',
                fontWeight: 700,
                letterSpacing: '0.06em',
                textTransform: 'uppercase',
                padding: '7px 0',
                borderRadius: '6px',
                cursor: 'pointer',
                border: `1px solid ${active ? 'var(--border-red)' : 'var(--border)'}`,
                background: active ? 'var(--red-dim)' : 'var(--bg-surface)',
                color: active ? 'var(--red)' : 'var(--text-secondary)',
                transition: 'background 0.15s, color 0.15s',
                ...style,
            }}
        >
            {children}
        </button>
    );
}

export interface Option<T> {
    value: T;
    title: string;
    hint: string;
}

/** Elección entre opciones con explicación (método de movimiento). */
export function Choice<T extends string>({ value, options, onChange }: { value: T; options: Option<T>[]; onChange: (v: T) => void }) {
    return (
        <div role="radiogroup" style={{ display: 'grid', gridTemplateColumns: `repeat(${options.length}, 1fr)`, gap: '8px' }}>
            {options.map((o) => {
                const active = o.value === value;
                return (
                    <button
                        key={o.value}
                        type="button"
                        role="radio"
                        aria-checked={active}
                        onClick={() => onChange(o.value)}
                        className={active ? undefined : 'hover-raise'}
                        style={{
                            textAlign: 'left',
                            padding: '12px 14px',
                            borderRadius: '8px',
                            cursor: 'pointer',
                            background: active ? 'var(--red-dim)' : 'var(--bg-surface)',
                            border: `1px solid ${active ? 'var(--border-red)' : 'var(--border)'}`,
                            borderLeft: `3px solid ${active ? 'var(--red)' : 'var(--border)'}`,
                            display: 'flex',
                            flexDirection: 'column',
                            gap: '4px',
                            transition: 'background 0.15s',
                        }}
                    >
                        <span style={{ ...s.sectionTitle, fontSize: '14px', color: active ? 'var(--red)' : 'var(--text-primary)' }}>{o.title}</span>
                        <span style={{ ...s.hint, fontSize: '12px' }}>{o.hint}</span>
                    </button>
                );
            })}
        </div>
    );
}
