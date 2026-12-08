import { loadSettings, pageBlock, type Settings } from "./shared/settings";
import { hostOf, sameSite, siteOf } from "./shared/site";
import type { ConnState, MenuData, MenuMode, PasskeyAsk, PasskeyInfo, Summary } from "./shared/types";

const HOST = "com.presto.bridge";
const VERSION = chrome.runtime.getManifest().version;
const BROWSER = typeof (globalThis as any).browser !== "undefined" && navigator.userAgent.includes("Firefox") ? "firefox" : "chrome";

class BridgeError extends Error {
  constructor(
    public code: string,
    message: string,
  ) {
    super(message);
  }
}

let port: chrome.runtime.Port | null = null;
let state: ConnState = "connecting";
let locked = true;
let nextId = 1;
let connecting: Promise<void> | null = null;
let retryTimer: ReturnType<typeof setTimeout> | null = null;
let retryDelay = 2000;
const waiting = new Map<number, { resolve: (v: any) => void; reject: (e: any) => void; timer: ReturnType<typeof setTimeout> }>();

function setState(s: ConnState, l = locked): void {
  const changed = s !== state || l !== locked;
  state = s;
  locked = l;
  if (changed) broadcast();
}

function broadcast(): void {
  chrome.runtime.sendMessage({ type: "state-changed", state, locked }).catch(() => {});
  chrome.action.setBadgeText({ text: state === "ready" && locked ? "•" : "" }).catch(() => {});
}

function rejectAll(code: string): void {
  for (const [id, w] of waiting) {
    clearTimeout(w.timer);
    w.reject(new BridgeError(code, code));
    waiting.delete(id);
  }
}

function scheduleRetry(): void {
  if (retryTimer) return;
  retryTimer = setTimeout(() => {
    retryTimer = null;
    connect();
  }, retryDelay);
  retryDelay = Math.min(retryDelay * 2, 30000);
}

function raw(p: chrome.runtime.Port, op: string, body: Record<string, unknown> = {}, timeout = 15000): Promise<any> {
  const id = nextId++;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      waiting.delete(id);
      reject(new BridgeError("timeout", "Presto did not answer"));
    }, timeout);
    waiting.set(id, { resolve, reject, timer });
    try {
      p.postMessage({ ...body, id, op });
    } catch {
      clearTimeout(timer);
      waiting.delete(id);
      reject(new BridgeError("closed", "disconnected"));
    }
  });
}

function connect(): Promise<void> {
  if (port && state === "ready") return Promise.resolve();
  if (connecting) return connecting;
  connecting = new Promise<void>((resolve) => {
    let p: chrome.runtime.Port;
    let greeted = false;
    try {
      p = chrome.runtime.connectNative(HOST);
    } catch {
      setState("no-host");
      connecting = null;
      scheduleRetry();
      return resolve();
    }
    port = p;
    p.onMessage.addListener(onMessage);
    p.onDisconnect.addListener(() => {
      const err = chrome.runtime.lastError?.message ?? "";
      if (port === p) port = null;
      rejectAll("closed");
      if (!greeted) {
        if (/not found|no such|specified native/i.test(err)) setState("no-host");
        else if (state !== "denied") setState("closed");
      } else if (state === "ready") {
        setState("closed");
      }
      connecting = null;
      scheduleRetry();
      resolve();
    });
    raw(p, "hello", { client: "extension", browser: BROWSER, version: VERSION }, 8000)
      .then((r) => {
        greeted = true;
        retryDelay = 2000;
        setState("ready", !!r.locked);
        connecting = null;
        resolve();
      })
      .catch((e: BridgeError) => {
        greeted = true;
        setState(e.code === "denied" ? "denied" : e.code === "app-closed" ? "closed" : e.code === "closed" ? state : "closed");
        if (port === p) port = null;
        try {
          p.disconnect();
        } catch {}
        connecting = null;
        scheduleRetry();
        resolve();
      });
  });
  return connecting;
}

async function ensure(): Promise<void> {
  if (state !== "ready" || !port) {
    if (retryTimer) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
    await connect();
  }
}

async function call(op: string, body: Record<string, unknown> = {}, timeout = 15000): Promise<any> {
  await ensure();
  if (!port || state !== "ready") throw new BridgeError(state, state);
  try {
    return await raw(port, op, body, timeout);
  } catch (e) {
    if (e instanceof BridgeError && e.code === "locked") setState(state, true);
    throw e;
  }
}

function onMessage(msg: any): void {
  if (msg && typeof msg.event === "string") {
    switch (msg.event) {
      case "locked":
        setState(state, true);
        break;
      case "unlocked":
        setState(state, false);
        break;
      case "active-tab":
        answerActiveTab(msg.request);
        break;
      case "fill":
        agentFill(msg);
        break;
    }
    return;
  }
  const w = waiting.get(msg?.id);
  if (!w) return;
  waiting.delete(msg.id);
  clearTimeout(w.timer);
  if (msg.ok) {
    w.resolve(msg);
  } else {
    w.reject(new BridgeError(msg.code ?? "other", msg.error ?? "failed"));
  }
}

async function focusedTab(): Promise<chrome.tabs.Tab | undefined> {
  const [tab] = await chrome.tabs.query({ active: true, lastFocusedWindow: true });
  return tab;
}

async function answerActiveTab(request: number): Promise<void> {
  const tab = await focusedTab().catch(() => undefined);
  port?.postMessage({ id: nextId++, op: "active-tab", request, url: tab?.url ?? "" });
}

async function agentFill(ev: any): Promise<void> {
  let ok = false;
  try {
    const s = await loadSettings();
    const tab = await focusedTab();
    if (tab?.id !== undefined && tab.url === ev.url && pageBlock(ev.url, s) === null) {
      const n = await deliver(tab.id, ev.url, { fields: ev.fields, designations: ev.designations, totp: ev.totp });
      ok = n > 0;
    }
  } catch {}
  ev.fields = null;
  ev.totp = null;
  port?.postMessage({ id: nextId++, op: "filled", request: ev.request, ok });
}

async function framesOf(tabId: number): Promise<{ frameId: number; url: string }[]> {
  try {
    const res = await chrome.scripting.executeScript({ target: { tabId, allFrames: true }, func: () => location.href });
    return res.map((r) => ({ frameId: r.frameId, url: String(r.result ?? "") }));
  } catch {
    return [{ frameId: 0, url: (await chrome.tabs.get(tabId)).url ?? "" }];
  }
}

async function deliver(tabId: number, url: string, payload: any, frameId?: number, token?: string): Promise<number> {
  const frames = (await framesOf(tabId)).filter((f) => (frameId === undefined || f.frameId === frameId) && sameSite(f.url, url));
  frames.sort((a, b) => a.frameId - b.frameId);
  let filled = 0;
  for (const f of frames) {
    try {
      const r = await chrome.tabs.sendMessage(tabId, { type: "fill", url, payload, token }, { frameId: f.frameId });
      filled += r?.filled ?? 0;
    } catch {}
  }
  return filled;
}

interface MenuCtx {
  tabId: number;
  frameId: number;
  url: string;
  mode: MenuMode;
  passkey?: PasskeyAsk & { userHandle?: string; userName?: string; displayName?: string; exclude?: string[] };
  resolve?: (r: any) => void;
}

const menus = new Map<string, MenuCtx>();

function originOf(url: string): string {
  try {
    return new URL(url).origin;
  } catch {
    return "";
  }
}

function finish(token: string, r: any): void {
  const ctx = menus.get(token);
  if (!ctx) return;
  menus.delete(token);
  ctx.resolve?.(r);
}

async function itemsFor(mode: MenuMode, url: string): Promise<Summary[]> {
  if (mode === "login" || mode === "new-password" || mode === "otp") {
    const r = await call("match", { url });
    const items: Summary[] = r.items ?? [];
    if (mode === "otp") return items.filter((i) => i.totp);
    return items.filter((i) => i.type === "login");
  }
  const r = await call("search", { query: "" });
  const all: Summary[] = r.items ?? [];
  if (mode === "card") return all.filter((i) => i.type === "card");
  if (mode === "identity") return all.filter((i) => i.type === "identity" || i.type === "national_id");
  return [];
}

async function passkeysFor(ctx: MenuCtx): Promise<PasskeyInfo[]> {
  if (!ctx.passkey) return [];
  const r = await call("passkey-list", { origin: originOf(ctx.url), rpId: ctx.passkey.rpId, allow: ctx.passkey.allow?.length ? ctx.passkey.allow : undefined });
  return r.passkeys ?? [];
}

async function menuData(ctx: MenuCtx): Promise<MenuData> {
  await ensure();
  const base: MenuData = { state, locked, mode: ctx.mode, host: hostOf(ctx.url), items: [], passkeys: [], rpId: ctx.passkey?.rpId, userName: ctx.passkey?.userName };
  if (state !== "ready" || locked) return base;
  try {
    if (ctx.mode === "passkey-create") return base;
    if (ctx.mode === "passkey-get") return { ...base, passkeys: await passkeysFor(ctx) };
    const [items, passkeys] = await Promise.all([itemsFor(ctx.mode, ctx.url), passkeysFor(ctx).catch(() => [])]);
    return { ...base, items, passkeys };
  } catch (e) {
    if (e instanceof BridgeError && e.code === "locked") return { ...base, locked: true };
    return { ...base, state };
  }
}

function errCode(e: unknown): string {
  return e instanceof BridgeError ? e.code : "other";
}

async function popupList(query: string, tabId?: number) {
  await ensure();
  const tab = tabId !== undefined ? await chrome.tabs.get(tabId).catch(() => undefined) : await focusedTab();
  const url = tab?.url ?? "";
  const base = { state, locked, host: hostOf(url), matches: [] as Summary[], items: [] as Summary[] };
  if (state !== "ready") return base;
  try {
    const [m, s] = await Promise.all([siteOf(url) ? call("match", { url }) : Promise.resolve({ items: [] }), call("search", { query })]);
    setState(state, false);
    return { ...base, locked: false, matches: m.items ?? [], items: s.items ?? [] };
  } catch (e) {
    if (errCode(e) === "locked") return { ...base, locked: true };
    return { ...base, state };
  }
}

async function popupFill(item: string, tabId?: number) {
  const tab = tabId !== undefined ? await chrome.tabs.get(tabId).catch(() => undefined) : await focusedTab();
  const url = tab?.url ?? "";
  if (!tab?.id || !siteOf(url)) return { ok: false, code: "not-a-page" };
  const block = pageBlock(url, await loadSettings());
  if (block) return { ok: false, code: block };
  let payload: any;
  try {
    payload = await call("fill", { item, url });
  } catch (e) {
    return { ok: false, code: errCode(e) };
  }
  const now = await chrome.tabs.get(tab.id).catch(() => undefined);
  if (now?.url !== url) return { ok: false, code: "other-site" };
  const n = await deliver(tab.id, url, { fields: payload.fields, designations: payload.designations, totp: payload.totp });
  payload = null;
  return n > 0 ? { ok: true, filled: n } : { ok: false, code: "nothing" };
}

interface PendingSave {
  url: string;
  username: string;
  password: string;
  timer: ReturnType<typeof setTimeout>;
}

const pendingSave = new Map<number, PendingSave>();
const lastUser = new Map<number, { site: string; username: string; at: number }>();

function dropSave(tabId: number): void {
  const p = pendingSave.get(tabId);
  if (!p) return;
  clearTimeout(p.timer);
  p.password = "";
  pendingSave.delete(tabId);
}

async function confirmSave(tabId: number): Promise<void> {
  const p = pendingSave.get(tabId);
  if (!p) return;
  const body = { url: p.url, username: p.username, password: p.password };
  dropSave(tabId);
  const s = await loadSettings();
  if (!s.savePrompt || !s.autofill || pageBlock(body.url, s)) return;
  call("save", body, 300000).catch(() => {});
}

chrome.tabs.onUpdated.addListener((tabId, info) => {
  if (info.status === "loading" || info.url) {
    if (pendingSave.has(tabId)) confirmSave(tabId);
  }
});

chrome.tabs.onRemoved.addListener((tabId) => {
  dropSave(tabId);
  lastUser.delete(tabId);
  for (const [token, ctx] of menus) if (ctx.tabId === tabId) finish(token, { fallback: true });
});

type Handler = (msg: any, sender: chrome.runtime.MessageSender) => Promise<any> | any;

const fromContent = (sender: chrome.runtime.MessageSender) => sender.tab?.id !== undefined && sender.frameId !== undefined && !!sender.url && !sender.url.startsWith(chrome.runtime.getURL(""));
const fromExtension = (sender: chrome.runtime.MessageSender) => !!sender.url && sender.url.startsWith(chrome.runtime.getURL("")) && sender.id === chrome.runtime.id;

function menuCtxFor(msg: any, sender: chrome.runtime.MessageSender): MenuCtx | null {
  if (!fromExtension(sender)) return null;
  const ctx = menus.get(msg.token);
  if (!ctx || sender.tab?.id !== ctx.tabId) return null;
  return ctx;
}

const handlers: Record<string, Handler> = {
  async state() {
    await ensure();
    return { state, locked };
  },
  async retry() {
    retryDelay = 2000;
    await ensure();
    return { state, locked };
  },
  async unlock() {
    await call("show-unlock").catch(() => {});
    return {};
  },
  async lock() {
    await call("lock").catch(() => {});
    setState(state, true);
    return {};
  },
  async "popup-list"(msg, sender) {
    if (!fromExtension(sender)) return null;
    return popupList(String(msg.query ?? ""), msg.tabId);
  },
  async "popup-fill"(msg, sender) {
    if (!fromExtension(sender)) return null;
    return popupFill(String(msg.item), msg.tabId);
  },
  "menu-open"(msg, sender) {
    if (!fromContent(sender)) return null;
    for (const [token, ctx] of menus) if (ctx.tabId === sender.tab!.id && !ctx.resolve) menus.delete(token);
    menus.set(String(msg.token), {
      tabId: sender.tab!.id!,
      frameId: sender.frameId!,
      url: sender.url!,
      mode: msg.mode,
      passkey: msg.passkey ? { rpId: String(msg.passkey.rpId), allow: msg.passkey.allow ?? [], hash: msg.passkey.hash } : undefined,
    });
    return {};
  },
  "menu-closed"(msg, sender) {
    if (!fromContent(sender)) return null;
    const ctx = menus.get(msg.token);
    if (ctx && ctx.tabId === sender.tab!.id && !ctx.resolve) menus.delete(msg.token);
    return {};
  },
  "menu-cancel"(msg, sender) {
    if (!fromContent(sender)) return null;
    const ctx = menus.get(msg.token);
    if (ctx && ctx.tabId === sender.tab!.id) finish(msg.token, { error: "abort" });
    return {};
  },
  async "menu-data"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx) return null;
    return menuData(ctx);
  },
  "menu-size"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx) return null;
    chrome.tabs.sendMessage(ctx.tabId, { type: "menu-size", token: msg.token, height: Number(msg.height) }, { frameId: ctx.frameId }).catch(() => {});
    return {};
  },
  "menu-dismiss"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx) return null;
    if (ctx.resolve) finish(msg.token, { fallback: true });
    else chrome.tabs.sendMessage(ctx.tabId, { type: "menu-close", token: msg.token }, { frameId: ctx.frameId }).catch(() => {});
    return {};
  },
  async "menu-others"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx) return null;
    try {
      await chrome.action.openPopup();
    } catch {
      return { ok: false };
    }
    chrome.tabs.sendMessage(ctx.tabId, { type: "menu-close", token: msg.token }, { frameId: ctx.frameId }).catch(() => {});
    return { ok: true };
  },
  "menu-focus"(msg, sender) {
    if (!fromContent(sender)) return null;
    const ctx = menus.get(msg.token);
    if (ctx && ctx.tabId === sender.tab!.id) chrome.runtime.sendMessage({ type: "menu-focus", token: msg.token }).catch(() => {});
    return {};
  },
  async "menu-pick"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx) return null;
    const s = await loadSettings();
    if (pageBlock(ctx.url, s)) return { ok: false, code: "excluded" };
    let payload: any;
    try {
      payload = await call("fill", { item: String(msg.item), url: ctx.url });
    } catch (e) {
      return { ok: false, code: errCode(e) };
    }
    const n = await deliver(ctx.tabId, ctx.url, { fields: payload.fields, designations: payload.designations, totp: payload.totp }, ctx.frameId, msg.token);
    payload = null;
    menus.delete(msg.token);
    return { ok: n > 0 };
  },
  async "menu-generate"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx) return null;
    let r: any;
    try {
      r = await call("generate", { url: ctx.url });
    } catch (e) {
      return { ok: false, code: errCode(e) };
    }
    await chrome.tabs.sendMessage(ctx.tabId, { type: "generated", url: ctx.url, password: r.password, token: msg.token }, { frameId: ctx.frameId }).catch(() => {});
    r = null;
    menus.delete(msg.token);
    return { ok: true };
  },
  async "menu-passkey"(msg, sender) {
    const ctx = menuCtxFor(msg, sender);
    if (!ctx?.passkey) return null;
    const pk = ctx.passkey;
    const origin = originOf(ctx.url);
    if (msg.action === "other") {
      finish(msg.token, { fallback: true });
      return {};
    }
    try {
      if (msg.action === "create" && ctx.mode === "passkey-create") {
        const r = await call(
          "passkey-create",
          { origin, rpId: pk.rpId, userHandle: pk.userHandle, userName: pk.userName ?? "", displayName: pk.displayName ?? "", exclude: pk.exclude?.length ? pk.exclude : undefined },
          180000,
        );
        finish(msg.token, { result: { credentialId: r.credentialId, attestationObject: r.attestationObject, authenticatorData: r.authenticatorData, publicKey: r.publicKey, publicKeyAlgorithm: r.publicKeyAlgorithm, transports: r.transports } });
        return { ok: true };
      }
      if (msg.action === "use") {
        const r = await call("passkey-get", { origin, rpId: pk.rpId, credentialId: String(msg.credentialId), clientDataHash: pk.hash }, 180000);
        const result = { credentialId: r.credentialId, authenticatorData: r.authenticatorData, signature: r.signature, userHandle: r.userHandle };
        if (ctx.resolve) finish(msg.token, { result });
        else {
          menus.delete(msg.token);
          chrome.tabs.sendMessage(ctx.tabId, { type: "passkey-conditional", token: msg.token, result }, { frameId: ctx.frameId }).catch(() => {});
        }
        return { ok: true };
      }
    } catch (e) {
      const code = errCode(e);
      if (code === "locked") return { ok: false, code };
      if (ctx.resolve) finish(msg.token, { error: code });
      return { ok: false, code };
    }
    return null;
  },
  async "passkey-precheck"(msg, sender) {
    if (!fromContent(sender)) return null;
    const s = await loadSettings();
    if (!s.passkeys || !s.autofill || pageBlock(sender.url, s)) return { fallback: true };
    await ensure();
    if (state !== "ready") return { fallback: true };
    if (msg.mode === "create") {
      try {
        const st = await call("status", {}, 4000);
        setState(state, !!st.locked);
        return { locked: !!st.locked };
      } catch {
        return { fallback: true };
      }
    }
    try {
      const r = await call("passkey-list", { origin: originOf(sender.url!), rpId: String(msg.rpId), allow: msg.allow?.length ? msg.allow : undefined });
      return { locked: false, passkeys: r.passkeys ?? [] };
    } catch (e) {
      if (errCode(e) === "locked") return { locked: true, passkeys: [] };
      return { fallback: true };
    }
  },
  async "passkey-get"(msg, sender) {
    if (!fromContent(sender)) return null;
    try {
      const r = await call("passkey-get", { origin: originOf(sender.url!), rpId: String(msg.rpId), credentialId: String(msg.credentialId), clientDataHash: String(msg.clientDataHash) }, 180000);
      return { result: { credentialId: r.credentialId, authenticatorData: r.authenticatorData, signature: r.signature, userHandle: r.userHandle } };
    } catch (e) {
      const code = errCode(e);
      return code === "locked" || code === "closed" || code === "timeout" ? { fallback: true } : { error: code };
    }
  },
  "username-seen"(msg, sender) {
    if (!fromContent(sender)) return null;
    lastUser.set(sender.tab!.id!, { site: siteOf(sender.url) ?? "", username: String(msg.username).slice(0, 256), at: Date.now() });
    return {};
  },
  "save-pending"(msg, sender) {
    if (!fromContent(sender)) return null;
    const tabId = sender.tab!.id!;
    dropSave(tabId);
    let username = String(msg.username ?? "");
    const prev = lastUser.get(tabId);
    if (!username && prev && prev.site === siteOf(sender.url) && Date.now() - prev.at < 10 * 60000) username = prev.username;
    pendingSave.set(tabId, { url: sender.url!, username, password: String(msg.password ?? ""), timer: setTimeout(() => dropSave(tabId), 12000) });
    return {};
  },
  "save-confirm"(_msg, sender) {
    if (!fromContent(sender)) return null;
    confirmSave(sender.tab!.id!);
    return {};
  },
  "save-cancel"(_msg, sender) {
    if (!fromContent(sender)) return null;
    dropSave(sender.tab!.id!);
    return {};
  },
};

chrome.runtime.onMessage.addListener((msg, sender, reply) => {
  if (msg?.type === "passkey-wait") {
    if (!fromContent(sender)) return false;
    const ask = msg.ask ?? {};
    menus.set(String(msg.token), {
      tabId: sender.tab!.id!,
      frameId: sender.frameId!,
      url: sender.url!,
      mode: msg.mode === "passkey-create" ? "passkey-create" : "passkey-get",
      passkey: {
        rpId: String(ask.rpId),
        allow: ask.allow ?? [],
        hash: ask.hash,
        userHandle: ask.userHandle,
        userName: ask.userName,
        displayName: ask.displayName,
        exclude: ask.exclude ?? [],
      },
      resolve: reply,
    });
    return true;
  }
  const h = handlers[msg?.type];
  if (!h) return false;
  Promise.resolve()
    .then(() => h(msg, sender))
    .then(reply, () => reply(null));
  return true;
});

chrome.alarms.create("presto-reconnect", { periodInMinutes: 0.5 });
chrome.alarms.onAlarm.addListener((a) => {
  if (a.name === "presto-reconnect" && state !== "ready") {
    if (retryTimer) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
    connect();
  }
});

chrome.runtime.onStartup?.addListener(() => connect());
chrome.runtime.onInstalled.addListener(() => connect());
connect();
