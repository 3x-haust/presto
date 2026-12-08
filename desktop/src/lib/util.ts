import { lang, t } from './i18n';

export function ago(ms: number): string {
  const d = Date.now() - ms;
  if (d < 60_000) return t('time.justNow');
  if (d < 3_600_000) return t('time.minutes', { n: Math.floor(d / 60_000) });
  if (d < 86_400_000) return t('time.hours', { n: Math.floor(d / 3_600_000) });
  if (d < 7 * 86_400_000) return t('time.days', { n: Math.floor(d / 86_400_000) });
  return date(ms);
}

export function date(ms: number): string {
  return new Intl.DateTimeFormat(lang === 'ko' ? 'ko-KR' : 'en-US', { year: 'numeric', month: 'short', day: 'numeric' }).format(ms);
}

export function time(ms: number): string {
  return new Intl.DateTimeFormat(lang === 'ko' ? 'ko-KR' : 'en-US', { hour: 'numeric', minute: '2-digit' }).format(ms);
}

export function dayLabel(ms: number): string {
  const d = new Date(ms);
  const today = new Date();
  const y = new Date();
  y.setDate(today.getDate() - 1);
  if (d.toDateString() === today.toDateString()) return t('act.today');
  if (d.toDateString() === y.toDateString()) return t('act.yesterday');
  return date(ms);
}

export const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
export const mod = isMac ? '⌘' : 'Ctrl+';

export function cmdKey(e: KeyboardEvent): boolean {
  return isMac ? e.metaKey : e.ctrlKey;
}

export function typingTarget(e: Event): boolean {
  const el = e.target as HTMLElement | null;
  return !!el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || el.isContentEditable);
}

export function until(at: number): string {
  const d = Math.max(0, at - Date.now());
  if (d >= 2 * 86_400_000) return t('time.forDays', { n: Math.round(d / 86_400_000) });
  if (d >= 3_600_000) return t('time.forHours', { n: Math.round(d / 3_600_000) });
  return t('time.forMinutes', { n: Math.max(1, Math.round(d / 60_000)) });
}

export function kb(keys: string): string {
  if (isMac) return keys;
  return keys
    .replace(/⌃/g, 'Ctrl+')
    .replace(/⌘/g, 'Ctrl+')
    .replace(/⇧/g, 'Shift+')
    .replace(/⌥/g, 'Alt+')
    .replace(/↩/g, 'Enter')
    .replace(/⌫/g, 'Backspace');
}

export function tip(label: string, keys: string): string {
  return `${label}  ${kb(keys)}`;
}
