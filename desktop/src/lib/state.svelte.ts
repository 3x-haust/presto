import { api, failOf, on } from './api';
import { errorText, fieldLabel, lang, t } from './i18n';
import type { Finding, Overview, Prompt, Status } from './types';

export type Filter =
  | { kind: 'all' }
  | { kind: 'favorites' }
  | { kind: 'folder'; name: string }
  | { kind: 'tag'; name: string };

export type Page =
  | { kind: 'items' }
  | { kind: 'watchtower' }
  | { kind: 'generator' }
  | { kind: 'activity' }
  | { kind: 'settings'; section?: string };

export type Sheet =
  | { name: 'new-item' }
  | { name: 'import'; path?: string }
  | { name: 'export' }
  | { name: 'change-password' }
  | { name: 'new-recovery' }
  | { name: 'secret-key' }
  | { name: 'emergency' }
  | { name: 'reset' }
  | { name: 'share'; id: string; title: string }
  | { name: 'receive'; path: string }
  | { name: 'biometric-offer' };

export const app = $state({
  status: null as Status | null,
  booting: true,
  items: [] as Overview[],
  unreadable: 0,
  filter: { kind: 'all' } as Filter,
  category: null as string | null,
  page: { kind: 'items' } as Page,
  query: '',
  sort: 'name' as 'name' | 'recent',
  selected: null as string | null,
  editing: null as { id: string | null; type: string } | null,
  sheet: null as Sheet | null,
  prompts: [] as Prompt[],
  toast: null as Toast | null,
  showUnlockPulse: 0,
  compactPane: 'list' as 'nav' | 'list' | 'detail',
  revision: 0,
  clip: null as { until: number; seconds: number } | null,
  findings: [] as Finding[],
  browser: null as boolean | null,
  sidebarHidden: remembered('sidebarHidden', false),
  folded: remembered('folded', [] as string[]),
  startHidden: remembered('startHidden', false),
});

export type Toast = { text: string; sub?: string; tone: 'ok' | 'error' | 'info'; id: number; seconds?: number };

function remembered<T>(key: string, fallback: T): T {
  try {
    const v = localStorage.getItem(`presto.${key}`);
    return v === null ? fallback : (JSON.parse(v) as T);
  } catch {
    return fallback;
  }
}

export function remember(key: 'sidebarHidden' | 'folded' | 'startHidden', value: unknown) {
  (app as Record<string, unknown>)[key] = value;
  try {
    localStorage.setItem(`presto.${key}`, JSON.stringify(value));
  } catch {}
}

let toastTimer: ReturnType<typeof setTimeout> | undefined;

export function toast(text: string, tone: 'ok' | 'error' | 'info' = 'ok', extra: { sub?: string; seconds?: number } = {}) {
  clearTimeout(toastTimer);
  app.toast = { text, tone, id: Date.now(), ...extra };
  toastTimer = setTimeout(() => (app.toast = null), extra.seconds ? 3600 : 2600);
}

function copied(label: string | null, clearsIn: number | null) {
  const text = label ? t('copy.done', { label }) : t('common.copied');
  if (clearsIn) {
    app.clip = { until: Date.now() + clearsIn * 1000, seconds: clearsIn };
    toast(text, 'ok', { sub: t('copy.clears', { n: clearsIn }), seconds: clearsIn });
  } else toast(text);
}

const recent = new Map<string, number>();

export function once(key: string, fn: () => void, ms = 300) {
  const now = Date.now();
  if (now - (recent.get(key) ?? 0) < ms) return;
  recent.set(key, now);
  fn();
}

export function toastError(e: unknown) {
  toast(errorText(failOf(e)), 'error');
}

export async function refreshStatus() {
  try {
    app.status = await api.status();
  } catch (e) {
    toastError(e);
  }
  return app.status;
}

export async function refreshItems() {
  if (!app.status || app.status.locked || !app.status.exists) {
    app.items = [];
    return;
  }
  try {
    const r = await api.itemsList();
    app.items = r.items;
    app.unreadable = r.unreadable;
    app.revision++;
    refreshFindings();
    if (app.selected && !r.items.some((i) => i.id === app.selected)) app.selected = null;
  } catch (e) {
    const f = failOf(e);
    if (f.code === 'locked') {
      await refreshStatus();
    } else toastError(e);
  }
}

export async function refreshAll() {
  await refreshStatus();
  await refreshItems();
}

let findingsTimer: ReturnType<typeof setTimeout> | undefined;

export function refreshFindings() {
  clearTimeout(findingsTimer);
  findingsTimer = setTimeout(async () => {
    if (!app.status || app.status.locked || !app.items.length) {
      app.findings = [];
      return;
    }
    try {
      app.findings = (await api.check()).findings;
    } catch {
      app.findings = [];
    }
  }, 200);
}

export async function refreshBrowser() {
  try {
    app.browser = await api.browserConnected();
  } catch {
    app.browser = false;
  }
}

export function issuesOf(id: string): Finding[] {
  return app.findings.filter((f) => f.items.some((i) => i.id === id));
}

export function issueCount(): number {
  return app.findings.length;
}

export async function copyField(id: string, field: string) {
  try {
    const r = await api.itemCopy(id, field);
    copied(field === 'totp' ? t('detail.oneTime') : field.startsWith('history:') ? t('detail.oldPassword') : fieldLabel(r.label), r.clearsIn);
    return true;
  } catch (e) {
    toastError(e);
    return false;
  }
}

export async function copyValue(value: string, secret: boolean) {
  try {
    const r = await api.copyText(value, secret);
    copied(null, r.clearsIn);
  } catch (e) {
    toastError(e);
  }
}

export function lockedUI() {
  app.items = [];
  app.selected = null;
  app.editing = null;
  app.query = '';
  app.sheet = null;
  app.page = { kind: 'items' };
  app.findings = [];
}

export async function lockNow() {
  try {
    await api.lock();
  } catch (e) {
    toastError(e);
  }
  lockedUI();
  await refreshStatus();
}

let refreshTimer: ReturnType<typeof setTimeout> | undefined;
function soon(fn: () => void) {
  clearTimeout(refreshTimer);
  refreshTimer = setTimeout(fn, 120);
}

export async function wireEvents() {
  await on('changed', () => soon(refreshAll));
  await on('unlocked', () => soon(refreshAll));
  await on('locked', async () => {
    lockedUI();
    await refreshStatus();
  });
  await on('show-unlock', () => {
    app.showUnlockPulse++;
  });
  for (const kind of ['agent-ask', 'save-ask', 'passkey-ask'] as const) {
    await on(kind, (p) => {
      app.prompts = [...app.prompts, { kind, ...p }];
    });
  }
  await on('prompt-closed', (p) => {
    app.prompts = app.prompts.filter((x) => x.prompt !== p.prompt);
  });
}

export type Group = { key: string; title: string; items: Overview[] };

function filtered(): Overview[] {
  const q = app.query.trim().toLowerCase();
  const f = app.filter;
  const list = app.items.filter((i) => {
    if (f.kind === 'favorites' && !i.favorite) return false;
    if (f.kind === 'folder' && i.folder !== f.name) return false;
    if (f.kind === 'tag' && !i.tags.includes(f.name)) return false;
    if (app.category && i.type !== app.category) return false;
    if (!q) return true;
    return (
      i.title.toLowerCase().includes(q) ||
      i.subtitle.toLowerCase().includes(q) ||
      i.sites.some((s) => s.toLowerCase().includes(q)) ||
      i.tags.some((s) => s.toLowerCase().includes(q)) ||
      (i.folder ?? '').toLowerCase().includes(q)
    );
  });
  return list.sort((a, b) =>
    app.sort === 'recent' ? b.updatedAt - a.updatedAt : a.title.localeCompare(b.title, undefined, { sensitivity: 'base' }),
  );
}

export function groupedItems(): Group[] {
  const list = filtered();
  if (!list.length) return [];
  if (app.sort === 'recent') {
    const fmt = new Intl.DateTimeFormat(lang === 'ko' ? 'ko-KR' : 'en-US', { year: 'numeric', month: 'long' });
    const groups: Group[] = [];
    for (const i of list) {
      const d = new Date(i.updatedAt);
      const key = `${d.getFullYear()}-${d.getMonth()}`;
      const last = groups[groups.length - 1];
      if (last?.key === key) last.items.push(i);
      else groups.push({ key, title: fmt.format(d), items: [i] });
    }
    return groups;
  }
  const f = app.filter;
  const whole =
    app.query.trim() ? t('list.results') : f.kind === 'favorites' ? t('nav.favorites') : f.kind === 'folder' || f.kind === 'tag' ? f.name : t('nav.all');
  if (app.query.trim() || f.kind === 'favorites') return [{ key: 'all', title: whole, items: list }];
  const fav = list.filter((i) => i.favorite);
  const rest = list.filter((i) => !i.favorite);
  if (!fav.length || !rest.length) return [{ key: 'all', title: whole, items: list }];
  return [
    { key: 'fav', title: t('nav.favorites'), items: fav },
    { key: 'all', title: whole, items: rest },
  ];
}

export function visibleItems(): Overview[] {
  return groupedItems().flatMap((g) => g.items);
}

export type StartStep = { key: 'import' | 'ext' | 'touch'; done: boolean };

export function startSteps(): StartStep[] {
  const bio = app.status?.biometric;
  const steps: StartStep[] = [
    { key: 'import', done: app.items.length > 0 },
    { key: 'ext', done: app.browser === true },
  ];
  if (bio?.available) steps.push({ key: 'touch', done: !!bio.enabled });
  return steps;
}

export function startOpen(): boolean {
  return !app.startHidden && startSteps().some((s) => !s.done);
}
