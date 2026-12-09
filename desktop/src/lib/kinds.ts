import type { ItemType } from './types';

export interface KindMeta {
  type: ItemType;
  icon: string;
}

export const KINDS: KindMeta[] = [
  { type: 'login', icon: 'key' },
  { type: 'card', icon: 'card' },
  { type: 'identity', icon: 'user' },
  { type: 'note', icon: 'note' },
  { type: 'bank_account', icon: 'bank' },
  { type: 'national_id', icon: 'idcard' },
  { type: 'passport', icon: 'passport' },
  { type: 'driver_license', icon: 'car' },
  { type: 'health_insurance', icon: 'heart' },
  { type: 'wifi', icon: 'wifi' },
  { type: 'api_credential', icon: 'code' },
  { type: 'ssh_key', icon: 'terminal' },
  { type: 'software_license', icon: 'badge' },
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
