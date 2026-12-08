export type FieldKind =
  | "username"
  | "email"
  | "password"
  | "new-password"
  | "otp"
  | "cc-name"
  | "cc-number"
  | "cc-exp"
  | "cc-exp-month"
  | "cc-exp-year"
  | "cc-csc"
  | "name"
  | "given-name"
  | "family-name"
  | "tel"
  | "street-address"
  | "address-line2"
  | "postal-code"
  | "city"
  | "bday"
  | "bday-year"
  | "bday-month"
  | "bday-day"
  | "kr-rrn"
  | "kr-rrn-1"
  | "kr-rrn-2";

export type FormKind =
  | "login"
  | "login-username"
  | "login-password"
  | "signup"
  | "change-password"
  | "otp"
  | "card"
  | "identity"
  | "other";

export type Control = HTMLInputElement | HTMLSelectElement;

export interface Field {
  el: Control;
  kind: FieldKind;
}

export interface Form {
  root: Element;
  kind: FormKind;
  fields: Field[];
}

export type MenuKind = "login" | "new-password" | "otp" | "card" | "identity";

const TEXTISH = new Set(["", "text", "email", "tel", "password", "number", "url", "date", "month"]);

const RE = {
  rrn: /주민\s?(등록)?\s?번호|주민등록|resident.?reg|\brrn\b|rrn[12_-]|jumin|ssn|juminno|regno|reg_no|socialno/,
  rrnBack: /뒷\s?자리|뒤\s?자리|back|2$|_2|-2|second/,
  otp: /인증\s?번호|인증\s?코드|일회용|보안\s?코드\s?입력|one.?time|\botp\b|otp|totp|verification.?code|verify.?code|2fa|two.?factor|mfa|auth.?code|sms.?code|security.?code|확인\s?코드/,
  ccNumber: /card.?num|cardnumber|cc.?num|ccnumber|카드\s?번호|credit.?card|card.?no\b|cardno|pan\b/,
  ccName: /card.?holder|cardholder|name.?on.?card|cc.?name|holder.?name|카드\s?(소유자|명의|주인)|소유자\s?(이름|명)/,
  ccExpMonth: /exp.*(month|mm\b)|(month|mm).*exp|cc.?month|card.?month|유효.*월|만료.*월/,
  ccExpYear: /exp.*(year|yy)|(year|yy).*exp|cc.?year|card.?year|유효.*(년|연)|만료.*(년|연)/,
  ccExp: /expir|exp.?date|\bexp\b|cc.?exp|mm\s?\/\s?yy|유효\s?기간|만료/,
  ccCsc: /\bcvc|cvv|\bcsc\b|cvc2|cvv2|card.?code|card.?verif|security.?code|보안\s?코드|카드\s?인증/,
  email: /e-?mail|이메일|메일\s?주소/,
  username: /user.?name|user.?id|userid|login.?id|loginid|log.?in|account.?(id|name)|아이디|계정|사용자\s?(이름|명)|^id$|^uid$|mb_?id|member.?id|^user$|signin/,
  password: /password|passwd|pass.?word|\bpwd\b|비밀\s?번호|패스\s?워드|암호/,
  confirm: /confirm|again|repeat|retype|re-?enter|verify|확인|재입력|다시|한\s?번\s?더/,
  newPw: /new|create|choose|set.?password|새\s?비밀|신규|변경할|바꿀|만들/,
  currentPw: /current|old|existing|현재|기존|이전/,
  tel: /phone|mobile|\btel\b|tel[_-]|cell|휴대\s?폰|핸드\s?폰|전화|연락처|휴대전화/,
  givenName: /first.?name|given.?name|(^|[^a-z])fname|forename/,
  familyName: /last.?name|family.?name|surname|(^|[^a-z])lname|^성$/,
  name: /full.?name|^name$|your.?name|user.?name.?real|real.?name|이름|성명|성함|받는\s?분|recipient/,
  addressLine2: /address.?2|addr.?2|address.?line.?2|상세\s?주소|나머지\s?주소|detail.?addr|apt|suite/,
  address: /address|addr|street|주소|도로명|지번/,
  postal: /zip|postal|post.?code|postcode|우편\s?번호/,
  city: /\bcity\b|town|시\s?\/?\s?군|도시/,
  bdayYear: /birth.*(year|yy)|bday.?y|dob.?y|출생\s?(년|연)도|생년$/,
  bdayMonth: /birth.*month|bday.?m|dob.?m|생월|출생\s?월/,
  bdayDay: /birth.*day\b|bday.?d|dob.?d|생일\s?일|출생\s?일$/,
  bday: /birth|bday|\bdob\b|생년월일|생일/,
  signup: /sign.?up|register|registration|create.?(an.?)?account|join|가입|회원\s?가입|계정\s?만들기|등록/,
  login: /log.?in|sign.?in|로그인|next|continue|다음|계속/,
  search: /search|query|^q$|검색/,
};

export function isVisible(el: Element): boolean {
  const h = el as HTMLElement;
  if (!h.isConnected) return false;
  const rect = h.getBoundingClientRect();
  if (rect.width < 2 || rect.height < 2) return false;
  const style = getComputedStyle(h);
  if (style.visibility === "hidden" || style.display === "none" || Number(style.opacity) < 0.05) return false;
  return true;
}

function labelText(el: Control): string {
  const parts: string[] = [];
  const doc = el.ownerDocument;
  if (el.id) {
    try {
      doc.querySelectorAll(`label[for="${CSS.escape(el.id)}"]`).forEach((l) => parts.push(l.textContent ?? ""));
    } catch {}
  }
  const wrap = el.closest("label");
  if (wrap) parts.push(wrap.textContent ?? "");
  const by = el.getAttribute("aria-labelledby");
  if (by) {
    for (const id of by.split(/\s+/)) {
      parts.push(doc.getElementById(id)?.textContent ?? "");
    }
  }
  if (!parts.join("").trim()) {
    let prev = el.previousElementSibling;
    for (let i = 0; prev && i < 2; i++, prev = prev.previousElementSibling) {
      if (prev.matches("input,select,textarea,button")) break;
      const text = prev.textContent?.trim() ?? "";
      if (text && text.length < 40) {
        parts.push(text);
        break;
      }
    }
    if (!parts.join("").trim()) {
      const cell = el.closest("td,dd,li,div");
      const prevCell = cell?.previousElementSibling;
      if (prevCell && !prevCell.querySelector("input,select") && (prevCell.textContent ?? "").trim().length < 40) {
        parts.push(prevCell.textContent ?? "");
      }
    }
  }
  return parts.join(" ").replace(/\s+/g, " ").trim().toLowerCase();
}

function attrText(el: Control): string {
  return [
    el.getAttribute("name"),
    el.id,
    el.getAttribute("placeholder"),
    el.getAttribute("aria-label"),
    el.getAttribute("title"),
    el.getAttribute("data-testid"),
  ]
    .filter(Boolean)
    .join(" ")
    .toLowerCase();
}

function autocompleteKind(el: Control): FieldKind | "skip" | null {
  const ac = (el.getAttribute("autocomplete") ?? "").toLowerCase().trim();
  if (!ac || ac === "on" || ac === "off" || ac === "false") return null;
  const tokens = ac.split(/\s+/).filter((x) => x !== "webauthn");
  const last = tokens[tokens.length - 1] ?? "";
  const map: Record<string, FieldKind> = {
    username: "username",
    email: "email",
    "current-password": "password",
    "new-password": "new-password",
    "one-time-code": "otp",
    "cc-name": "cc-name",
    "cc-number": "cc-number",
    "cc-exp": "cc-exp",
    "cc-exp-month": "cc-exp-month",
    "cc-exp-year": "cc-exp-year",
    "cc-csc": "cc-csc",
    name: "name",
    "given-name": "given-name",
    "family-name": "family-name",
    tel: "tel",
    "tel-national": "tel",
    "street-address": "street-address",
    "address-line1": "street-address",
    "address-line2": "address-line2",
    "postal-code": "postal-code",
    "address-level2": "city",
    bday: "bday",
    "bday-year": "bday-year",
    "bday-month": "bday-month",
    "bday-day": "bday-day",
  };
  if (last in map) return map[last];
  if (["search", "cc-type", "country", "country-name", "organization", "nickname"].includes(last)) return "skip";
  return null;
}

function guess(el: Control, label: string, attrs: string, cardContext: boolean): FieldKind | null {
  const both = `${label} ${attrs}`;
  const type = el instanceof HTMLInputElement ? el.type.toLowerCase() : "select";
  if (RE.rrn.test(both)) return "kr-rrn";
  if (type === "password") {
    if (cardContext && RE.ccCsc.test(both)) return "cc-csc";
    if (RE.otp.test(both) && !RE.password.test(both)) return "otp";
    return "password";
  }
  if (cardContext || RE.ccNumber.test(both)) {
    if (RE.ccNumber.test(both)) return "cc-number";
    if (RE.ccName.test(both)) return "cc-name";
    if (RE.ccExpMonth.test(both)) return "cc-exp-month";
    if (RE.ccExpYear.test(both)) return "cc-exp-year";
    if (RE.ccExp.test(both)) return "cc-exp";
    if (RE.ccCsc.test(both)) return "cc-csc";
  }
  if (RE.otp.test(both) && !RE.ccCsc.test(both.replace(/security.?code/, ""))) return "otp";
  if (type === "email" || RE.email.test(both)) return "email";
  if (RE.bdayYear.test(both)) return "bday-year";
  if (RE.bdayMonth.test(both)) return "bday-month";
  if (RE.bdayDay.test(both)) return "bday-day";
  if (RE.bday.test(both) || type === "date") return RE.bday.test(both) ? "bday" : null;
  if (RE.username.test(attrs) || RE.username.test(label)) return "username";
  if (type === "tel" || RE.tel.test(both)) return "tel";
  if (RE.postal.test(both)) return "postal-code";
  if (RE.addressLine2.test(both)) return "address-line2";
  if (RE.address.test(both)) return "street-address";
  if (RE.city.test(both)) return "city";
  if (RE.familyName.test(label) || RE.familyName.test(attrs)) return "family-name";
  if (RE.givenName.test(label) || RE.givenName.test(attrs)) return "given-name";
  if (RE.name.test(both)) return "name";
  return null;
}

function maxLen(el: Control): number {
  return el instanceof HTMLInputElement && el.maxLength > 0 ? el.maxLength : 0;
}

function collect(root: Document | ShadowRoot | Element, out: Control[]): void {
  const all = root.querySelectorAll("input, select, *");
  for (const el of all) {
    if (el instanceof HTMLInputElement) {
      if (TEXTISH.has(el.type.toLowerCase()) || el.getAttribute("type") === null) out.push(el);
    } else if (el instanceof HTMLSelectElement) {
      out.push(el);
    } else if ((el as Element).shadowRoot) {
      collect((el as Element).shadowRoot!, out);
    }
  }
}

function usable(el: Control): boolean {
  if (el.disabled) return false;
  if (el instanceof HTMLInputElement && el.readOnly) return false;
  if (el.getAttribute("aria-hidden") === "true") return false;
  return isVisible(el);
}

function groupRoot(el: Control): Element {
  if (el.form) return el.form;
  const hit = el.closest('[role="form"],[role="dialog"],dialog,section,article,fieldset');
  if (hit) return hit;
  return el.ownerDocument.body ?? el.ownerDocument.documentElement;
}

function rootText(root: Element): string {
  const bits: string[] = [];
  if (root instanceof HTMLFormElement) {
    bits.push(root.getAttribute("action") ?? "", root.id, root.getAttribute("name") ?? "", root.className);
  }
  root.querySelectorAll('button, input[type="submit"], input[type="button"], [role="button"], h1, h2, h3, legend').forEach((b) => {
    bits.push((b as HTMLInputElement).value || b.textContent || "");
  });
  return bits.join(" ").toLowerCase();
}

function classifyGroup(root: Element, controls: Control[]): Form {
  const info = controls.map((el) => ({
    el,
    label: labelText(el),
    attrs: attrText(el),
    ac: autocompleteKind(el),
  }));
  const cardContext = info.some(
    (i) => (i.ac && String(i.ac).startsWith("cc-")) || RE.ccNumber.test(`${i.label} ${i.attrs}`),
  );
  const kinds: (FieldKind | null)[] = info.map((i) => {
    if (i.ac === "skip") return null;
    const g = guess(i.el, i.label, i.attrs, cardContext);
    if (i.ac) {
      if (g === "kr-rrn") return "kr-rrn";
      return i.ac;
    }
    return g;
  });

  for (let i = 0; i < info.length; i++) {
    if (kinds[i] !== "kr-rrn") continue;
    const next = i + 1 < info.length ? info[i + 1] : null;
    const a = maxLen(info[i].el);
    if (next && (kinds[i + 1] === "kr-rrn" || (a === 6 && maxLen(next.el) === 7) || (a === 6 && kinds[i + 1] === "password"))) {
      kinds[i] = "kr-rrn-1";
      kinds[i + 1] = "kr-rrn-2";
      i++;
    } else if (a === 6) {
      kinds[i] = "kr-rrn-1";
    } else if (a === 7 && RE.rrnBack.test(info[i].attrs + info[i].label)) {
      kinds[i] = "kr-rrn-2";
    }
  }

  const text = rootText(root);
  const pwIdx = kinds.map((k, i) => (k === "password" || k === "new-password" ? i : -1)).filter((i) => i >= 0);
  const textOf = (i: number) => `${info[i].label} ${info[i].attrs}`;
  const pwAc = (i: number) => info[i].ac;

  let kind: FormKind = "other";
  if (pwIdx.length >= 2) {
    const current = pwIdx.find((i) => pwAc(i) === "password" || RE.currentPw.test(textOf(i)));
    if (current !== undefined && pwIdx.length >= 2 && (pwIdx.length >= 3 || pwIdx.some((i) => i !== current && (pwAc(i) === "new-password" || RE.newPw.test(textOf(i)) || RE.confirm.test(textOf(i)))))) {
      for (const i of pwIdx) kinds[i] = i === current ? "password" : "new-password";
      kind = "change-password";
    } else if (pwIdx.length >= 3) {
      pwIdx.forEach((i, n) => (kinds[i] = n === 0 ? "password" : "new-password"));
      kind = "change-password";
    } else {
      for (const i of pwIdx) kinds[i] = "new-password";
      kind = "signup";
    }
  } else if (pwIdx.length === 1) {
    const i = pwIdx[0];
    const others = kinds.filter((k, j) => k && j !== i && !k.startsWith("kr-rrn")).length;
    const isNew =
      pwAc(i) === "new-password" ||
      (pwAc(i) !== "password" && RE.newPw.test(textOf(i)) && !RE.currentPw.test(textOf(i))) ||
      (pwAc(i) !== "password" && RE.signup.test(text) && !RE.login.test(text.replace(RE.signup, "")) && others >= 2);
    kinds[i] = isNew ? "new-password" : "password";
    kind = isNew ? "signup" : "login";
  }

  if (kind === "login") {
    const pw = pwIdx[0];
    const hasUser = kinds.some((k, j) => j < pw && (k === "username" || k === "email"));
    if (!hasUser) {
      for (let j = pw - 1; j >= 0; j--) {
        const el = info[j].el;
        if (el instanceof HTMLInputElement && ["", "text", "email", "tel"].includes(el.type.toLowerCase()) && !kinds[j]?.startsWith("kr-rrn") && kinds[j] !== "otp") {
          kinds[j] = el.type === "email" ? "email" : "username";
          break;
        }
      }
    } else {
      for (let j = 0; j < pw; j++) if (kinds[j] === "tel") kinds[j] = "username";
    }
    if (!kinds.some((k) => k === "username" || k === "email")) kind = "login-password";
  }

  if (kind === "other") {
    const set = new Set(kinds.filter(Boolean));
    const cc = [...set].filter((k) => k!.startsWith("cc-")).length;
    const ident = [...set].filter((k) =>
      ["name", "given-name", "family-name", "tel", "street-address", "address-line2", "postal-code", "city", "bday", "bday-year", "bday-month", "bday-day", "kr-rrn", "kr-rrn-1", "kr-rrn-2"].includes(k!),
    ).length;
    if (set.has("cc-number") || cc >= 2) kind = "card";
    else if (set.has("otp") && ident === 0) kind = "otp";
    else if (ident >= 1 && (ident >= 2 || set.has("kr-rrn") || set.has("kr-rrn-1"))) kind = "identity";
    else {
      const users = kinds.filter((k) => k === "username" || k === "email").length;
      const candidates = info.filter((i, j) => {
        const el = i.el;
        return el instanceof HTMLInputElement && ["", "text", "email", "tel"].includes(el.type) && kinds[j] !== "otp" && !RE.search.test(i.attrs);
      });
      if (users === 1 && candidates.length <= 2 && (RE.login.test(text) || info.some((i) => i.ac === "username"))) kind = "login-username";
      else if (users === 0 && candidates.length === 1 && RE.login.test(text) && /log.?in|sign.?in|로그인/.test(text)) {
        const j = info.indexOf(candidates[0]);
        kinds[j] = candidates[0].el.getAttribute("type") === "email" ? "email" : "username";
        kind = "login-username";
      } else if (set.has("otp")) kind = "otp";
      else if (ident >= 1 || set.has("email")) kind = "identity";
    }
  }

  if (kind === "signup" || kind === "change-password") {
    for (let j = 0; j < kinds.length; j++) {
      if (kinds[j] === "tel" && kind === "change-password") kinds[j] = null;
    }
  }

  const fields: Field[] = [];
  info.forEach((i, j) => {
    const k = kinds[j];
    if (!k) return;
    if (i.el instanceof HTMLSelectElement && !["cc-exp-month", "cc-exp-year", "bday-year", "bday-month", "bday-day"].includes(k)) return;
    if (RE.search.test(i.attrs) && (i.el.getAttribute("type") === "search" || i.el.getAttribute("role") === "searchbox")) return;
    fields.push({ el: i.el, kind: k });
  });

  const otps = fields.filter((f) => f.kind === "otp");
  if (otps.length === 0 && kind !== "card") {
    const singles = info.filter((i) => maxLen(i.el) === 1 && i.el instanceof HTMLInputElement);
    if (singles.length >= 4 && singles.length <= 8) {
      for (const s of singles) {
        if (!fields.some((f) => f.el === s.el)) fields.push({ el: s.el, kind: "otp" });
      }
      if (kind === "other") kind = "otp";
    }
  }
  fields.sort((a, b) => (a.el.compareDocumentPosition(b.el) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
  return { root, kind, fields };
}

export function scan(root: Document | ShadowRoot | Element = document): Form[] {
  const controls: Control[] = [];
  collect(root, controls);
  const groups = new Map<Element, Control[]>();
  for (const el of controls) {
    if (!usable(el)) continue;
    const g = groupRoot(el);
    let list = groups.get(g);
    if (!list) groups.set(g, (list = []));
    list.push(el);
  }
  const forms: Form[] = [];
  for (const [g, list] of groups) {
    const f = classifyGroup(g, list);
    if (f.fields.length) forms.push(f);
  }
  return forms;
}

export function formOf(el: Element, forms: Form[] = scan(el.ownerDocument)): { form: Form; field: Field } | null {
  for (const form of forms) {
    const field = form.fields.find((f) => f.el === el);
    if (field) return { form, field };
  }
  return null;
}

const IDENTITY_KINDS = new Set<FieldKind>([
  "name",
  "given-name",
  "family-name",
  "tel",
  "street-address",
  "address-line2",
  "postal-code",
  "city",
  "bday",
  "bday-year",
  "bday-month",
  "bday-day",
  "kr-rrn",
  "kr-rrn-1",
  "kr-rrn-2",
]);

export function menuKind(form: Form, field: Field): MenuKind | null {
  const k = field.kind;
  if (k === "new-password") return "new-password";
  if (k === "otp") return "otp";
  if (k.startsWith("cc-")) return "card";
  if (k === "password") return "login";
  if (k === "username" || k === "email") {
    if (["login", "login-username", "login-password", "change-password"].includes(form.kind)) return "login";
    if (k === "email" && (form.kind === "identity" || form.kind === "signup")) return "identity";
    return null;
  }
  if (IDENTITY_KINDS.has(k)) return "identity";
  return null;
}
