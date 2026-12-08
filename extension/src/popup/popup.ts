import { brandTile } from "../shared/brand";
import { esc, icons, initial, mark } from "../shared/icons";
import { lang, t, typeName } from "../shared/i18n";
import type { ConnState, Summary } from "../shared/types";

document.documentElement.lang = lang;
const params = new URLSearchParams(location.search);
const tabId = params.has("tab") ? Number(params.get("tab")) : undefined;

const $ = (id: string) => document.getElementById(id)!;
const main = $("main");
const foot = $("foot");
const q = $("q") as HTMLInputElement;
$("brand").innerHTML = mark(22);
$("search-icon").innerHTML = icons.search;
$("settings").innerHTML = icons.gear;
$("settings").setAttribute("aria-label", t("settings"));
$("settings").title = t("settings");
q.placeholder = t("search");

interface View {
  state: ConnState;
  locked: boolean;
  host: string;
  matches: Summary[];
  items: Summary[];
}

let view: View | null = null;
let seq = 0;

function row(i: Summary): string {
  const sub = i.username || typeName(i.type);
  const glyph = i.type === "card" ? icons.card : i.type === "identity" || i.type === "national_id" ? icons.person : esc(initial(i.title));
  const tile = brandTile(i.sites) ?? `<span class="tile">${glyph}</span>`;
  return `<button class="row" data-item="${esc(i.id)}">${tile}<span class="text"><span class="title">${esc(i.title)}</span><span class="sub">${esc(sub)}</span></span><span class="hint">${esc(t("fill"))}</span></button>`;
}

function state(glyph: string, title: string, hint: string, button = "", accent = false): string {
  return `<div class="state"><div class="glyph${accent ? " accent" : ""}">${glyph}</div><h2>${esc(title)}</h2><p>${esc(hint)}</p>${button}</div>`;
}

function renderFoot(v: View | null): void {
  if (!v) {
    foot.innerHTML = `<span class="dot"></span><span class="grow">${esc(t("connecting"))}</span>`;
    return;
  }
  const ready = v.state === "ready";
  const dot = ready ? (v.locked ? "warn" : "ok") : "";
  const label = ready ? (v.locked ? t("statusLocked") : t("statusReady")) : t("statusClosed");
  const lockBtn = ready && !v.locked ? `<button id="lock">${icons.lock}${esc(t("lock"))}</button>` : "";
  foot.innerHTML = `<span class="dot ${dot}"></span><span class="grow">${esc(label)}</span>${lockBtn}`;
}

function render(): void {
  const v = view;
  renderFoot(v);
  if (!v) {
    main.innerHTML = state(icons.power, t("connecting"), "");
    return;
  }
  q.disabled = v.state !== "ready" || v.locked;
  if (v.state === "no-host") {
    main.innerHTML = state(icons.plug, t("noHost"), t("noHostHint"), `<button class="btn quiet" data-act="retry">${esc(t("retry"))}</button>`);
    return;
  }
  if (v.state === "denied") {
    main.innerHTML = state(icons.plug, t("denied"), t("deniedHint"));
    return;
  }
  if (v.state !== "ready") {
    main.innerHTML = state(icons.power, t("closed"), t("closedHint"), `<button class="btn" data-act="retry">${esc(t("retry"))}</button>`, true);
    return;
  }
  if (v.locked) {
    main.innerHTML = state(icons.lockBig, t("locked"), t("lockedHint"), `<button class="btn" data-act="unlock">${esc(t("unlock"))}</button>`, true);
    return;
  }
  const query = q.value.trim();
  const matchIds = new Set(v.matches.map((m) => m.id));
  const rest = v.items.filter((i) => !matchIds.has(i.id));
  const ql = query.toLowerCase();
  const matches = query ? v.matches.filter((m) => m.title.toLowerCase().includes(ql) || (m.username ?? "").toLowerCase().includes(ql) || (m.sites ?? []).some((s) => s.toLowerCase().includes(ql))) : v.matches;
  if (matches.length === 0 && rest.length === 0) {
    main.innerHTML = query
      ? state(icons.search.replace(/width="16" height="16"/, 'width="26" height="26"'), t("noResults", { q: query }), t("noResultsHint"))
      : state(mark(28), t("empty"), t("emptyHint"));
    return;
  }
  let html = "";
  if (matches.length) html += `<div class="label">${esc(t("thisSite"))}${v.host ? ` · <span class="host">${esc(v.host)}</span>` : ""}</div>${matches.map(row).join("")}`;
  if (rest.length) html += `<div class="label">${esc(query ? t("results") : t("allItems"))}</div>${rest.map(row).join("")}`;
  main.innerHTML = html;
}

function toast(text: string): void {
  const el = $("toast");
  el.textContent = text;
  el.hidden = false;
  setTimeout(() => (el.hidden = true), 2600);
}

async function load(): Promise<void> {
  const my = ++seq;
  const r = await chrome.runtime.sendMessage({ type: "popup-list", query: q.value.trim(), tabId }).catch(() => null);
  if (my !== seq) return;
  view = r ?? { state: "closed", locked: false, host: "", matches: [], items: [] };
  render();
}

const ERR: Record<string, () => string> = {
  "other-site": () => t("otherSite"),
  "no-site": () => t("noSite"),
  insecure: () => t("insecure"),
  excluded: () => t("excluded"),
  "not-a-page": () => t("notAPage"),
  nothing: () => t("nothingToFill"),
  locked: () => t("lockedNow"),
};

async function fill(id: string): Promise<void> {
  const r = await chrome.runtime.sendMessage({ type: "popup-fill", item: id, tabId }).catch(() => null);
  if (r?.ok) {
    if (tabId === undefined) window.close();
    else toast("✓");
    return;
  }
  if (r?.code === "locked") return load();
  toast((ERR[r?.code ?? ""] ?? (() => t("failed")))());
}

main.addEventListener("click", async (e) => {
  const el = (e.target as Element).closest<HTMLElement>("[data-item],[data-act]");
  if (!el) return;
  if (el.dataset.item) return fill(el.dataset.item);
  if (el.dataset.act === "unlock") await chrome.runtime.sendMessage({ type: "unlock" });
  if (el.dataset.act === "retry") {
    view = null;
    render();
    await chrome.runtime.sendMessage({ type: "retry" });
    load();
  }
});

foot.addEventListener("click", async (e) => {
  if ((e.target as Element).closest("#lock")) {
    await chrome.runtime.sendMessage({ type: "lock" });
    load();
  }
});

$("settings").addEventListener("click", () => chrome.runtime.openOptionsPage());

let debounce: ReturnType<typeof setTimeout> | undefined;
q.addEventListener("input", () => {
  render();
  clearTimeout(debounce);
  debounce = setTimeout(load, 140);
});

q.addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") {
    e.preventDefault();
    main.querySelector<HTMLElement>(".row")?.focus();
  } else if (e.key === "Enter") {
    const first = main.querySelector<HTMLElement>(".row");
    if (first?.dataset.item) fill(first.dataset.item);
  }
});

main.addEventListener("keydown", (e) => {
  const rows = [...main.querySelectorAll<HTMLElement>(".row")];
  const i = rows.indexOf(document.activeElement as HTMLElement);
  if (e.key === "ArrowDown") {
    e.preventDefault();
    rows[Math.min(i + 1, rows.length - 1)]?.focus();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    if (i <= 0) q.focus();
    else rows[i - 1].focus();
  }
});

chrome.runtime.onMessage.addListener((msg) => {
  if (msg?.type === "state-changed") load();
});

render();
load().then(() => q.focus());
