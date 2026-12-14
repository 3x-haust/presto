import type { Access, ActivityEntry, Draft, Finding, ItemType, Status, Peer } from './types';

type Field = { label: string; value: string; secret: boolean };
type MockItem = {
  id: string;
  trashedAt?: number | null;
  type: ItemType;
  title: string;
  sites: string[];
  fields: Field[];
  totp: string | null;
  notes: string;
  favorite: boolean;
  tags: string[];
  folder: string | null;
  access: Access | null;
  history: { value: string; until: number }[];
  passkeys: { credentialId: string; rpId: string; userName: string; displayName: string; createdAt: number }[];
  createdAt: number;
  updatedAt: number;
};

const params = new URLSearchParams(location.search);
const DAY = 86_400_000;
const now = Date.now();
const SENSITIVE = ['card', 'bank_account', 'national_id', 'passport', 'driver_license', 'health_insurance'];
const SECRET_WORDS = ['password', 'passphrase', 'secret', 'pin', 'cvc', 'cvv', 'card number', 'account number', 'resident registration number', 'passport number', 'license number', 'license key', 'private key', 'member number', 'token'];
const START: Record<string, string[]> = {
  login: ['username', 'password'],
  card: ['name on card', 'card number', 'expiry', 'cvc'],
  identity: ['name', 'birth date', 'email', 'phone', 'address'],
  note: [],
  bank_account: ['bank', 'account holder', 'account number'],
  national_id: ['name', 'resident registration number', 'issued on'],
  passport: ['name', 'passport number', 'nationality', 'birth date', 'issued on', 'expiry'],
  driver_license: ['name', 'license number', 'class', 'expiry'],
  health_insurance: ['name', 'member number', 'insurer'],
  wifi: ['network name', 'password', 'security'],
  api_credential: ['key id', 'secret', 'host'],
  ssh_key: ['private key', 'public key', 'passphrase'],
  software_license: ['licensed to', 'license key', 'version'],
};
const isSecret = (label: string) => SECRET_WORDS.some((w) => label.toLowerCase().includes(w));
const ko = (navigator.language || '').startsWith('ko') || params.get('lang') === 'ko';

function f(label: string, value: string): Field {
  return { label, value, secret: isSecret(label) };
}

let seq = 1;
function mk(p: Partial<MockItem> & { type: ItemType; title: string }, ageDays = 30): MockItem {
  return {
    id: `item${seq++}`,
    sites: [],
    fields: [],
    totp: null,
    notes: '',
    favorite: false,
    tags: [],
    folder: null,
    access: null,
    history: [],
    passkeys: [],
    createdAt: now - ageDays * DAY,
    updatedAt: now - Math.min(ageDays, 3) * DAY,
    ...p,
  };
}

function sample(): MockItem[] {
  return [
    mk({ type: 'login', title: 'GitHub', sites: ['https://github.com'], fields: [f('username', 'mina.park'), f('password', 'r7#Vq-Lp2!xZt9wK@m4E')], totp: 'JBSWY3DPEHPK3PXP', favorite: true, tags: ['work'], folder: 'Work', history: [{ value: 'old-github-pass', until: now - 40 * DAY }], passkeys: [{ credentialId: 'c1', rpId: 'github.com', userName: 'mina.park', displayName: 'Mina Park', createdAt: now - 12 * DAY }], notes: ko ? '회사 조직 계정은 SSO로 들어가요.' : 'Org account uses SSO.' }, 200),
    mk({ type: 'login', title: 'Google', sites: ['https://accounts.google.com'], fields: [f('username', 'mina.park@gmail.com'), f('password', 'sunny2019')], favorite: true }, 500),
    mk({ type: 'login', title: 'Figma', sites: ['https://figma.com'], fields: [f('username', 'mina@studio.kr'), f('password', 'sunny2019')], tags: ['work', 'design'], folder: 'Work' }, 90),
    mk({ type: 'login', title: 'Notion', sites: ['https://notion.so'], fields: [f('username', 'mina@studio.kr'), f('password', 'Pq9$wL3m-Zr8!vN2kT6x')], tags: ['work'], folder: 'Work' }, 20),
    mk({ type: 'login', title: ko ? '네이버' : 'Naver', sites: ['https://nid.naver.com'], fields: [f('username', 'minapark'), f('password', 'hX4!rT9@pL2#wQ7$zK1m')] }, 60),
    mk({ type: 'login', title: 'Netflix', sites: ['https://netflix.com'], fields: [f('username', 'mina.park@gmail.com'), f('password', 'netflix1')], tags: ['home'], folder: 'Home' }, 420),
    mk({ type: 'login', title: 'Old forum', fields: [f('username', 'mina_p'), f('password', 'Zx8#mK2$pQ9!rT4vL7wN')] }, 900),
    mk({ type: 'card', title: ko ? '생활비 카드' : 'Everyday Visa', fields: [f('name on card', 'MINA PARK'), f('card number', '4111 1111 1111 4242'), f('expiry', '2027-03'), f('cvc', '123')], folder: 'Home' }, 100),
    mk({ type: 'bank_account', title: ko ? '월급 통장' : 'Salary account', fields: [f('bank', ko ? '한빛은행' : 'Harbor Bank'), f('account holder', ko ? '박미나' : 'Mina Park'), f('account number', '110-234-567890')] }, 300),
    mk({ type: 'passport', title: ko ? '여권' : 'Passport', fields: [f('name', 'PARK MINA'), f('passport number', 'M12345678'), f('nationality', ko ? '대한민국' : 'Republic of Korea'), f('birth date', '1994-05-02'), f('issued on', '2017-02-01'), f('expiry', new Date(now + 40 * DAY).toISOString().slice(0, 10))] }, 700),
    mk({ type: 'identity', title: ko ? '박미나' : 'Mina Park', fields: [f('name', ko ? '박미나' : 'Mina Park'), f('birth date', '1994-05-02'), f('email', 'mina.park@gmail.com'), f('phone', '010-1234-5678'), f('address', ko ? '서울 마포구 월드컵로 1' : '1 Market St, San Francisco')] }, 300),
    mk({ type: 'wifi', title: ko ? '집 와이파이' : 'Home Wi-Fi', fields: [f('network name', 'mina-home-5G'), f('password', 'blue-otter-42-lantern'), f('security', 'WPA3')], folder: 'Home', tags: ['home'] }, 150),
    mk({ type: 'api_credential', title: 'OpenWeather API', sites: ['https://openweathermap.org'], fields: [f('key id', 'ow-prod'), f('secret', 'b1946ac92492d2347c6235b4d2611184'), f('host', 'api.openweathermap.org')], tags: ['dev'], access: 'always' }, 40),
    mk({ type: 'ssh_key', title: ko ? '배포용 SSH 키' : 'Deploy key', fields: [f('private key', '-----BEGIN OPENSSH PRIVATE KEY-----\nb3BlbnNzaC1rZXktdjEAAAAA\n-----END OPENSSH PRIVATE KEY-----'), f('public key', 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIF mina@mac'), f('passphrase', '')], tags: ['dev'] }, 80),
    mk({ type: 'note', title: ko ? '현관 비밀번호' : 'Door codes', notes: ko ? '현관: 1234*\n택배함: 0802' : 'Front door: 1234*\nParcel box: 0802', favorite: true }, 10),
    mk({ type: 'software_license', title: 'Sketch', sites: ['https://sketch.com'], fields: [f('licensed to', 'Mina Park'), f('license key', 'SK3-1234-ABCD-5678'), f('version', '101')] }, 250),
    mk({ type: 'driver_license', title: ko ? '운전면허증' : 'Driver’s license', fields: [f('name', ko ? '박미나' : 'Mina Park'), f('license number', '11-12-345678-90'), f('class', ko ? '2종 보통' : 'Class C'), f('expiry', '2031-12-31')] }, 365),
  ];
}

const state = {
  sidebarHidden: false as boolean,
  sidebarWidth: 232,
  exists: params.get('state') !== 'setup',
  locked: ['locked', 'setup'].includes(params.get('state') ?? ''),
  bio: params.get('bio') !== '0',
  bioEnabled: params.get('bio') === 'on',
  bioOffered: params.get('bio') === 'on',
  autoLock: 10080,
  verifyDays: 30,
  sync: params.get('sync') === 'on' ? '/Users/mina/Library/Mobile Documents/com~apple~CloudDocs/Presto' : null as string | null,
  lastSync: null as any,
  agentDefault: 'unlocked' as Access,
  always: false,
  items: params.get('state') === 'empty' ? [] : sample(),
  activity: [] as ActivityEntry[],
  pendingWords: [] as string[],
  peers: (params.get('peers') === 'on'
    ? params.get('platform') === 'ios' || params.get('platform') === 'android'
      ? [{ device: 'mac1', name: 'Mina’s MacBook', addrs: ['192.168.0.12'], serves: true, lastSync: now - 3 * 60_000 }]
      : [{ device: 'ph1', name: 'iPhone', addrs: [], serves: false, lastSync: now - 3 * 60_000 }]
    : []) as Peer[],
  joining: '' as string,
};

if (state.sync) state.lastSync = { at: now - 4 * 60_000, ok: true, devices: 2, added: 0, updated: 1, deleted: 0, unreadable: [] };

const WORDS = 'orbit velvet candle harvest pilot amber lunar meadow tiger echo violin garden'.split(' ');

state.activity = [
  { at: now - 5 * 60_000, item: 'item1', title: 'GitHub', action: 'fill', by: 'Claude Code', why: ko ? '배포 상태 확인' : 'check the deploy status' },
  { at: now - 40 * 60_000, item: 'item1', title: 'GitHub', action: 'copy', by: 'you' },
  { at: now - 3 * 3_600_000, item: 'item4', title: 'Notion', action: 'fill', by: 'you' },
  { at: now - 26 * 3_600_000, item: 'item13', title: 'OpenWeather API', action: 'run', by: 'Codex', why: ko ? '날씨 위젯 테스트' : 'test the weather widget' },
  { at: now - 30 * 3_600_000, item: 'item2', title: 'Google', action: 'reveal', by: 'you' },
  { at: now - 3 * DAY, item: '-', title: ko ? '크롬에서 12개' : '12 items from Chrome', action: 'import', by: 'you' },
];

const listeners: Record<string, ((p: any) => void)[]> = {};
function emit(event: string, payload: any) {
  for (const cb of listeners[event] ?? []) cb(payload);
}

function fail(code: string, message = code): never {
  throw { code, message };
}

function status(): Status {
  return {
    exists: state.exists,
    locked: state.locked,
    locksAt: state.locked ? null : state.autoLock ? now + state.autoLock * 60_000 : 0,
    vaultId: state.exists ? 'q2V9xk3LtZ0aPmRw' : null,
    items: state.exists ? state.items.length : null,
    secretKeyOnDevice: true,
    autoLockMinutes: state.autoLock,
    device: 'dev-mac',
    vaultPath: '/Users/mina/Library/Application Support/Presto/vault.presto',
    sync: state.sync,
    lastSync: state.lastSync,
    biometric: { available: state.bio, enabled: state.bio && state.bioEnabled, offered: state.bioOffered, verifyDays: state.verifyDays, due: false },
    agentDefault: state.agentDefault,
    alwaysWhileLocked: state.always,
    ui: { sidebarHidden: state.sidebarHidden ?? false, sidebarWidth: state.sidebarWidth ?? 232 },
    canPair: !['ios', 'android'].includes(params.get('platform') ?? ''),
    peers: state.peers,
  };
}

function need() {
  if (!state.exists) fail('no-vault');
  if (state.locked) fail('locked', 'the vault is locked');
}

function item(id: string): MockItem {
  const i = state.items.find((x) => x.id === id);
  if (!i) fail('no-item', `no item ${id}`);
  return i;
}

function effAccess(i: MockItem): Access {
  if (i.access) return i.access;
  if (SENSITIVE.includes(i.type)) return 'never';
  return state.agentDefault;
}

function subtitle(i: MockItem): string {
  if (i.type === 'card') {
    const n = i.fields.find((x) => x.label === 'card number')?.value.replace(/\D/g, '') ?? '';
    if (n.length >= 4) return `•••• ${n.slice(-4)}`;
  }
  const u = i.fields.find((x) => ['username', 'email'].includes(x.label));
  if (u?.value) return u.value;
  return i.fields.find((x) => x.value && !x.secret)?.value.split('\n')[0] ?? '';
}

function overview(i: MockItem) {
  return {
    id: i.id,
    type: i.type,
    title: i.title,
    subtitle: subtitle(i),
    sites: i.sites,
    favorite: i.favorite,
    trashedAt: i.trashedAt ?? null,
    folder: i.folder,
    tags: i.tags,
    totp: !!i.totp,
    access: effAccess(i),
    accessSet: !!i.access,
    passkeys: i.passkeys.length,
    hasPassword: i.fields.some((x) => x.label === 'password' && x.value),
    createdAt: i.createdAt,
    updatedAt: i.updatedAt,
  };
}

function score(v: string): number {
  if (!v) return 0;
  let s = 0;
  if (v.length >= 10) s++;
  if (v.length >= 14) s++;
  if (/[A-Z]/.test(v) && /[a-z]/.test(v)) s++;
  if (/\d/.test(v) && /[^A-Za-z0-9]/.test(v)) s++;
  if (/^[a-z]+\d*$/.test(v)) s = Math.min(s, 1);
  return Math.min(s, 4);
}

function value(i: MockItem, field: string): { label: string; value: string } {
  if (field === 'notes') return { label: 'notes', value: i.notes };
  if (field === 'totp') return { label: 'one-time code', value: code() };
  if (field.startsWith('history:')) return { label: 'previous password', value: i.history[Number(field.slice(8))]?.value ?? '' };
  const want = field === 'username' ? ['username', 'email'] : [field];
  const fl = i.fields.find((x) => want.includes(x.label.toLowerCase()));
  if (!fl) fail('invalid', `no ${field}`);
  return { label: fl.label, value: fl.value };
}

function code(): string {
  const n = Math.floor(Date.now() / 30000);
  return String((n * 7919) % 1_000_000).padStart(6, '0');
}

function note(i: { id: string; title: string }, action: string, why?: string) {
  state.activity.unshift({ at: Date.now(), item: i.id, title: i.title, action, by: 'you', why });
}

function gen(o: any): string {
  if (o.mode === 'passphrase') {
    const words = ['lantern', 'otter', 'maple', 'cosmic', 'velvet', 'harbor', 'pixel', 'meadow', 'comet', 'tulip', 'ember', 'sprout'];
    const out = Array.from({ length: o.words }, (_, k) => {
      const w = words[(Date.now() / 7 + k * 5 + Math.random() * 12) % words.length | 0];
      return o.capitalize ? w[0].toUpperCase() + w.slice(1) : w;
    });
    if (o.number) out[out.length - 1] += String((Math.random() * 10) | 0);
    return out.join(o.separator);
  }
  let set = '';
  if (o.upper) set += 'ABCDEFGHJKLMNPQRSTUVWXYZ';
  if (o.lower) set += 'abcdefghijkmnopqrstuvwxyz';
  if (o.digits) set += '23456789';
  if (o.symbols) set += '!@#$%^&*()_+-=[]{}|;:,.<>?';
  if (!set) fail('invalid', 'Select at least one character type.');
  return Array.from({ length: o.length }, () => set[(Math.random() * set.length) | 0]).join('');
}

function findings(): Finding[] {
  const out: Finding[] = [];
  const info = (i: MockItem) => ({ id: i.id, title: i.title, type: i.type, subtitle: subtitle(i) });
  const byPw = new Map<string, MockItem[]>();
  for (const i of state.items) {
    const pw = i.fields.find((x) => x.label === 'password')?.value;
    if (pw) {
      if (score(pw) < 3) out.push({ problem: 'weak', detail: `strength ${score(pw)}/4`, items: [info(i)] });
      byPw.set(pw, [...(byPw.get(pw) ?? []), i]);
      if (now - i.createdAt > 365 * DAY) out.push({ problem: 'old', detail: `not changed for ${Math.floor((now - i.createdAt) / DAY)} days`, items: [info(i)] });
    }
    if (i.type === 'login' && pw && i.sites.length === 0) out.push({ problem: 'no-site', detail: 'login has no website', items: [info(i)] });
    const exp = i.fields.find((x) => x.label === 'expiry')?.value;
    if (exp && i.type === 'passport') {
      const left = Math.round((Date.parse(exp) - now) / DAY);
      if (left < 90) out.push({ problem: 'expiring', detail: `expiry in ${left} days`, items: [info(i)] });
    }
  }
  for (const list of byPw.values()) if (list.length > 1) out.push({ problem: 'reused', detail: `same password on ${list.length} items`, items: list.map(info) });
  return out;
}

const handlers: Record<string, (a: any) => any> = {
  hello: () => status(),
  status: () => status(),
  setup_create: ({ password, confirm }) => {
    if (password.length < 8) fail('short');
    if (password !== confirm) fail('mismatch');
    state.exists = true;
    state.locked = false;
    state.items = [];
    return { words: WORDS, secretKey: 'P1-7KQ4M-2XW9T-HB3RZ-VN6JD-C8PFL-Q5YSA', kitPath: '/Users/mina/Downloads/presto-recovery-kit-q2V9xk.txt', offerBiometric: state.bio };
  },
  setup_save_kit: ({ path }) => ({ saved: path }),
  setup_finish: () => status(),
  unlock: ({ password }) => {
    if (password !== 'password1' && password.length < 8) fail('wrong-password', 'wrong password or secret key');
    if (password === 'wrongpass') fail('wrong-password', 'wrong password or secret key');
    state.locked = false;
    emit('unlocked', {});
    return { offerBiometric: state.bio && !state.bioEnabled && !state.bioOffered };
  },
  unlock_biometric: () => {
    if (params.get('touch') === 'wait') fail('biometric-cancelled');
    state.locked = false;
    return {};
  },
  enable_biometric: () => {
    state.bioEnabled = true;
    state.bioOffered = true;
    return status();
  },
  decline_biometric: () => {
    state.bioOffered = true;
    return status();
  },
  disable_biometric: () => {
    state.bioEnabled = false;
    return status();
  },
  open_autofill_settings: () => ({}),
  pair_offer: () => {
    need();
    const cells: string[] = [];
    for (let y = 0; y < 29; y++)
      for (let x = 0; x < 29; x++) {
        const finder = (a: number, b: number) => a < 7 && b < 7 && (a === 0 || a === 6 || b === 0 || b === 6 || (a > 1 && a < 5 && b > 1 && b < 5));
        const on = finder(x, y) || finder(28 - x, y) || finder(x, 28 - y) || (!(x < 8 && y < 8) && !(x > 20 && y < 8) && !(x < 8 && y > 20) && ((x * 7 + y * 13 + x * y) % 5 < 2));
        if (on) cells.push(`<rect x="${x + 2}" y="${y + 2}" width="1" height="1"/>`);
      }
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 33 33" shape-rendering="crispEdges"><rect width="33" height="33" fill="#fff"/><g fill="#111">${cells.join('')}</g></svg>`;
    return { code: 'presto-pair:mock', expires: Date.now() + 10 * 60_000, address: '192.168.0.12', svg };
  },
  pair_cancel: () => ({}),
  pair_join: ({ code }) => {
    if (!String(code).startsWith('presto-pair:')) fail('pair-code');
    state.joining = 'Mina’s MacBook';
    return { name: state.joining };
  },
  pair_finish: ({ password }) => {
    if (String(password).length < 8) fail('wrong-password', 'Incorrect password');
    state.exists = true;
    state.locked = false;
    state.peers = [{ device: 'mac1', name: state.joining, addrs: ['192.168.0.12'], serves: true, lastSync: Date.now() }];
    return { ...status(), offerBiometric: false };
  },
  peer_forget: ({ device }) => {
    state.peers = state.peers.filter((p) => p.device !== device);
    return status();
  },
  peers_sync: () => ({ reached: state.peers.filter((p) => p.serves).map((p) => p.name), missed: [] }),
  set_verify_days: ({ days }) => {
    state.verifyDays = days;
    return status();
  },
  lock: () => {
    state.locked = true;
    return {};
  },
  set_auto_lock: ({ minutes }) => {
    state.autoLock = minutes;
    return status();
  },
  recovery_check: ({ words }) => {
    const n = words.trim().split(/\s+/).length;
    if (words.includes('PS-')) return { ok: true, secretKeyOnDevice: true };
    if (n !== 12) fail('invalid-recovery');
    return { ok: true, secretKeyOnDevice: true };
  },
  recovery_from_file: () => ({ words: WORDS.join(' ') }),
  recover_finish: ({ password, confirm }) => {
    if (password.length < 8) fail('short');
    if (password !== confirm) fail('mismatch');
    state.locked = false;
    return { newSecretKey: null };
  },
  change_password: ({ current, password, confirm }) => {
    if (current.length < 8) fail('wrong-password');
    if (password.length < 8) fail('short');
    if (password !== confirm) fail('mismatch');
    return {};
  },
  secret_key_show: () => ({ secretKey: 'P1-7KQ4M-2XW9T-HB3RZ-VN6JD-C8PFL-Q5YSA' }),
  recovery_new_start: () => ({ words: [...WORDS].reverse(), picks: [1, 6, 10], kitPath: '/Users/mina/Downloads/presto-recovery-kit-q2V9xk.txt' }),
  recovery_new_save_kit: ({ path }) => ({ saved: path }),
  recovery_new_confirm: ({ answers }) => {
    const w = [...WORDS].reverse();
    if (answers[0] !== w[1] || answers[1] !== w[6] || answers[2] !== w[10]) fail('words');
    return {};
  },
  recovery_new_cancel: () => ({}),
  emergency_kit: ({ people, folder }) => ({ paths: Array.from({ length: people }, (_, k) => `${folder}/presto-emergency-piece-${k + 1}-of-${people}.txt`), folder }),
  default_folder: () => ({ folder: '/Users/mina/Downloads' }),
  reset: ({ confirm }) => {
    if (!['reset', '초기화'].includes(confirm.trim().toLowerCase())) fail('confirm');
    state.exists = false;
    state.locked = true;
    state.items = [];
    return status();
  },
  items_list: () => {
    need();
    return { items: state.items.filter((i) => !i.trashedAt).map(overview), unreadable: 0, trash: state.items.filter((i) => i.trashedAt).map(overview) };
  },
  item_open: ({ id }) => {
    need();
    const i = item(id);
    return {
      ...overview(i),
      fields: i.fields.map((x) => (x.secret ? { label: x.label, secret: true, empty: !x.value, strength: x.label === 'password' ? score(x.value) : null } : { label: x.label, secret: false, empty: !x.value, value: x.value })),
      notes: i.notes,
      history: i.history.map((h) => ({ until: h.until })),
      passkeys: i.passkeys,
      passwordLabel: i.fields.find((x) => x.label === 'password')?.label ?? null,
      usernameLabel: i.fields.find((x) => ['username', 'email'].includes(x.label))?.label ?? null,
    };
  },
  item_reveal: ({ id, field }) => {
    const i = item(id);
    note(i, 'reveal');
    return value(i, field);
  },
  item_copy: ({ id, field }) => {
    const i = item(id);
    const v = value(i, field);
    note(i, field === 'totp' ? 'totp' : 'copy');
    return { label: v.label, clearsIn: field === 'totp' || isSecret(v.label) || field.startsWith('history') ? 30 : null };
  },
  copy_text: ({ secret }) => ({ clearsIn: secret ? 30 : null }),
  item_totp: () => {
    const s = Math.floor(Date.now() / 1000);
    return { code: code(), left: 30 - (s % 30), period: 30 };
  },
  item_draft: ({ id }) => {
    const i = item(id);
    return { type: i.type, title: i.title, sites: [...i.sites], fields: i.fields.map((x) => ({ ...x })), totp: i.totp, notes: i.notes, favorite: i.favorite, tags: [...i.tags], folder: i.folder, access: i.access } as Draft;
  },
  item_new_draft: ({ kind }) => ({ type: kind, title: '', sites: [], fields: (START[kind] ?? []).map((l) => ({ label: l, value: '', secret: isSecret(l) })), totp: null, notes: '', favorite: false, tags: [], folder: null, access: null }),
  item_save: ({ id, draft }: { id: string | null; draft: Draft }) => {
    need();
    if (!draft.title.trim()) fail('title', 'item name is required');
    const base = id ? item(id) : mk({ type: draft.type, title: draft.title }, 0);
    const oldPw = base.fields.find((x) => x.label === 'password')?.value;
    Object.assign(base, {
      title: draft.title.trim(),
      sites: draft.sites.filter((s) => s.trim()),
      fields: draft.fields.filter((x) => x.label.trim()),
      totp: draft.totp?.trim() || null,
      notes: draft.notes,
      favorite: draft.favorite,
      tags: draft.tags,
      folder: draft.folder?.trim() || null,
      access: draft.access,
      updatedAt: Date.now(),
    });
    const newPw = base.fields.find((x) => x.label === 'password')?.value;
    if (oldPw && newPw !== oldPw) base.history.unshift({ value: oldPw, until: Date.now() });
    if (!id) state.items.push(base);
    note(base, 'save');
    return { id: base.id };
  },
  item_delete: ({ id }) => {
    const i = item(id);
    i.trashedAt = Date.now();
    note(i, 'delete');
    return {};
  },
  item_passkey_delete: ({ id, credentialId }) => {
    const i = item(id);
    i.passkeys = i.passkeys.filter((p) => p.credentialId !== credentialId);
    return {};
  },
  item_favorite: ({ id, on }) => {
    item(id).favorite = on;
    return {};
  },
  items_delete: ({ ids }) => {
    const gone = state.items.filter((x) => ids.includes(x.id));
    for (const i of gone) {
      i.trashedAt = Date.now();
      note(i, 'delete');
    }
    return { deleted: gone.length };
  },
  items_restore: ({ ids }) => {
    for (const i of state.items) if (ids.includes(i.id)) i.trashedAt = null;
    return {};
  },
  items_purge: ({ ids }) => {
    const n = state.items.filter((x) => ids.includes(x.id) && x.trashedAt).length;
    state.items = state.items.filter((x) => !(ids.includes(x.id) && x.trashedAt));
    return { deleted: n };
  },
  items_favorite: ({ ids, on }) => {
    for (const i of state.items) if (ids.includes(i.id)) i.favorite = on;
    return {};
  },
  item_set_access: ({ id, access }) => {
    item(id).access = access && access !== 'default' ? access : null;
    return {};
  },
  activity: ({ id }) => (id ? state.activity.filter((a) => a.item === id) : state.activity),
  generate: ({ options }) => {
    const v = gen(options);
    return { value: v, strength: options.mode === 'passphrase' ? (options.words >= 4 ? 4 : 3) : score(v) };
  },
  strength: ({ value }) => ({ strength: score(value) }),
  import_preview: () => ({
    source: '1Password',
    items: [
      { title: 'Dropbox', type: 'login', site: 'https://dropbox.com' },
      { title: 'Slack', type: 'login', site: 'https://slack.com' },
      { title: 'Linear', type: 'login', site: 'https://linear.app' },
      { title: 'Vercel', type: 'login', site: 'https://vercel.com' },
      { title: ko ? '여행용 카드' : 'Travel card', type: 'card' },
    ],
    skipped: [
      { row: 3, title: 'GitHub', reason: 'already in the vault' },
      { row: 9, title: 'Google', reason: 'already in the vault' },
    ],
  }),
  import_commit: () => {
    for (const t of ['Dropbox', 'Slack', 'Linear', 'Vercel']) state.items.push(mk({ type: 'login', title: t, sites: [`https://${t.toLowerCase()}.com`], fields: [f('username', 'mina@studio.kr'), f('password', 'Imported-Pass-123!')] }, 0));
    return { imported: 5, source: '1Password', skipped: [] };
  },
  export: ({ password, path }) => {
    if (password.length < 8) fail('wrong-password');
    return { exported: state.items.length, path };
  },
  check: () => ({ checked: state.items.length, findings: findings() }),
  check_breached: () => ({
    checked: state.items.length,
    at: Date.now(),
    findings: state.items
      .filter((i) => ['netflix1', 'sunny2019'].includes(i.fields.find((x) => x.label === 'password')?.value ?? ''))
      .map((i) => ({ problem: 'breached', detail: 'this password appeared in 2,413 known data leaks; change it', items: [{ id: i.id, title: i.title, type: i.type, subtitle: subtitle(i) }] })),
  }),
  share_key: () => ({ key: 'PP1-rK2mV9xQ0pLwT7bN4cJ8sH3fD6gA1zE5yU0iO9kM2nB7vC4xZ8lP3qW6eR1tY5uI0oA9sD2fG7hJ4kL8zX3cV6bN1mQ5wE0rT9yU4iO7pA2sD6fG1hJ5kL0zX4c', check: '04172 59310 88214 30659 12087' }),
  share_inspect: ({ key }) => {
    if (!key.trim().startsWith('PP1-')) fail('share-key');
    return { check: '61734 20918 55402 77136 09281' };
  },
  share_item: ({ path }) => ({ path, check: '61734 20918 55402 77136 09281' }),
  receive_preview: () => ({ from: ko ? '김준호' : 'Junho Kim', check: '61734 20918 55402 77136 09281', title: ko ? '사무실 와이파이' : 'Office Wi-Fi', type: 'wifi', subtitle: 'studio-guest', sites: [] }),
  receive_commit: () => {
    const i = mk({ type: 'wifi', title: ko ? '사무실 와이파이' : 'Office Wi-Fi', fields: [f('network name', 'studio-guest'), f('password', 'welcome-to-the-studio')], tags: ['shared'] }, 0);
    state.items.push(i);
    return { id: i.id };
  },
  sync_set: ({ folder }) => {
    state.sync = folder;
    state.lastSync = { at: Date.now(), ok: true, devices: 1, added: 0, updated: 0, deleted: 0, unreadable: [] };
    return state.lastSync;
  },
  sync_off: () => {
    state.sync = null;
    state.lastSync = null;
    return status();
  },
  sync_now: () => {
    state.lastSync = { at: Date.now(), ok: true, devices: 2, added: 0, updated: 0, deleted: 0, unreadable: [] };
    return state.lastSync;
  },
  set_always_while_locked: ({ on, password }) => {
    if (on && (!password || password === 'wrongpass' || String(password).length < 8)) fail('wrong-password', 'wrong password');
    state.always = !!on;
    return status();
  },
  ui_set: ({ key, value }) => {
    if (key === 'sidebarHidden') state.sidebarHidden = !!value;
    if (key === 'sidebarWidth') state.sidebarWidth = Number(value);
    return { sidebarHidden: state.sidebarHidden ?? false, sidebarWidth: state.sidebarWidth ?? 232 };
  },
  set_agent_default: ({ access }) => {
    state.agentDefault = access;
    return status();
  },
  prompt_answer: ({ prompt }) => {
    emit('prompt-closed', { prompt });
    return {};
  },
  show_main: () => ({}),
  hide_quick: () => ({}),
  buddy_show: () => ({}),
  ax_state: () => false,
  ax_guide: () => ({}),
  buddy_drag: () => ({}),
  pointer_hide: () => ({}),
  pointer_next: () => ({}),
  buddy_done: () => ({}),
  buddy_hide: () => ({}),
  browser_connected: () => params.get('ext') === 'on',
  browsers_installed: () => [
    { id: 'chrome', name: 'Google Chrome', kind: 'chromium', icon: null, running: true },
    { id: 'arc', name: 'Arc', kind: 'chromium', icon: null, running: false },
    { id: 'safari', name: 'Safari', kind: 'safari', icon: null, running: false },
    { id: 'passwords', name: ko ? '암호' : 'Passwords', kind: 'manager', icon: null, running: false },
    { id: '1password', name: '1Password', kind: 'manager', icon: null, running: false },
  ],
  import_candidates: () =>
    params.get('found') === 'none'
      ? []
      : [
          { path: '/Users/mina/Downloads/Chrome 비밀번호.csv', name: 'Chrome 비밀번호.csv', source: 'Chrome', count: 128, modified: Date.now() - 4 * 60_000 },
          { path: '/Users/mina/Downloads/1PasswordExport-2026-12-01.csv', name: '1PasswordExport-2026-12-01.csv', source: '1Password', count: 54, modified: Date.now() - 8 * 86_400_000 },
        ],
  open_export_page: () => ({}),
  open_in_browser: () => ({}),
  trash_export: () => ({}),
  take_opened_file: () => null,
};

export const backend = {
  async invoke(cmd: string, args: Record<string, unknown> = {}) {
    const h = handlers[cmd];
    if (!h) fail('other', `mock: unknown command ${cmd}`);
    await new Promise((r) => setTimeout(r, cmd === 'unlock' || cmd === 'setup_create' ? 120 : 0));
    return structuredClone(h(args));
  },
  async listen(event: string, cb: (p: any) => void) {
    (listeners[event] ??= []).push(cb);
    return () => {
      listeners[event] = (listeners[event] ?? []).filter((x) => x !== cb);
    };
  },
};

export function mockPick(kind: string, _filters: unknown, defaultPath?: string): string | null {
  if (kind === 'folder') return '/Users/mina/Library/Mobile Documents/com~apple~CloudDocs';
  if (kind === 'save') return defaultPath ?? '/Users/mina/Downloads/presto-export.csv';
  return '/Users/mina/Downloads/1password-export.csv';
}

export function mockEmit(event: string, payload: any) {
  emit(event, payload);
}
