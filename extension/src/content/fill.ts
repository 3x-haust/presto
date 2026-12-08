import type { Control, Field, FieldKind, Form } from "./detect";

export interface Payload {
  fields?: Record<string, string>;
  designations?: Record<string, string>;
  totp?: string | null;
}

export interface Values {
  get(d: string): string | undefined;
  totp?: string;
  password?: string;
  generated?: string;
}

export function valuesOf(p: Payload): Values {
  const map = new Map<string, string>();
  for (const [label, d] of Object.entries(p.designations ?? {})) {
    const v = p.fields?.[label];
    if (v && !map.has(d)) map.set(d, v);
  }
  return { get: (d) => map.get(d), totp: p.totp ?? undefined };
}

function setNative(el: Control, value: string): void {
  const proto = el instanceof HTMLSelectElement ? HTMLSelectElement.prototype : HTMLInputElement.prototype;
  const setter = Object.getOwnPropertyDescriptor(proto, "value")?.set;
  if (setter) setter.call(el, value);
  else el.value = value;
}

export function typeInto(el: Control, value: string): void {
  if (el.ownerDocument.activeElement !== el) el.focus({ preventScroll: true });
  if (el instanceof HTMLSelectElement) {
    setNative(el, value);
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.dispatchEvent(new Event("change", { bubbles: true }));
    return;
  }
  const last = value.slice(-1);
  el.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, key: last }));
  setNative(el, "");
  el.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "deleteContentBackward" }));
  el.dispatchEvent(new InputEvent("beforeinput", { bubbles: true, cancelable: true, inputType: "insertText", data: value }));
  setNative(el, value);
  el.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: value }));
  el.dispatchEvent(new KeyboardEvent("keyup", { bubbles: true, key: last }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
}

function digits(s: string): string {
  return s.replace(/\D/g, "");
}

function parseExp(v: string): { m: string; y: string } | null {
  const t = v.trim();
  let m: RegExpMatchArray | null;
  if ((m = t.match(/^(\d{4})-(\d{1,2})/))) return { m: m[2].padStart(2, "0"), y: m[1] };
  if ((m = t.match(/^(\d{1,2})\s*[/\-.]\s*(\d{2,4})$/))) {
    const y = m[2].length === 2 ? `20${m[2]}` : m[2];
    return { m: m[1].padStart(2, "0"), y };
  }
  if ((m = t.match(/^(\d{2})(\d{2})$/))) return { m: m[1], y: `20${m[2]}` };
  return null;
}

function parseDate(v: string): { y: string; m: string; d: string } | null {
  const t = v.trim();
  let m: RegExpMatchArray | null;
  if ((m = t.match(/^(\d{4})\D+(\d{1,2})\D+(\d{1,2})/))) return { y: m[1], m: m[2].padStart(2, "0"), d: m[3].padStart(2, "0") };
  if ((m = t.match(/^(\d{4})(\d{2})(\d{2})$/))) return { y: m[1], m: m[2], d: m[3] };
  if ((m = t.match(/^(\d{1,2})\D+(\d{1,2})\D+(\d{4})$/))) return { y: m[3], m: m[1].padStart(2, "0"), d: m[2].padStart(2, "0") };
  return null;
}

function pickOption(el: HTMLSelectElement, want: string[]): string | null {
  const opts = [...el.options];
  for (const w of want) {
    const lw = w.toLowerCase();
    const hit = opts.find((o) => o.value.toLowerCase() === lw) ?? opts.find((o) => o.text.trim().toLowerCase() === lw);
    if (hit) return hit.value;
  }
  for (const w of want) {
    const n = Number(w);
    if (!Number.isFinite(n)) continue;
    const hit = opts.find((o) => o.value !== "" && Number(digits(o.value)) === n) ?? opts.find((o) => Number(digits(o.text)) === n && digits(o.text) !== "");
    if (hit) return hit.value;
  }
  return null;
}

function splitName(full: string): { given: string; family: string } {
  const t = full.trim();
  if (/\s/.test(t)) {
    const i = t.lastIndexOf(" ");
    if (/^[\p{Script=Hangul}\s]+$/u.test(t)) return { family: t.slice(0, t.indexOf(" ")), given: t.slice(t.indexOf(" ") + 1) };
    return { given: t.slice(0, i), family: t.slice(i + 1) };
  }
  if (/^\p{Script=Hangul}{2,}$/u.test(t)) return { family: t[0], given: t.slice(1) };
  return { given: t, family: "" };
}

function valueFor(field: Field, form: Form, v: Values): string | undefined {
  const el = field.el;
  const k: FieldKind = field.kind;
  const ml = el instanceof HTMLInputElement && el.maxLength > 0 ? el.maxLength : 0;
  const login = ["login", "login-username", "login-password", "change-password", "other", "otp"].includes(form.kind);
  switch (k) {
    case "username": {
      const u = v.get("username") ?? v.get("email");
      return login || u ? u : undefined;
    }
    case "email": {
      const e = v.get("email");
      if (e) return e;
      const u = v.get("username");
      return u && u.includes("@") ? u : undefined;
    }
    case "password":
      if (v.generated && form.kind !== "login" && form.kind !== "login-password") return undefined;
      return form.kind === "signup" ? undefined : v.get("password");
    case "new-password":
      return v.generated;
    case "otp":
      return v.totp ?? v.get("one-time-code");
    case "cc-name":
      return v.get("cc-name");
    case "cc-number":
      return v.get("cc-number") ? (ml && ml < 19 ? digits(v.get("cc-number")!) : v.get("cc-number")) : undefined;
    case "cc-csc":
      return v.get("cc-csc");
    case "cc-exp": {
      const e = v.get("cc-exp");
      const p = e ? parseExp(e) : null;
      if (!e || !p) return e;
      if (el instanceof HTMLInputElement && el.type === "month") return `${p.y}-${p.m}`;
      const ph = (el.getAttribute("placeholder") ?? "").toLowerCase();
      if (ml === 4) return `${p.m}${p.y.slice(2)}`;
      if (ml >= 7 || /yyyy/.test(ph)) return `${p.m}/${p.y}`;
      return `${p.m}/${p.y.slice(2)}`;
    }
    case "cc-exp-month": {
      const p = parseExp(v.get("cc-exp") ?? "");
      return p ? p.m : undefined;
    }
    case "cc-exp-year": {
      const p = parseExp(v.get("cc-exp") ?? "");
      if (!p) return undefined;
      return ml === 2 ? p.y.slice(2) : p.y;
    }
    case "name":
      return v.get("name") ?? v.get("cc-name");
    case "given-name": {
      const n = v.get("name");
      return n ? splitName(n).given : undefined;
    }
    case "family-name": {
      const n = v.get("name");
      return n ? splitName(n).family : undefined;
    }
    case "tel":
      return v.get("tel");
    case "street-address":
      return v.get("street-address");
    case "postal-code":
      return v.get("postal-code");
    case "bday": {
      const b = v.get("bday");
      const p = b ? parseDate(b) : null;
      if (p && el instanceof HTMLInputElement && el.type === "date") return `${p.y}-${p.m}-${p.d}`;
      if (p && ml === 8) return `${p.y}${p.m}${p.d}`;
      if (p && ml === 6) return `${p.y.slice(2)}${p.m}${p.d}`;
      return b;
    }
    case "bday-year":
      return parseDate(v.get("bday") ?? "")?.y;
    case "bday-month":
      return parseDate(v.get("bday") ?? "")?.m;
    case "bday-day":
      return parseDate(v.get("bday") ?? "")?.d;
    case "kr-rrn": {
      const r = v.get("kr-rrn");
      if (!r) return undefined;
      const d = digits(r);
      return ml === 13 ? d : `${d.slice(0, 6)}-${d.slice(6)}`;
    }
    case "kr-rrn-1": {
      const r = v.get("kr-rrn");
      return r ? digits(r).slice(0, 6) : undefined;
    }
    case "kr-rrn-2": {
      const r = v.get("kr-rrn");
      return r ? digits(r).slice(6, 13) : undefined;
    }
  }
  return undefined;
}

export function fillForm(form: Form, v: Values): number {
  let n = 0;
  const otps = form.fields.filter((f) => f.kind === "otp");
  const splitOtp = otps.length >= 4 && otps.every((f) => f.el instanceof HTMLInputElement && f.el.maxLength === 1);
  const code = v.totp ?? v.get("one-time-code");
  for (const f of form.fields) {
    if (splitOtp && f.kind === "otp") continue;
    const value = valueFor(f, form, v);
    if (value === undefined || value === "") continue;
    if (f.el instanceof HTMLSelectElement) {
      const opt = pickOption(f.el, [value, String(Number(value))]);
      if (opt === null) continue;
      typeInto(f.el, opt);
    } else {
      typeInto(f.el, value);
    }
    n++;
  }
  if (splitOtp && code) {
    otps.forEach((f, i) => {
      if (code[i] !== undefined) {
        typeInto(f.el, code[i]);
        n++;
      }
    });
  }
  return n;
}

export function fits(form: Form, v: Values): boolean {
  const hasLogin = !!(v.get("password") || v.get("username") || v.get("email"));
  const hasCard = !!v.get("cc-number");
  const hasIdent = !!(v.get("name") || v.get("kr-rrn") || v.get("tel") || v.get("street-address"));
  switch (form.kind) {
    case "login":
    case "login-username":
    case "login-password":
      return hasLogin && !hasCard;
    case "change-password":
      return !!v.get("password");
    case "otp":
      return !!(v.totp ?? v.get("one-time-code"));
    case "card":
      return hasCard;
    case "identity":
      return hasIdent || (!hasLogin && !hasCard);
    case "signup":
      return !!v.generated;
    default:
      return false;
  }
}
