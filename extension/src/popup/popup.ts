import { brandTile } from "../shared/brand";
import { esc, icons, initial, mark } from "../shared/icons";
import { lang, t, typeName } from "../shared/i18n";
import type { ConnState, Summary } from "../shared/types";

document.documentElement.lang = lang;
const params = new URLSearchParams(location.search);
const tabId = params.has("tab") ? Number(params.get("tab")) : undefined;

const $ = (id: string) => document.getElementById(id)!;
const main = $("main");
const detail = $("detail");
const foot = $("foot");
const pop = $("pop");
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
let selected: string | null = null;
let shown: Summary[] = [];
let matchIds = new Set<string>();
let flash = "";
let popFor: HTMLElement | null = null;

function glyph(i: Summary): string {
  if (i.type === "card") return icons.card;
  if (i.type === "identity" || i.type === "national_id") return icons.person;
  return esc(initial(i.title));
}

function siteOf(i: Summary): string {
  return (i.sites ?? [])[0] ?? "";
}

function hostOf(site: string): string {
  return site.replace(/^[a-z][a-z0-9+.-]*:\/\//i, "").replace(/^www\./, "").split(/[/?#]/)[0];
}

function row(i: Summary): string {
  const sub = i.username || typeName(i.type);
  const tile = brandTile(i.sites) ?? `<span class="tile">${glyph(i)}</span>`;
  const id = esc(i.id);
  const fill = matchIds.has(i.id) ? `<button class="pill" data-act="fill" data-id="${id}" tabindex="-1">${esc(t("fill"))}</button>` : "";
  const copy = i.username ? `<button class="ib" data-act="copy" data-id="${id}" tabindex="-1" title="${esc(t("copyUser"))}" aria-label="${esc(t("copyUser"))}">${icons.copy}</button>` : "";
  const more = `<button class="ib" data-act="more" data-id="${id}" tabindex="-1" title="${esc(t("more"))}" aria-label="${esc(t("more"))}" aria-haspopup="menu">${icons.more}</button>`;
  return `<div class="row${i.id === selected ? " sel" : ""}" data-item="${id}" role="option" tabindex="-1" aria-selected="${i.id === selected}">${tile}<span class="text"><span class="title">${esc(i.title)}</span><span class="sub">${esc(sub)}</span></span><span class="acts">${fill}${copy}${more}</span></div>`;
}

function section(title: string, list: Summary[]): string {
  if (!list.length) return "";
  return `<div class="label"><span>${esc(title)}</span><span class="n">${list.length}</span></div>${list.map(row).join("")}`;
}

function state(glyphHtml: string, title: string, hint = "", button = "", accent = false): string {
  return `<div class="state"><div class="glyph${accent ? " accent" : ""}">${glyphHtml}</div><h2>${esc(title)}</h2>${hint ? `<p>${esc(hint)}</p>` : ""}${button}</div>`;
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

function solo(html: string): void {
  document.body.classList.add("solo");
  shown = [];
  main.innerHTML = html;
  detail.innerHTML = "";
}

function render(): void {
  closePop();
  const v = view;
  renderFoot(v);
  if (!v) return solo(state(icons.power, t("connecting")));
  q.disabled = v.state !== "ready" || v.locked;
  if (v.state === "no-host") return solo(state(icons.plug, t("noHost"), t("noHostHint"), `<button class="btn quiet" data-act="retry">${esc(t("retry"))}</button>`));
  if (v.state === "denied") return solo(state(icons.plug, t("denied"), t("deniedHint")));
  if (v.state !== "ready") return solo(state(icons.power, t("closed"), "", `<button class="btn" data-act="retry">${esc(t("retry"))}</button>`, true));
  if (v.locked) return solo(state(icons.lockBig, t("locked"), "", `<button class="btn" data-act="unlock">${esc(t("unlock"))}</button>`, true));

  const query = q.value.trim();
  matchIds = new Set(v.matches.map((m) => m.id));
  const rest = v.items.filter((i) => !matchIds.has(i.id));
  const ql = query.toLowerCase();
  const matches = query ? v.matches.filter((m) => m.title.toLowerCase().includes(ql) || (m.username ?? "").toLowerCase().includes(ql) || (m.sites ?? []).some((s) => s.toLowerCase().includes(ql))) : v.matches;
  if (matches.length === 0 && rest.length === 0) {
    return solo(query ? state(icons.search.replace(/width="16" height="16"/, 'width="26" height="26"'), t("noResults")) : state(mark(28), t("empty")));
  }
  document.body.classList.remove("solo");
  shown = [...matches, ...rest];
  if (!shown.some((i) => i.id === selected)) selected = shown[0].id;
  main.innerHTML = section(t("thisSite"), matches) + section(query ? t("results") : t("allItems"), rest);
  renderDetail();
}

function current(): Summary | undefined {
  return shown.find((i) => i.id === selected);
}

function renderDetail(): void {
  const i = current();
  if (!i) {
    detail.innerHTML = "";
    return;
  }
  const site = siteOf(i);
  const isMatch = matchIds.has(i.id);
  const tile = brandTile(i.sites, "big") ?? `<span class="tile big">${glyph(i)}</span>`;
  const done = `<span class="fval done">${icons.check}${esc(t("copied"))}</span>`;
  const userRow = i.username
    ? `<button class="field" data-act="copy" data-id="${esc(i.id)}" title="${esc(t("copyUser"))}"><span class="flabel">${esc(t("username"))}</span>${flash === "user" ? done : `<span class="fval">${esc(i.username)}</span>`}</button>`
    : `<div class="field"><span class="flabel">${esc(t("kind"))}</span><span class="fval">${esc(typeName(i.type))}</span></div>`;
  const siteRow = site
    ? `<div class="box loose"><button class="field" data-act="open" data-id="${esc(i.id)}" title="${esc(t("openSite"))}"><span class="flabel">${esc(t("website"))}</span><span class="fval link">${esc(hostOf(site))}</span></button></div>`
    : "";
  detail.innerHTML = `<div class="dbar"><button class="btn${isMatch ? "" : " line"}" data-act="fill" data-id="${esc(i.id)}">${esc(t("fill"))}</button><button class="ib" data-act="more" data-id="${esc(i.id)}" title="${esc(t("more"))}" aria-label="${esc(t("more"))}" aria-haspopup="menu">${icons.more}</button></div><div class="dhead">${tile}<h1>${esc(i.title)}</h1></div><div class="box">${userRow}</div>${siteRow}`;
}

function select(id: string, focus = false): void {
  if (selected === id && !focus) return;
  selected = id;
  flash = "";
  for (const r of main.querySelectorAll<HTMLElement>(".row")) {
    const on = r.dataset.item === id;
    r.classList.toggle("sel", on);
    r.setAttribute("aria-selected", String(on));
    if (on && focus) {
      r.focus();
      r.scrollIntoView({ block: "nearest" });
    }
  }
  renderDetail();
}

let toastTimer: ReturnType<typeof setTimeout> | undefined;
function toast(text: string, ok = false): void {
  const el = $("toast");
  el.innerHTML = `${ok ? icons.check : ""}${esc(text)}`;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (el.hidden = true), 2200);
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
  locked: () => t("locked"),
};

async function fill(id: string): Promise<void> {
  const r = await chrome.runtime.sendMessage({ type: "popup-fill", item: id, tabId }).catch(() => null);
  if (r?.ok) {
    if (tabId === undefined) window.close();
    else toast(t("filled"), true);
    return;
  }
  if (r?.code === "locked") return load();
  toast((ERR[r?.code ?? ""] ?? (() => t("failed")))());
}

let flashTimer: ReturnType<typeof setTimeout> | undefined;
async function copyUser(id: string, inDetail: boolean): Promise<void> {
  const i = shown.find((x) => x.id === id);
  if (!i?.username) return;
  try {
    await navigator.clipboard.writeText(i.username);
  } catch {
    toast(t("failed"));
    return;
  }
  if (inDetail && id === selected) {
    flash = "user";
    renderDetail();
    clearTimeout(flashTimer);
    flashTimer = setTimeout(() => {
      flash = "";
      renderDetail();
    }, 1400);
  } else toast(t("copied"), true);
}

function openSite(id: string): void {
  const site = siteOf(shown.find((x) => x.id === id) ?? ({} as Summary));
  if (!site) return;
  const url = /^[a-z][a-z0-9+.-]*:\/\//i.test(site) ? site : `https://${site}`;
  chrome.tabs.create({ url });
  window.close();
}

function closePop(): void {
  pop.hidden = true;
  pop.innerHTML = "";
  popFor?.classList.remove("open");
  popFor = null;
}

function openPop(anchor: HTMLElement, id: string): void {
  if (popFor === anchor) return closePop();
  closePop();
  const i = shown.find((x) => x.id === id);
  if (!i) return;
  const entries: string[] = [`<button data-menu="fill" data-id="${esc(id)}" role="menuitem">${icons.key}${esc(t("fill"))}</button>`];
  if (i.username) entries.push(`<button data-menu="copy" data-id="${esc(id)}" role="menuitem">${icons.copy}${esc(t("copyUser"))}</button>`);
  if (siteOf(i)) entries.push(`<button data-menu="open" data-id="${esc(id)}" role="menuitem">${icons.external}${esc(t("openSite"))}</button>`);
  pop.innerHTML = entries.join("");
  pop.hidden = false;
  popFor = anchor;
  anchor.classList.add("open");
  const a = anchor.getBoundingClientRect();
  const m = pop.getBoundingClientRect();
  const left = Math.max(8, Math.min(a.right - m.width, innerWidth - m.width - 8));
  const top = a.bottom + 4 + m.height > innerHeight - 8 ? a.top - 4 - m.height : a.bottom + 4;
  pop.style.left = `${left}px`;
  pop.style.top = `${top}px`;
  pop.querySelector<HTMLElement>("button")?.focus();
}

async function act(el: HTMLElement, inDetail: boolean): Promise<void> {
  const id = el.dataset.id ?? "";
  switch (el.dataset.act) {
    case "fill":
      return fill(id);
    case "copy":
      return copyUser(id, inDetail);
    case "open":
      return openSite(id);
    case "more":
      return openPop(el, id);
    case "unlock":
      await chrome.runtime.sendMessage({ type: "unlock" });
      return;
    case "retry":
      view = null;
      render();
      await chrome.runtime.sendMessage({ type: "retry" });
      return load();
  }
}

main.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>("[data-act]");
  if (el) {
    const id = el.dataset.id;
    if (id && el.dataset.act !== "more") select(id);
    return void act(el, false);
  }
  const r = (e.target as Element).closest<HTMLElement>(".row");
  if (r?.dataset.item) select(r.dataset.item, true);
});

main.addEventListener("dblclick", (e) => {
  if ((e.target as Element).closest("[data-act]")) return;
  const r = (e.target as Element).closest<HTMLElement>(".row");
  if (r?.dataset.item) fill(r.dataset.item);
});

detail.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>("[data-act]");
  if (el) act(el, true);
});

pop.addEventListener("click", (e) => {
  const el = (e.target as Element).closest<HTMLElement>("[data-menu]");
  if (!el) return;
  const id = el.dataset.id ?? "";
  const what = el.dataset.menu;
  closePop();
  if (what === "fill") fill(id);
  else if (what === "copy") copyUser(id, false);
  else if (what === "open") openSite(id);
});

pop.addEventListener("keydown", (e) => {
  const items = [...pop.querySelectorAll<HTMLElement>("button")];
  const i = items.indexOf(document.activeElement as HTMLElement);
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    const n = e.key === "ArrowDown" ? (i + 1) % items.length : (i - 1 + items.length) % items.length;
    items[n]?.focus();
  } else if (e.key === "Escape") {
    e.preventDefault();
    e.stopPropagation();
    const back = popFor;
    closePop();
    back?.focus();
  }
});

document.addEventListener("mousedown", (e) => {
  if (!pop.hidden && !pop.contains(e.target as Node) && !(popFor && popFor.contains(e.target as Node))) closePop();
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
    const first = main.querySelector<HTMLElement>(".row");
    if (first?.dataset.item) select(first.dataset.item, true);
  } else if (e.key === "Enter") {
    const id = selected ?? main.querySelector<HTMLElement>(".row")?.dataset.item;
    if (id) fill(id);
  }
});

main.addEventListener("keydown", (e) => {
  const rows = [...main.querySelectorAll<HTMLElement>(".row")];
  const i = rows.findIndex((r) => r.dataset.item === selected);
  if (e.key === "ArrowDown") {
    e.preventDefault();
    const r = rows[Math.min(i + 1, rows.length - 1)];
    if (r?.dataset.item) select(r.dataset.item, true);
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    if (i <= 0) q.focus();
    else if (rows[i - 1].dataset.item) select(rows[i - 1].dataset.item!, true);
  } else if (e.key === "Enter" && selected && (e.target as Element).classList.contains("row")) {
    e.preventDefault();
    fill(selected);
  }
});

chrome.runtime.onMessage.addListener((msg) => {
  if (msg?.type === "state-changed") load();
});

render();
load().then(() => q.focus());
