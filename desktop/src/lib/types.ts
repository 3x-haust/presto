export type Access = 'always' | 'unlocked' | 'never';

export type ItemType =
  | 'login'
  | 'card'
  | 'identity'
  | 'note'
  | 'bank_account'
  | 'national_id'
  | 'passport'
  | 'driver_license'
  | 'health_insurance'
  | 'wifi'
  | 'api_credential'
  | 'ssh_key'
  | 'software_license';

export interface Status {
  exists: boolean;
  locked: boolean;
  locksAt: number | null;
  vaultId: string | null;
  items: number | null;
  secretKeyOnDevice: boolean;
  autoLockMinutes: number;
  device: string;
  vaultPath: string;
  sync: string | null;
  lastSync: SyncResult | null;
  biometric: { available: boolean; enabled: boolean; offered: boolean; verifyDays: number; due: boolean };
  agentDefault: Access;
  alwaysWhileLocked: boolean;
  ui?: { sidebarHidden: boolean; sidebarWidth: number };
  testStore?: boolean;
  platform?: string;
  canPair?: boolean;
  peers?: Peer[];
}

export interface Peer {
  device: string;
  name: string;
  addrs: string[];
  serves: boolean;
  lastSync: number | null;
}

export interface PairOffer {
  code: string;
  expires: number;
  address: string;
  svg?: string;
}

export interface SyncResult {
  at: number;
  ok: boolean;
  error?: string;
  devices?: number;
  added?: number;
  updated?: number;
  deleted?: number;
  unreadable?: string[];
}

export interface Overview {
  id: string;
  type: ItemType;
  title: string;
  subtitle: string;
  sites: string[];
  favorite: boolean;
  folder: string | null;
  tags: string[];
  totp: boolean;
  access: Access;
  accessSet: boolean;
  passkeys: number;
  hasPassword: boolean;
  createdAt: number;
  updatedAt: number;
  trashedAt?: number | null;
}

export interface FieldView {
  label: string;
  secret: boolean;
  empty: boolean;
  value?: string;
  strength?: number | null;
}

export interface PasskeyView {
  credentialId: string;
  rpId: string;
  userName: string;
  displayName: string;
  createdAt: number;
}

export interface Detail extends Omit<Overview, 'passkeys'> {
  fields: FieldView[];
  notes: string;
  history: { until: number }[];
  passkeys: PasskeyView[];
  passwordLabel: string | null;
  usernameLabel: string | null;
}

export interface DraftField {
  label: string;
  value: string;
  secret: boolean;
}

export interface Draft {
  type: ItemType;
  title: string;
  sites: string[];
  fields: DraftField[];
  totp: string | null;
  notes: string;
  favorite: boolean;
  tags: string[];
  folder: string | null;
  access: Access | null;
}

export interface ActivityEntry {
  at: number;
  item: string;
  title: string;
  action: string;
  by: string;
  why?: string;
}

export type Problem = 'weak' | 'reused' | 'old' | 'duplicate' | 'expiring' | 'expired' | 'no-site' | 'breached';

export interface Finding {
  problem: Problem;
  detail: string;
  items: { id: string; title: string; type: ItemType; subtitle?: string }[];
}

export interface GenOptions {
  mode: 'password' | 'passphrase';
  length: number;
  upper: boolean;
  lower: boolean;
  digits: boolean;
  symbols: boolean;
  minDigits: number;
  minSymbols: number;
  avoidLookAlikes: boolean;
  words: number;
  separator: string;
  capitalize: boolean;
  number: boolean;
}

export interface Fail {
  code: string;
  message: string;
}

export interface SettingAsk {
  prompt: number;
  timeout: number;
  agent: string;
  what: string;
}

export interface AgentAsk {
  prompt: number;
  timeout: number;
  agent: string;
  title: string;
  item: string;
  why?: string | null;
}

export interface SaveAsk {
  prompt: number;
  timeout: number;
  url: string;
  title: string;
  username: string;
  update: boolean;
}

export interface PasskeyAsk {
  prompt: number;
  timeout: number;
  create: boolean;
  rpId: string;
  userName: string;
  title: string;
}

export type Prompt =
  | ({ kind: 'agent-ask' } & AgentAsk)
  | ({ kind: 'setting-ask' } & SettingAsk)
  | ({ kind: 'save-ask' } & SaveAsk)
  | ({ kind: 'passkey-ask' } & PasskeyAsk);
