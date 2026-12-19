/** Gráficos propios (mismos trazos que el icono y la web). Sin emojis ni librerías de iconos. */

export function LogoMark({ size = 28, off = false }: { size?: number; off?: boolean }) {
    return (
        <svg width={size} height={size} viewBox="0 0 64 64" aria-hidden="true">
            <rect width="64" height="64" rx="14" fill={off ? '#202026' : '#E8192C'} />
            <path d="M20 13 L20 45 L28.5 37.5 L34 50 L40 47.4 L34.6 35 L46 34.6 Z" fill="#fff" stroke={off ? '#202026' : '#E8192C'} strokeWidth="2" strokeLinejoin="round" />
            <circle cx="49" cy="49" r="9" fill={off ? '#52525e' : '#22c55e'} stroke={off ? '#101013' : '#101013'} strokeWidth="4" />
        </svg>
    );
}

const base = { width: 16, height: 16, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', strokeWidth: 2, strokeLinecap: 'round' as const, strokeLinejoin: 'round' as const, 'aria-hidden': true };

export const Glyph = {
    pause: () => (<svg {...base}><path d="M9 5v14M15 5v14" /></svg>),
    play: () => (<svg {...base}><path d="M7 5l12 7-12 7z" /></svg>),
    check: () => (<svg {...base} strokeWidth={2.5}><path d="M20 6L9 17l-5-5" /></svg>),
    alert: () => (<svg {...base}><circle cx="12" cy="12" r="10" /><path d="M12 8v4M12 16h.01" /></svg>),
    lock: () => (<svg {...base}><path d="M6 10.5h12v9.5H6z M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5" /></svg>),
    refresh: () => (<svg {...base}><path d="M20 11a8 8 0 1 0-2.3 5.7M20 5v6h-6" /></svg>),
    cursor: () => (<svg {...base}><path d="M5 3l14 7-6 2-2 6z" /></svg>),
};
