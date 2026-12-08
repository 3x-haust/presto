import { esc, mark } from "../shared/icons";
import { lang, t } from "../shared/i18n";
import { loadSettings, saveSettings, type Settings } from "../shared/settings";
import { normalizeDomain } from "../shared/site";

document.documentElement.lang = lang;
document.title = t("settingsTitle");
const app = document.getElementById("app")!;
let s: Settings;
let error = "";
let access = true;
let conn: { state: string; locked: boolean } | null = null;

function toggle(key: keyof Settings, title: string, hint: string): string {
  return `<div class="item"><div class="text"><div class="title">${esc(title)}</div><div class="hint">${esc(hint)}</div></div><label class="switch"><input type="checkbox" data-key="${key}" ${s[key] ? "checked" : ""} aria-label="${esc(title)}"><span></span></label></div>`;
}

function connText(): string {
  if (!conn) return t("connecting");
  if (conn.state === "ready") return conn.locked ? t("statusLocked") : t("statusReady");
  if (conn.state === "no-host") return t("noHost");
  if (conn.state === "denied") return t("denied");
  return t("statusClosed");
}

function render(): void {
  const dot = conn?.state === "ready" ? (conn.locked ? "warn" : "ok") : "";
  const domains = s.excluded.length
    ? `<div class="domains">${s.excluded.map((d) => `<div class="domain"><span class="dot"></span><span class="name">${esc(d)}</span><button data-remove="${esc(d)}">${esc(t("remove"))}</button></div>`).join("")}</div>`
    : `<div class="none">${esc(t("noExcluded"))}</div>`;
  app.innerHTML = `
    <h1>${mark(26)}${esc(t("settingsTitle"))}</h1>
    ${access ? "" : `<div class="group"><div class="item"><div class="text"><div class="title">${esc(t("siteAccess"))}</div><div class="hint">${esc(t("siteAccessHint"))}</div></div><button class="btn" data-act="access">${esc(t("allow"))}</button></div></div>`}
    <div class="group">
      ${toggle("autofill", t("autofill"), t("autofillHint"))}
      <div class="item"><div class="text"><div class="title">${esc(t("inlineMenu"))}</div><div class="hint">${esc(t("inlineMenuHint"))}</div></div>
        <div class="seg" role="radiogroup"><button data-menu="focus" class="${s.inlineMenu === "focus" ? "on" : ""}">${esc(t("onFocus"))}</button><button data-menu="off" class="${s.inlineMenu === "off" ? "on" : ""}">${esc(t("off"))}</button></div></div>
      ${toggle("savePrompt", t("savePrompt"), t("savePromptHint"))}
      ${toggle("passkeys", t("passkeysSetting"), t("passkeysHint"))}
      ${toggle("allowInsecure", t("insecureSites"), t("insecureSitesHint"))}
    </div>
    <div class="group">
      <div class="item"><div class="text"><div class="title">${esc(t("excludedSites"))}</div><div class="hint">${esc(t("excludedSitesHint"))}</div></div></div>
      <form class="add" id="add"><input id="domain" placeholder="example.com" autocomplete="off" spellcheck="false"><button class="btn quiet" type="submit">${esc(t("add"))}</button></form>
      ${error ? `<div class="err">${esc(error)}</div>` : ""}
      ${domains}
    </div>
    <div class="group"><div class="item"><div class="text"><div class="title">${esc(t("connection"))}</div></div><div class="status"><span class="dot ${dot}"></span>${esc(connText())}</div></div></div>
    <div class="about">${esc(t("about"))}</div>`;
}

async function update(patch: Partial<Settings>): Promise<void> {
  s = { ...s, ...patch };
  await saveSettings(s);
  render();
}

app.addEventListener("change", (e) => {
  const el = e.target as HTMLInputElement;
  if (el.dataset.key) update({ [el.dataset.key]: el.checked } as Partial<Settings>);
});

app.addEventListener("click", async (e) => {
  const el = (e.target as Element).closest<HTMLElement>("[data-menu],[data-remove],[data-act]");
  if (!el) return;
  if (el.dataset.menu) update({ inlineMenu: el.dataset.menu as Settings["inlineMenu"] });
  if (el.dataset.remove) update({ excluded: s.excluded.filter((d) => d !== el.dataset.remove) });
  if (el.dataset.act === "access") {
    access = await chrome.permissions.request({ origins: ["<all_urls>"] }).catch(() => false);
    render();
  }
});

app.addEventListener("submit", (e) => {
  e.preventDefault();
  const input = document.getElementById("domain") as HTMLInputElement;
  const d = normalizeDomain(input.value);
  if (!d) {
    error = t("invalidDomain");
    render();
    (document.getElementById("domain") as HTMLInputElement).value = input.value;
    return;
  }
  error = "";
  update({ excluded: [...new Set([...s.excluded, d])].sort() });
});

chrome.runtime.onMessage.addListener((msg) => {
  if (msg?.type === "state-changed") {
    conn = { state: msg.state, locked: msg.locked };
    render();
  }
});

(async () => {
  s = await loadSettings();
  access = await chrome.permissions.contains({ origins: ["<all_urls>"] }).catch(() => true);
  render();
  conn = await chrome.runtime.sendMessage({ type: "state" }).catch(() => null);
  render();
})();
