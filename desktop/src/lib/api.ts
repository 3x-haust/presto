import type {
  ActivityEntry,
  Detail,
  Draft,
  Fail,
  Finding,
  GenOptions,
  Overview,
  PairOffer,
  Status,
  SyncResult,
} from './types';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

type Backend = {
  invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
  listen: (event: string, cb: (payload: any) => void) => Promise<() => void>;
};

let backend: Promise<Backend> | null = null;

function load(): Promise<Backend> {
  if (!backend) {
    backend = inTauri
      ? Promise.all([import('@tauri-apps/api/core'), import('@tauri-apps/api/event')]).then(([core, ev]) => ({
          invoke: (cmd, args) => core.invoke(cmd, args),
          listen: async (event, cb) => ev.listen(event, (e) => cb(e.payload)),
        }))
      : import('./mock').then((m) => m.backend);
  }
  return backend;
}

export function isFail(e: unknown): e is Fail {
  return typeof e === 'object' && e !== null && 'code' in e && 'message' in e;
}

export function failOf(e: unknown): Fail {
  if (isFail(e)) return e;
  return { code: 'other', message: e instanceof Error ? e.message : String(e) };
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const b = await load();
  return (await b.invoke(cmd, args)) as T;
}

export async function on(event: string, cb: (payload: any) => void): Promise<() => void> {
  const b = await load();
  return b.listen(event, cb);
}

export const api = {
  hello: (lang: string) => call<Status>('hello', { lang }),
  status: () => call<Status>('status'),
  setupCreate: (password: string, confirm: string) =>
    call<{ words: string[]; secretKey: string; kitPath: string; offerBiometric: boolean }>('setup_create', { password, confirm }),
  setupSaveKit: (path: string) => call('setup_save_kit', { path }),
  setupFinish: () => call<Status>('setup_finish'),
  unlock: (password: string) => call<{ offerBiometric: boolean }>('unlock', { password }),
  unlockBiometric: (reason: string) => call('unlock_biometric', { reason }),
  enableBiometric: (reason: string) => call<Status>('enable_biometric', { reason }),
  declineBiometric: () => call<Status>('decline_biometric'),
  disableBiometric: () => call<Status>('disable_biometric'),
  setVerifyDays: (days: number) => call<Status>('set_verify_days', { days }),
  openAutofillSettings: () => call<Record<string, never>>('open_autofill_settings'),
  pairOffer: () => call<PairOffer>('pair_offer'),
  pairCancel: () => call<Record<string, never>>('pair_cancel'),
  pairJoin: (code: string) => call<{ name: string }>('pair_join', { code }),
  pairFinish: (password: string) => call<Status & { offerBiometric: boolean }>('pair_finish', { password }),
  peerForget: (device: string) => call<Status>('peer_forget', { device }),
  peersSync: () => call<{ reached: string[]; missed: string[] }>('peers_sync'),
  lock: () => call('lock'),
  setAutoLock: (minutes: number) => call<Status>('set_auto_lock', { minutes }),
  recoveryCheck: (words: string) => call<{ ok: boolean; secretKeyOnDevice: boolean }>('recovery_check', { words }),
  recoveryFromFile: (path: string) => call<{ words?: string; piece?: string }>('recovery_from_file', { path }),
  recoverFinish: (words: string, password: string, confirm: string) =>
    call<{ newSecretKey: string | null }>('recover_finish', { words, password, confirm }),
  changePassword: (current: string, password: string, confirm: string) =>
    call('change_password', { current, password, confirm }),
  secretKeyShow: (password: string) => call<{ secretKey: string }>('secret_key_show', { password }),
  recoveryNewStart: (password: string) =>
    call<{ words: string[]; picks: number[]; kitPath: string }>('recovery_new_start', { password }),
  recoveryNewSaveKit: (path: string) => call('recovery_new_save_kit', { path }),
  recoveryNewConfirm: (answers: string[]) => call('recovery_new_confirm', { answers }),
  recoveryNewCancel: () => call('recovery_new_cancel'),
  emergencyKit: (words: string, people: number, need: number, folder: string) =>
    call<{ paths: string[]; folder: string }>('emergency_kit', { words, people, need, folder }),
  defaultFolder: () => call<{ folder: string }>('default_folder'),
  reset: (confirm: string) => call<Status>('reset', { confirm }),
  itemsList: () => call<{ items: Overview[]; unreadable: number; trash?: Overview[] }>('items_list'),
  itemOpen: (id: string) => call<Detail>('item_open', { id }),
  itemReveal: (id: string, field: string) => call<{ label: string; value: string }>('item_reveal', { id, field }),
  itemCopy: (id: string, field: string) => call<{ label: string; clearsIn: number | null }>('item_copy', { id, field }),
  copyText: (value: string, secret: boolean) => call<{ clearsIn: number | null }>('copy_text', { value, secret }),
  itemTotp: (id: string) => call<{ code: string; left: number; period: number }>('item_totp', { id }),
  itemDraft: (id: string) => call<Draft>('item_draft', { id }),
  itemNewDraft: (kind: string) => call<Draft>('item_new_draft', { kind }),
  itemSave: (id: string | null, draft: Draft) => call<{ id: string }>('item_save', { id, draft }),
  itemDelete: (id: string) => call('item_delete', { id }),
  itemPasskeyDelete: (id: string, credentialId: string) => call('item_passkey_delete', { id, credentialId }),
  itemFavorite: (id: string, on: boolean) => call('item_favorite', { id, on }),
  itemsDelete: (ids: string[]) => call<{ deleted: number }>('items_delete', { ids }),
  itemsFavorite: (ids: string[], on: boolean) => call('items_favorite', { ids, on }),
  itemsRestore: (ids: string[]) => call('items_restore', { ids }),
  itemsPurge: (ids: string[]) => call<{ deleted: number }>('items_purge', { ids }),
  itemSetAccess: (id: string, access: string | null) => call('item_set_access', { id, access }),
  activity: (id: string | null) => call<ActivityEntry[]>('activity', { id }),
  generate: (options: GenOptions) => call<{ value: string; strength: number }>('generate', { options }),
  strength: (value: string) => call<{ strength: number }>('strength', { value }),
  importPreview: (path: string) =>
    call<{ source: string; items: { title: string; type: string; site?: string }[]; skipped: { row: number; title: string; reason: string }[] }>(
      'import_preview',
      { path },
    ),
  importCommit: (path: string) =>
    call<{ imported: number; source: string; skipped: { row: number; title: string; reason: string }[] }>('import_commit', { path }),
  export: (path: string, format: string, passwords: boolean, notes: boolean, totp: boolean, password: string) =>
    call<{ exported: number; path: string }>('export', { path, format, passwords, notes, totp, password }),
  check: () => call<{ checked: number; findings: Finding[] }>('check'),
  checkBreached: () => call<{ checked: number; findings: Finding[]; at: number }>('check_breached'),
  shareKey: () => call<{ key: string; check: string }>('share_key'),
  shareInspect: (key: string) => call<{ check: string }>('share_inspect', { key }),
  shareItem: (id: string, key: string, from: string, password: string, path: string) =>
    call<{ path: string; check: string }>('share_item', { id, key, from, password, path }),
  receivePreview: (path: string) =>
    call<{ from: string; check: string; title: string; type: string; subtitle: string; sites: string[] }>('receive_preview', { path }),
  receiveCommit: (path: string) => call<{ id: string }>('receive_commit', { path }),
  syncSet: (folder: string) => call<SyncResult>('sync_set', { folder }),
  syncOff: () => call<Status>('sync_off'),
  syncNow: () => call<SyncResult>('sync_now'),
  setAgentDefault: (access: string) => call<Status>('set_agent_default', { access }),
  uiSet: (key: string, value: unknown) => call<{ sidebarHidden: boolean; sidebarWidth: number }>('ui_set', { key, value }),
  setAlwaysWhileLocked: (on: boolean, password: string | null) => call<Status>('set_always_while_locked', { on, password }),
  promptAnswer: (prompt: number, allow: boolean) => call('prompt_answer', { prompt, allow }),
  showMain: () => call('show_main'),
  hideQuick: () => call('hide_quick'),
  buddyShow: (guide: { mode: 'ext' | 'export'; id: string; kind: string; name: string; icon: string | null }) => call('buddy_show', { guide }),
  buddyDone: (mode: 'ext' | 'export', text: string) => call('buddy_done', { mode, text }),
  buddyHide: (back: boolean) => call('buddy_hide', { back }),
  axState: () => call<boolean | null>('ax_state'),
  axGuide: () => call('ax_guide'),
  buddyDrag: () => call('buddy_drag'),
  pointerHide: (back: boolean) => call('pointer_hide', { back }),
  pointerNext: () => call('pointer_next'),
  browserConnected: () => call<boolean>('browser_connected'),
  browsersInstalled: () => call<Browser[]>('browsers_installed'),
  importCandidates: () => call<Candidate[]>('import_candidates'),
  openExportPage: (id: string) => call('open_export_page', { id }),
  openInBrowser: (id: string, url: string) => call('open_in_browser', { id, url }),
  trashExport: (path: string) => call('trash_export', { path }),
  takeOpenedFile: () => call<string | null>('take_opened_file'),
};

export type Browser = { id: string; name: string; kind: 'chromium' | 'firefox' | 'safari' | 'manager'; icon: string | null; running: boolean };
export type Candidate = { path: string; name: string; source: string; count: number; modified: number };

type Filter = { name: string; extensions: string[] };

export async function pickFile(filters: Filter[]): Promise<string | null> {
  if (!inTauri) return (await import('./mock')).mockPick('open', filters);
  const { open } = await import('@tauri-apps/plugin-dialog');
  const r = await open({ multiple: false, directory: false, filters });
  return typeof r === 'string' ? r : null;
}

export async function pickFolder(): Promise<string | null> {
  if (!inTauri) return (await import('./mock')).mockPick('folder', []);
  const { open } = await import('@tauri-apps/plugin-dialog');
  const r = await open({ multiple: false, directory: true });
  return typeof r === 'string' ? r : null;
}

export async function pickSave(defaultPath: string, filters: Filter[]): Promise<string | null> {
  if (!inTauri) return (await import('./mock')).mockPick('save', filters, defaultPath);
  const { save } = await import('@tauri-apps/plugin-dialog');
  return (await save({ defaultPath, filters })) ?? null;
}

export async function openSite(site: string) {
  const url = /^[a-z][a-z0-9+.-]*:\/\//i.test(site) ? site : `https://${site}`;
  if (!/^https?:\/\//i.test(url)) return;
  if (!inTauri) return;
  const { openUrl } = await import('@tauri-apps/plugin-opener');
  await openUrl(url);
}

export async function onFileDrop(cb: (paths: string[]) => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { getCurrentWebview } = await import('@tauri-apps/api/webview');
  return getCurrentWebview().onDragDropEvent((e) => {
    if (e.payload.type === 'drop') cb(e.payload.paths);
  });
}
