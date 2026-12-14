import { api, failOf, on } from './api';
import { errorText, fieldLabel, lang, t } from './i18n';
import type { Finding, Overview, Prompt, Status } from './types';

export type Filter =
  | { kind: 'all' }
  | { kind: 'favorites' }
  | { kind: 'deleted' }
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
  | { name: 'biometric-offer' }
  | { name: 'add-device' };

export const app = $state({
  status: null as Status | null,
  booting: true,
  items: [] as Overview[],
  trash: [] as Overview[],
  unreadable: 0,
  filter: { kind: 'all' } as Filter,
  category: null as string | null,
  page: { kind: 'items' } as Page,
  query: '',
  sort: 'name' as 'name' | 'recent',
  selected: null as string | null,
  picked: [] as string[],
  askDelete: null as string[] | null,
  editing: null as { id: string | null; type: string } | null,
  sheet: null as Sheet | null,
  prompts: [] as Prompt[],
  toast: null as Toast | null,
  showUnlockPulse: 0,
  compactPane: 'list' as 'nav' | 'list' | 'detail',
  revision: 0,
  clip: null as { until: number; seconds: number } | null,
  copied: null as string | null,
  findings: [] as Finding[],
  browser: null as boolean | null,
  sidebarHidden: remembered('sidebarHidden', false),
  sideWidth: remembered('sideWidth', 232),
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

const OWNED = { sidebarHidden: 'sidebarHidden', sideWidth: 'sidebarWidth' } as const;

function keep(key: string, value: unknown) {
  (app as Record<string, unknown>)[key] = value;
  try {
    localStorage.setItem(`presto.${key}`, JSON.stringify(value));
  } catch {}
}

export function remember(key: 'sidebarHidden' | 'sideWidth' | 'folded' | 'startHidden', value: unknown) {
  keep(key, value);
  if (key in OWNED) api.uiSet(OWNED[key as keyof typeof OWNED], value).catch(() => {});
}

export function applyUi(ui: { sidebarHidden: boolean; sidebarWidth: number } | undefined) {
  if (!ui) return;
  if (ui.sidebarHidden !== app.sidebarHidden) keep('sidebarHidden', ui.sidebarHidden);
  if (ui.sidebarWidth !== app.sideWidth) keep('sideWidth', ui.sidebarWidth);
}

let beforeSettings: Page = { kind: 'items' };

export function openSettings(section?: string) {
  if (app.page.kind !== 'settings') beforeSettings = app.page;
  app.page = { kind: 'settings', section };
  app.editing = null;
}

export function closeSettings() {
  app.page = beforeSettings.kind === 'settings' ? { kind: 'items' } : beforeSettings;
}

let toastTimer: ReturnType<typeof setTimeout> | undefined;

export function toast(text: string, tone: 'ok' | 'error' | 'info' = 'ok', extra: { sub?: string; seconds?: number } = {}) {
  clearTimeout(toastTimer);
  app.toast = { text, tone, id: Date.now(), ...extra };
  toastTimer = setTimeout(() => (app.toast = null), 2600);
}

function copied(_label: string | null, clearsIn: number | null) {
  if (clearsIn) app.clip = { until: Date.now() + clearsIn * 1000, seconds: clearsIn };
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

let uiLoaded = false;

export async function refreshStatus() {
  try {
    app.status = await api.status();
    if (!uiLoaded && app.status) {
      uiLoaded = true;
      applyUi(app.status.ui);
    }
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
    app.trash = r.trash ?? [];
    app.unreadable = r.unreadable;
    app.revision++;
    refreshFindings();
    if (app.selected && !r.items.some((i) => i.id === app.selected) && !app.trash.some((i) => i.id === app.selected)) app.selected = null;
    app.picked = app.picked.filter((id) => r.items.some((i) => i.id === id) || app.trash.some((i) => i.id === id));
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

let copiedTimer: ReturnType<typeof setTimeout> | undefined;

export async function copyValue(value: string, secret: boolean, key = 'value') {
  try {
    const r = await api.copyText(value, secret);
    copied(null, r.clearsIn);
    clearTimeout(copiedTimer);
    app.copied = key;
    copiedTimer = setTimeout(() => (app.copied = null), 1500);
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
  await on('unlocked', () =>
    soon(async () => {
      await refreshAll();
      syncPeersQuietly();
    }),
  );
  await on('peers', () => soon(refreshStatus));
  await on('locked', async () => {
    lockedUI();
    await refreshStatus();
  });
  await on('show-unlock', () => {
    app.showUnlockPulse++;
  });
  await on('ui', (ui) => applyUi(ui));
  for (const kind of ['agent-ask', 'setting-ask', 'save-ask', 'passkey-ask'] as const) {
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
  const list = (f.kind === 'deleted' ? app.trash : app.items).filter((i) => {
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
  if (f.kind === 'deleted') return list.sort((a, b) => (b.trashedAt ?? 0) - (a.trashedAt ?? 0));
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
  return [{ key: 'all', title: '', items: list }];
}

export async function trashItems(ids: string[]) {
  if (!ids.length) return;
  try {
    await api.itemsDelete(ids);
    app.picked = [];
    if (app.selected && ids.includes(app.selected)) app.selected = null;
    await refreshItems();
    toast(ids.length > 1 ? t('trash.movedN', { n: ids.length }) : t('trash.moved'), 'info');
  } catch (e) {
    toastError(e);
  }
}

export async function restoreItems(ids: string[]) {
  if (!ids.length) return;
  try {
    await api.itemsRestore(ids);
    app.picked = [];
    await refreshItems();
    toast(t('trash.restored'), 'info');
  } catch (e) {
    toastError(e);
  }
}

export function visibleItems(): Overview[] {
  return groupedItems().flatMap((g) => g.items);
}


let peersBusy = false;

export async function syncPeersQuietly() {
  if (peersBusy || !app.status || app.status.locked || !app.status.peers?.some((p) => p.serves)) return;
  peersBusy = true;
  try {
    await api.peersSync();
    await refreshStatus();
  } catch {
  } finally {
    peersBusy = false;
  }
}
