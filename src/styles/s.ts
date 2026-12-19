import { CSSProperties } from 'react';

/** Estilos compartidos, mismos valores que baseStyles.ts de KB Slot Engine. */
export const s = {
    page: {
        height: '100%',
        overflowY: 'auto',
        padding: '0 20px 24px',
    } as CSSProperties,

    stack: {
        display: 'flex',
        flexDirection: 'column',
        gap: '14px',
        maxWidth: '560px',
        margin: '0 auto',
    } as CSSProperties,

    card: {
        backgroundColor: 'var(--bg-card)',
        borderRadius: '10px',
        padding: '18px 20px',
        border: '1px solid var(--border)',
    } as CSSProperties,

    cardAccent: {
        backgroundColor: 'var(--bg-card)',
        borderRadius: '10px',
        padding: '20px',
        border: '1px solid var(--border)',
        borderTop: '2px solid var(--red)',
    } as CSSProperties,

    label: {
        fontFamily: 'var(--font-display)',
        fontSize: '10px',
        fontWeight: 700,
        textTransform: 'uppercase',
        letterSpacing: '0.12em',
        color: 'var(--text-muted)',
    } as CSSProperties,

    sectionTitle: {
        fontFamily: 'var(--font-display)',
        fontSize: '16px',
        fontWeight: 800,
        textTransform: 'uppercase',
        letterSpacing: '0.04em',
        color: 'var(--text-primary)',
    } as CSSProperties,

    rowTitle: {
        fontSize: '14px',
        fontWeight: 600,
        color: 'var(--text-primary)',
    } as CSSProperties,

    hint: {
        fontSize: '13px',
        color: 'var(--text-secondary)',
        lineHeight: 1.5,
    } as CSSProperties,

    rowBetween: {
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        gap: '16px',
    } as CSSProperties,

    divider: {
        height: '1px',
        background: 'var(--border)',
        margin: '14px 0',
    } as CSSProperties,

    btnPrimary: {
        fontFamily: 'var(--font-display)',
        fontSize: '13px',
        fontWeight: 700,
        textTransform: 'uppercase',
        letterSpacing: '0.08em',
        padding: '9px 18px',
        borderRadius: '6px',
        background: 'var(--red)',
        color: '#fff',
        border: 'none',
        cursor: 'pointer',
        transition: 'background 0.15s',
    } as CSSProperties,

    btnSecondary: {
        fontFamily: 'var(--font-display)',
        fontSize: '13px',
        fontWeight: 700,
        textTransform: 'uppercase',
        letterSpacing: '0.08em',
        padding: '8px 16px',
        borderRadius: '6px',
        background: 'transparent',
        color: 'var(--text-primary)',
        border: '1px solid var(--border)',
        cursor: 'pointer',
        transition: 'background 0.15s',
    } as CSSProperties,

    spinner: {
        width: '14px',
        height: '14px',
        border: '2px solid var(--red)',
        borderTopColor: 'transparent',
        borderRadius: '50%',
        flexShrink: 0,
        animation: 'spin 0.8s linear infinite',
    } as CSSProperties,

    badge: (variant: 'red' | 'success' | 'warning' | 'gray'): CSSProperties => {
        const map: Record<string, CSSProperties> = {
            red: { background: 'var(--red-dim)', color: 'var(--red)', border: '1px solid var(--border-red)' },
            success: { background: 'var(--success-dim)', color: 'var(--success)', border: '1px solid var(--success-border)' },
            warning: { background: 'var(--warning-dim)', color: 'var(--warning)', border: '1px solid var(--warning-border)' },
            gray: { background: 'var(--bg-surface)', color: 'var(--text-secondary)', border: '1px solid var(--border)' },
        };
        return {
            display: 'inline-flex',
            alignItems: 'center',
            gap: '6px',
            fontFamily: 'var(--font-display)',
            fontSize: '10px',
            fontWeight: 700,
            textTransform: 'uppercase',
            letterSpacing: '0.1em',
            padding: '3px 8px',
            borderRadius: '4px',
            whiteSpace: 'nowrap',
            ...map[variant],
        };
    },
};
