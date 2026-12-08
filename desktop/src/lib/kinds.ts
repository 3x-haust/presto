import type { ItemType } from './types';

export interface KindMeta {
  type: ItemType;
  icon: string;
  hue: string;
}

export const KINDS: KindMeta[] = [
  { type: 'login', icon: 'key', hue: 'var(--hue-violet)' },
  { type: 'card', icon: 'card', hue: 'var(--hue-orange)' },
  { type: 'identity', icon: 'user', hue: 'var(--hue-blue)' },
  { type: 'note', icon: 'note', hue: 'var(--hue-amber)' },
  { type: 'bank_account', icon: 'bank', hue: 'var(--hue-green)' },
  { type: 'national_id', icon: 'idcard', hue: 'var(--hue-indigo)' },
  { type: 'passport', icon: 'passport', hue: 'var(--hue-teal)' },
  { type: 'driver_license', icon: 'car', hue: 'var(--hue-pink)' },
  { type: 'health_insurance', icon: 'heart', hue: 'var(--hue-red)' },
  { type: 'wifi', icon: 'wifi', hue: 'var(--hue-blue)' },
  { type: 'api_credential', icon: 'code', hue: 'var(--hue-slate)' },
  { type: 'ssh_key', icon: 'terminal', hue: 'var(--hue-slate)' },
  { type: 'software_license', icon: 'badge', hue: 'var(--hue-teal)' },
];

export const SENSITIVE: ItemType[] = ['card', 'bank_account', 'national_id', 'passport', 'driver_license', 'health_insurance'];

export function kind(type: string): KindMeta {
  return KINDS.find((k) => k.type === type) ?? KINDS[0];
}

export const SITE_KINDS: ItemType[] = ['login', 'api_credential', 'software_license'];

export function siteHost(site: string): string {
  return site
    .replace(/^[a-z][a-z0-9+.-]*:\/\//i, '')
    .replace(/^www\./, '')
    .split(/[/?#]/)[0];
}
