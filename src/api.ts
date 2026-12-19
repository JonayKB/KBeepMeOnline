import { invoke } from '@tauri-apps/api/core';
import { listen, UnlistenFn } from '@tauri-apps/api/event';

export type Method = 'invisible' | 'pixel';
export type Phase = 'watching' | 'paused' | 'disabled' | 'offSchedule';
export type LastResult = 'ok' | 'fellBack' | 'blocked' | 'noAccess';

export interface Schedule {
    enabled: boolean;
    start: number;
    end: number;
    days: boolean[];
}

export interface Settings {
    enabled: boolean;
    intervalSecs: number;
    jitter: boolean;
    method: Method;
    keepAwake: boolean;
    schedule: Schedule;
}

export interface Status {
    phase: Phase;
    idleMs: number;
    targetMs: number;
    nudgesToday: number;
    lastNudge: string | null;
    lastResult: LastResult | null;
    pausedUntil: string | null;
    supported: boolean;
    platform: string;
}

export interface TestResult {
    idleBeforeMs: number;
    idleAfterMs: number;
    counted: boolean;
    blocked: boolean;
    noAccess: boolean;
    supported: boolean;
}

export interface UpdateInfo {
    current: string;
    available: string | null;
}

export const api = {
    getSettings: () => invoke<Settings>('get_settings'),
    saveSettings: (settings: Settings) => invoke<Settings>('save_settings', { settings }),
    getStatus: () => invoke<Status>('get_status'),
    pause: (minutes: number | null) => invoke<Status>('pause', { minutes }),
    testNudge: () => invoke<TestResult>('test_nudge'),
    getAutostart: () => invoke<boolean>('get_autostart'),
    setAutostart: (enabled: boolean) => invoke<boolean>('set_autostart', { enabled }),
    checkUpdate: () => invoke<UpdateInfo>('check_update'),
    installUpdate: () => invoke<boolean>('install_update'),
    onStatus: (cb: (s: Status) => void): Promise<UnlistenFn> => listen<Status>('status', (e) => cb(e.payload)),
    onSettings: (cb: (s: Settings) => void): Promise<UnlistenFn> => listen<Settings>('settings', (e) => cb(e.payload)),
};

export function formatDuration(ms: number): string {
    const total = Math.max(0, Math.floor(ms / 1000));
    const m = Math.floor(total / 60);
    const s = total % 60;
    return `${m}:${s.toString().padStart(2, '0')}`;
}

export function formatInterval(secs: number): string {
    if (secs < 60) return `${secs} s`;
    const m = Math.floor(secs / 60);
    const s = secs % 60;
    return s ? `${m} min ${s} s` : `${m} min`;
}

export const toHHMM = (min: number) => `${String(Math.floor(min / 60)).padStart(2, '0')}:${String(min % 60).padStart(2, '0')}`;
export const fromHHMM = (v: string) => {
    const [h, m] = v.split(':').map(Number);
    return (h || 0) * 60 + (m || 0);
};
