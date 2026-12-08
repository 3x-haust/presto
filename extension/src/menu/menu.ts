import { brandTile } from "../shared/brand";
import { esc, icons, initial, mark } from "../shared/icons";
import { lang, t, typeName } from "../shared/i18n";
import type { MenuData, PasskeyInfo, Summary } from "../shared/types";

document.documentElement.lang = lang;
const token = location.hash.slice(1);
const app = document.getElementById("app")!;
let data: MenuData | null = null;
let busy = false;
let error = "";
let note = "";

const send = (msg: Record<string, unknown>): Promise<any> => chrome.runtime.sendMessage({ ...msg, token }).catch(() => null);

function reportSize(): void {
  send({ type: "menu-size", height: Math.ceil(app.getBoundingClientRect().height) });
}
new ResizeObserver(reportSize).observe(app);

function head(host: string): string {
  return `<div class="head">${mark(14)}<span class="host">${esc(host)}</span><button class="x" data-act="dismiss" aria-label="${esc(t("close"))}">${icons.close}</button></div>`;
}

function itemRow(i: Summary): string {
  const sub = i.username || typeName(i.type);
  const tileIcon = i.type === "card" ? icons.card : i.type === "identity" || i.type === "national_id" ? icons.person : esc(initial(i.title));
  const tile = brandTile(i.sites) ?? `<span class="tile">${tileIcon}</span>`;
  return `<button class="row" data-item="${esc(i.id)}">${tile}<span class="text"><span class="title">${esc(i.title)}</span><span class="sub">${esc(sub)}</span></span>${i.totp && data?.mode === "otp" ? `<span class="aside">${icons.clock}</span>` : ""}</button>`;
}

function passkeyRow(p: PasskeyInfo): string {
  const who = p.userName || p.displayName || p.title;
  return `<button class="row" data-passkey="${esc(p.credentialId)}"><span class="tile small accent">${icons.passkey}</span><span class="text"><span class="title">${esc(who)}</span><span class="sub">${esc(t("passkeyFor"))} · ${esc(p.title)}</span></span></button>`;
}

function stateBlock(d: MenuData): string | null {
  if (d.state === "ready" && !d.locked) return null;
  if (d.state === "ready" && d.locked) {
    return `<div class="inline-state"><span class="tile small slate">${icons.lock}</span><span class="text"><div class="title">${esc(t("locked"))}</div></span><button class="btn" data-act="unlock">${esc(t("unlock"))}</button></div>`;
  }
  if (d.state === "connecting") return `<div class="wait"><span class="dot"></span>${esc(t("connecting"))}</div>`;
  const title = d.state === "no-host" ? t("noHost") : d.state === "denied" ? t("denied") : t("closed");
  const sub = d.state === "no-host" ? t("noHostHint") : d.state === "denied" ? t("deniedHint") : "";
  return `<div class="inline-state"><span class="tile small slate">${icons.power.replace(/width="28" height="28"/, 'width="16" height="16"')}</span><span class="text"><div class="title">${esc(title)}</div>${sub ? `<div class="sub">${esc(sub)}</div>` : ""}</span><button class="btn quiet" data-act="retry">${esc(t("retry"))}</button></div>`;
}

function emptyText(mode: MenuData["mode"]): string {
  if (mode === "card") return t("noCards");
  if (mode === "identity") return t("noIdentities");
  if (mode === "otp") return t("noCodes");
  return t("noLogins");
}

function render(): void {
  const d = data;
  if (!d) {
    app.innerHTML = `${head("")}<div class="wait"><span class="dot"></span>${esc(t("connecting"))}</div>`;
    return;
  }
  const err = error ? `<div class="err">${esc(error)}</div>` : note ? `<div class="note">${esc(note)}</div>` : "";
  if (d.mode === "passkey-create" || d.mode === "passkey-get") return renderCard(d, err);
  const st = stateBlock(d);
  if (st) {
    app.innerHTML = head(d.host) + st + err;
    return;
  }
  if (busy) {
    app.innerHTML = `${head(d.host)}<div class="wait"><span class="dot"></span>${esc(t("confirmInApp"))}</div>`;
    return;
  }
  const rows: string[] = [];
  if (d.mode === "new-password") {
    rows.push(`<button class="row" data-act="generate"><span class="tile small accent">${icons.wand}</span><span class="text"><span class="title">${esc(t("generate"))}</span><span class="sub">${esc(t("generateHint"))}</span></span></button>`);
  }
  for (const p of d.passkeys) rows.push(passkeyRow(p));
  for (const i of d.items) rows.push(itemRow(i));
  const empty = d.items.length === 0 && d.passkeys.length === 0 && d.mode !== "new-password" ? `<div class="empty">${esc(emptyText(d.mode))}</div>` : "";
  const others = d.mode === "login" || d.mode === "otp" ? `<div class="foot"><button class="other" data-act="others"><span class="glyph">${icons.list}</span><span>${esc(t("otherItems"))}</span></button></div>` : "";
  app.innerHTML = `${head(d.host)}<div class="list">${rows.join("")}</div>${empty}${others}${err}`;
}

function renderCard(d: MenuData, err: string): void {
  const site = d.rpId ?? d.host;
  const headHtml = `<div class="head">${mark(14)}<span class="host">Presto</span><button class="x" data-act="other" aria-label="${esc(t("close"))}">${icons.close}</button></div>`;
  const other = `<button class="btn quiet" data-act="other">${esc(t("otherDevice"))}</button>`;
  if (d.state === "ready" && d.locked) {
    app.innerHTML = `${headHtml}<div class="card-body"><span class="tile slate">${icons.lock}</span><div><h1>${esc(t("locked"))}</h1></div></div><div class="actions"><button class="btn" data-act="unlock">${esc(t("unlock"))}</button>${other}</div>${err}`;
    return;
  }
  if (d.state !== "ready") {
    app.innerHTML = `${headHtml}<div class="card-body"><span class="tile slate">${icons.lock}</span><div><h1>${esc(t("closed"))}</h1></div></div><div class="actions">${other}</div>`;
    return;
  }
  if (busy) {
    app.innerHTML = `${headHtml}<div class="card-body"><span class="tile accent">${icons.passkey}</span><div><h1>${esc(d.mode === "passkey-create" ? t("passkeySave", { site }) : t("passkeyUse", { site }))}</h1><p>${esc(t("confirmInApp"))}</p></div></div>`;
    return;
  }
  if (d.mode === "passkey-create") {
    app.innerHTML = `${headHtml}<div class="card-body"><span class="tile accent">${icons.passkey}</span><div><h1>${esc(t("passkeySave", { site }))}</h1><p>${esc(d.userName ?? "")}</p></div></div><div class="actions"><button class="btn" data-act="create">${esc(t("passkeySaveIn"))}</button>${other}</div>${err}`;
    return;
  }
  app.innerHTML = `${headHtml}<div class="card-body" style="padding-bottom:4px"><div><h1>${esc(t("passkeyUse", { site }))}</h1></div></div><div class="list">${d.passkeys.map(passkeyRow).join("")}</div><div class="foot"><button class="row" data-act="other"><span class="tile small slate">${icons.phone}</span><span class="text"><span class="title">${esc(t("otherDevice"))}</span></span></button></div>${err}`;
}

function errorText(code: string | undefined): string {
  switch (code) {
    case "other-site":
      return t("otherSite");
    case "no-site":
      return t("noSite");
    case "insecure":
      return t("insecure");
    case "excluded":
      return t("excluded");
    case "locked":
      return t("locked");
    default:
      return t("failed");
  }
}

async function load(): Promise<void> {
  data = await send({ type: "menu-data" });
  if (!data) {
    send({ type: "menu-dismiss" });
    return;
  }
  render();
}

async function act(el: HTMLElement): Promise<void> {
  if (busy) return;
  error = "";
  note = "";
  const a = el.dataset.act;
  if (a === "dismiss") return void send({ type: "menu-dismiss" });
  if (a === "other") return void send({ type: "menu-passkey", action: "other" }).then((r) => r ?? send({ type: "menu-dismiss" }));
  if (a === "unlock") return void chrome.runtime.sendMessage({ type: "unlock" });
  if (a === "others") {
    const r = await send({ type: "menu-others" });
    if (!r?.ok) {
      note = t("useToolbar");
      render();
    }
    return;
  }
  if (a === "retry") {
    data = null;
    render();
    await chrome.runtime.sendMessage({ type: "retry" });
    return load();
  }
  let r: any = null;
  busy = true;
  if (a === "generate") {
    r = await send({ type: "menu-generate" });
  } else if (a === "create") {
    render();
    r = await send({ type: "menu-passkey", action: "create" });
  } else if (el.dataset.passkey) {
    render();
    r = await send({ type: "menu-passkey", action: "use", credentialId: el.dataset.passkey });
  } else if (el.dataset.item) {
    r = await send({ type: "menu-pick", item: el.dataset.item });
  }
  busy = false;
  if (r && !r.ok) {
    if (r.code === "locked" && data) data.locked = true;
    error = errorText(r.code);
    render();
  }
}

app.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>("[data-act],[data-item],[data-passkey]");
  if (el) act(el);
});

document.addEventListener("keydown", (e) => {
  const rows = [...app.querySelectorAll<HTMLElement>(".row, .other")];
  const i = rows.indexOf(document.activeElement as HTMLElement);
  if (e.key === "ArrowDown") {
    e.preventDefault();
    rows[Math.min(i + 1, rows.length - 1)]?.focus();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    rows[Math.max(i - 1, 0)]?.focus();
  } else if (e.key === "Escape") {
    send({ type: data?.mode?.startsWith("passkey") ? "menu-passkey" : "menu-dismiss", action: "other" });
  }
});

chrome.runtime.onMessage.addListener((msg) => {
  if (msg?.type === "state-changed" && !busy) load();
  if (msg?.type === "menu-focus" && msg.token === token) app.querySelector<HTMLElement>(".row")?.focus();
});

render();
load();
