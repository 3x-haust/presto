import { formOf, isVisible, menuKind, scan, type Control, type Form, type MenuKind } from "./detect";
import { fillForm, fits, valuesOf, type Payload, type Values } from "./fill";
import { Overlay } from "./overlay";
import { currentConditional, deliverConditional, startPasskeys } from "./passkeys";
import { defaults, loadSettings, onSettings, pageBlock, type Settings } from "../shared/settings";
import { sameSite } from "../shared/site";

let settings: Settings = defaults;
loadSettings().then((s) => (settings = s));
onSettings((s) => {
  settings = s;
  if (!inlineOn()) overlay?.detach();
});

const send = (msg: Record<string, unknown>): Promise<any> =>
  chrome.runtime.sendMessage(msg).catch(() => undefined);

function active(): boolean {
  return settings.autofill && pageBlock(location.href, settings) === null;
}

function inlineOn(): boolean {
  return active() && settings.inlineMenu === "focus";
}

let overlay: Overlay | null = null;
let menuKindNow: MenuKind | null = null;
const cards = new Map<string, string>();

function ui(): Overlay {
  if (!overlay) overlay = new Overlay(() => toggleMenu());
  return overlay;
}

function isControl(el: unknown): el is Control {
  return el instanceof HTMLInputElement || el instanceof HTMLSelectElement;
}

function deepActive(): Element | null {
  let a: Element | null = document.activeElement;
  while (a?.shadowRoot?.activeElement) a = a.shadowRoot.activeElement;
  return a;
}

function openMenu(field: Control, kind: MenuKind): void {
  const o = ui();
  const token = o.menu.open();
  menuKindNow = kind;
  o.layout();
  const c = currentConditional();
  send({
    type: "menu-open",
    token,
    mode: kind,
    passkey: kind === "login" && c ? { rpId: c.rpId, allow: c.allow, hash: c.hash } : undefined,
  });
}

function closeMenu(): void {
  if (!overlay?.menu.isOpen()) return;
  const token = overlay.menu.token;
  overlay.menu.close();
  send({ type: "menu-closed", token });
}

function toggleMenu(): void {
  const o = ui();
  if (o.menu.isOpen()) return closeMenu();
  const f = o.field;
  if (!f) return;
  const hit = formOf(f);
  const kind = hit ? menuKind(hit.form, hit.field) : null;
  if (kind) openMenu(f, kind);
}

let filling = false;

function quiet<T>(fn: () => T): T {
  filling = true;
  try {
    return fn();
  } finally {
    filling = false;
  }
}

function onFocus(el: Control): void {
  if (!inlineOn() || filling) return;
  const o = ui();
  if (o.field === el && (o.menu.isOpen() || o.icon.classList.contains("on"))) return;
  const hit = formOf(el);
  const kind = hit ? menuKind(hit.form, hit.field) : null;
  if (!hit || !kind) {
    if (o.field) {
      closeMenu();
      o.detach();
    }
    return;
  }
  closeMenu();
  o.attach(el);
  openMenu(el, kind);
}

document.addEventListener(
  "focusin",
  (e) => {
    const el = e.composedPath()[0];
    if (overlay?.owns(e.target)) return;
    if (isControl(el)) onFocus(el);
  },
  true,
);

document.addEventListener(
  "focusout",
  () => {
    setTimeout(() => {
      if (!overlay?.field) return;
      const a = deepActive();
      if (a === overlay.field || overlay.owns(document.activeElement)) return;
      closeMenu();
      overlay.detach();
    }, 120);
  },
  true,
);

document.addEventListener(
  "pointerdown",
  (e) => {
    if (!overlay?.field) return;
    const t = e.composedPath()[0];
    if (t === overlay.field || overlay.owns(e.target)) return;
    closeMenu();
  },
  true,
);

document.addEventListener(
  "keydown",
  (e) => {
    if (!overlay?.field || e.composedPath()[0] !== overlay.field) return;
    if (e.key === "Escape" && overlay.menu.isOpen()) {
      e.stopPropagation();
      closeMenu();
    } else if (e.key === "ArrowDown" && overlay.menu.isOpen()) {
      e.preventDefault();
      overlay.menu.frame.focus();
      send({ type: "menu-focus", token: overlay.menu.token });
    }
  },
  true,
);

document.addEventListener(
  "input",
  (e) => {
    if (e.isTrusted && overlay?.field && e.composedPath()[0] === overlay.field && menuKindNow !== "new-password") closeMenu();
  },
  true,
);

function fillHere(values: Values, token?: string): number {
  const forms = scan();
  let n = 0;
  const o = overlay;
  if (token && o?.field && o.menu.token === token) {
    const hit = formOf(o.field, forms);
    if (hit) n += fillForm(hit.form, values);
    if (values.totp && !hit?.form.fields.some((f) => f.kind === "otp")) {
      for (const f of forms) if (f !== hit?.form && f.fields.some((x) => x.kind === "otp")) n += fillForm({ ...f, kind: "otp", fields: f.fields.filter((x) => x.kind === "otp") }, values);
    }
    const field = o.field;
    closeMenu();
    field.focus({ preventScroll: true });
    return n;
  }
  const chosen: Form[] = forms.filter((f) => fits(f, values));
  for (const f of chosen) n += fillForm(f, values);
  if (values.totp) {
    for (const f of forms) {
      if (chosen.includes(f)) continue;
      const otp = f.fields.filter((x) => x.kind === "otp");
      if (otp.length) n += fillForm({ ...f, kind: "otp", fields: otp }, values);
    }
  }
  return n;
}

chrome.runtime.onMessage.addListener((msg, _sender, reply) => {
  switch (msg?.type) {
    case "fill": {
      if (!sameSite(location.href, msg.url)) {
        reply({ filled: 0, refused: true });
        return;
      }
      let payload: Payload | null = msg.payload;
      const n = quiet(() => fillHere(valuesOf(payload!), msg.token));
      payload = null;
      msg.payload = null;
      reply({ filled: n });
      return;
    }
    case "generated": {
      if (!sameSite(location.href, msg.url)) {
        reply({ filled: 0, refused: true });
        return;
      }
      const values: Values = { get: () => undefined, generated: msg.password };
      msg.password = null;
      const o = overlay;
      let n = 0;
      if (o?.field && o.menu.token === msg.token) {
        const field = o.field;
        quiet(() => {
          const hit = formOf(field);
          if (hit) n = fillForm(hit.form, values);
          closeMenu();
          field.focus({ preventScroll: true });
        });
      }
      values.generated = undefined;
      reply({ filled: n });
      return;
    }
    case "menu-size": {
      const o = overlay;
      if (!o) return;
      if (o.menu.token === msg.token) {
        o.menu.resize(msg.height);
        o.layout();
      } else if (o.card.token === msg.token) {
        o.card.resize(msg.height);
        o.layout();
      }
      return;
    }
    case "menu-close": {
      if (overlay && overlay.menu.token === msg.token) {
        const f = overlay.field;
        closeMenu();
        quiet(() => f?.focus({ preventScroll: true }));
      }
      return;
    }
    case "passkey-conditional": {
      deliverConditional(msg);
      if (overlay?.menu.token === msg.token) closeMenu();
      return;
    }
    case "state-changed": {
      return;
    }
  }
});

startPasskeys({
  allowed: () => settings.passkeys !== false && active(),
  send,
  async openCard(mode, ask, reqId) {
    const o = ui();
    o.mount();
    if (o.card.isOpen()) send({ type: "menu-cancel", token: o.card.token });
    const token = o.card.open();
    cards.set(reqId, token);
    o.layout();
    const r = await send({ type: "passkey-wait", token, mode, ask });
    if (o.card.token === token) o.card.close();
    cards.delete(reqId);
    return r;
  },
  cancelCard(reqId) {
    const token = cards.get(reqId);
    if (!token) return;
    cards.delete(reqId);
    send({ type: "menu-cancel", token });
    if (overlay?.card.token === token) overlay.card.close();
  },
});

let lastSent = { pw: "", at: 0 };

function submitLike(el: Element): boolean {
  if (el instanceof HTMLButtonElement) return el.type !== "reset" && el.type !== "button" ? true : /log|sign|join|regist|next|continue|submit|save|change|update|로그인|가입|다음|계속|확인|변경|저장|등록/i.test(el.textContent ?? "");
  if (el instanceof HTMLInputElement) return el.type === "submit" || (el.type === "button" && /log|sign|로그인|가입|확인|다음/i.test(el.value));
  return /log.?in|sign.?(in|up)|join|next|continue|로그인|가입|다음|계속/i.test(el.textContent ?? "") && (el.textContent ?? "").length < 40;
}

function onSubmitLike(target: Element): void {
  if (!active() || !settings.savePrompt) return;
  const forms = scan();
  const inside = forms.filter((f) => f.root.contains(target) || target.contains(f.root));
  const pool = inside.length ? inside : forms;
  const form =
    pool.find((f) => ["login", "signup", "change-password", "login-password"].includes(f.kind) && f.fields.some((x) => (x.kind === "password" || x.kind === "new-password") && x.el.value)) ??
    pool.find((f) => f.kind === "login-username");
  if (!form) return;
  const val = (k: string) => form.fields.find((f) => f.kind === k && f.el.value)?.el;
  const userEl = val("username") ?? val("email");
  const username = userEl?.value.trim() ?? "";
  if (form.kind === "login-username") {
    if (username) send({ type: "username-seen", username });
    return;
  }
  const pwEl = form.kind === "signup" || form.kind === "change-password" ? (val("new-password") ?? val("password")) : val("password");
  if (!pwEl) return;
  const password = pwEl.value;
  if (!password || (lastSent.pw === password && Date.now() - lastSent.at < 3000)) return;
  lastSent = { pw: password, at: Date.now() };
  send({ type: "save-pending", username, password });
  const href = location.href;
  let tries = 0;
  const check = () => {
    tries++;
    if (location.href !== href || !pwEl.isConnected || !isVisible(pwEl) || pwEl.value !== password) {
      send({ type: "save-confirm" });
      return;
    }
    if (tries < 4) setTimeout(check, tries * 900);
    else send({ type: "save-cancel" });
  };
  setTimeout(check, 700);
}

document.addEventListener("submit", (e) => onSubmitLike(e.target as Element), true);
document.addEventListener(
  "click",
  (e) => {
    const t = e.composedPath()[0];
    if (!(t instanceof Element)) return;
    const b = t.closest('button, input[type="submit"], input[type="button"], [role="button"]');
    if (b && !(b instanceof HTMLButtonElement && b.form && b.type === "submit") && submitLike(b)) onSubmitLike(b);
  },
  true,
);
document.addEventListener(
  "keydown",
  (e) => {
    const t = e.composedPath()[0];
    if (e.key === "Enter" && t instanceof HTMLInputElement && !t.form) onSubmitLike(t);
  },
  true,
);
