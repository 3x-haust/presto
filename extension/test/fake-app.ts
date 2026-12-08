import net from "node:net";
import crypto from "node:crypto";
import { getDomain } from "tldts";

export interface FakeItem {
  id: string;
  title: string;
  type: string;
  sites: string[];
  fields: Record<string, string>;
  totp?: string;
}

interface StoredPasskey {
  item: string;
  title: string;
  credentialId: string;
  rpId: string;
  userHandle: string;
  userName: string;
  displayName: string;
  key: crypto.KeyObject;
  counter: number;
}

export const GENERATED = "Gen-Pass-7f3K!q9Lm2Zx";

export function defaultItems(): FakeItem[] {
  return [
    { id: "login1", title: "Presto Test", type: "login", sites: ["https://presto-test.com"], fields: { username: "ada@presto-test.com", password: "correct horse 1!" }, totp: "123456" },
    { id: "login2", title: "Presto Test (work)", type: "login", sites: ["presto-test.com"], fields: { username: "ada.work", password: "work-pass-2" } },
    { id: "kr1", title: "한국 사이트", type: "login", sites: ["https://www.presto-test.com"], fields: { 아이디: "hong", 비밀번호: "비밀-번호-3" } },
    { id: "evil1", title: "Widget", type: "login", sites: ["https://evil-widget.net"], fields: { username: "widget-user", password: "widget-pass" } },
    { id: "card1", title: "Shinhan Visa", type: "card", sites: [], fields: { "name on card": "ADA LOVELACE", "card number": "4111 1111 1111 1111", expiry: "12/28", cvc: "123" } },
    { id: "id1", title: "Ada Lovelace", type: "identity", sites: [], fields: { name: "Ada Lovelace", email: "ada@example.com", phone: "010-1234-5678", address: "1 Analytical St", "postal code": "04524", "birth date": "1990-12-10" } },
    { id: "rrn1", title: "주민등록증", type: "national_id", sites: [], fields: { name: "홍길동", "resident registration number": "900101-1234567" } },
  ];
}

function site(u: string): string | null {
  try {
    const url = new URL(u.includes("://") ? u : `https://${u}`);
    const host = url.hostname.toLowerCase();
    if (host === "localhost" || /^\d+\.\d+\.\d+\.\d+$/.test(host)) return host;
    return getDomain(host) ?? host;
  } catch {
    return null;
  }
}

function designation(type: string, label: string, fields: Record<string, string>): string | null {
  const l = label.trim().toLowerCase();
  if (["username", "user name", "login", "email", "e-mail", "id", "아이디", "이메일"].includes(l)) return l.includes("mail") || l === "이메일" ? "email" : "username";
  if (["password", "pass word", "pwd", "비밀번호"].includes(l)) return "password";
  const map: Record<string, string> = {
    "name on card": "cc-name",
    cvc: "cc-csc",
    name: "name",
    phone: "tel",
    address: "street-address",
    "postal code": "postal-code",
    "birth date": "bday",
    "resident registration number": "kr-rrn",
  };
  if (type === "card" && l === "card number") return "cc-number";
  if (type === "card" && l === "expiry") return "cc-exp";
  return map[l] ?? null;
}

export function fillsOn(item: FakeItem, url: string): "ok" | "no-site" | "other-site" | "insecure" {
  const login = Object.keys(item.fields).some((k) => /password|비밀번호/.test(k));
  if (item.sites.length === 0) return login ? "no-site" : "ok";
  const s = site(url);
  if (!s || !item.sites.some((x) => site(x) === s)) return "other-site";
  if (url.startsWith("http://") && !url.startsWith("http://localhost")) return "insecure";
  return "ok";
}

const b64u = (b: Buffer) => b.toString("base64url");

function cbor(v: unknown): Buffer {
  const head = (major: number, n: number) => {
    if (n < 24) return Buffer.from([(major << 5) | n]);
    if (n < 256) return Buffer.from([(major << 5) | 24, n]);
    return Buffer.from([(major << 5) | 25, n >> 8, n & 255]);
  };
  if (typeof v === "number") return v >= 0 ? head(0, v) : head(1, -1 - v);
  if (typeof v === "string") {
    const b = Buffer.from(v);
    return Buffer.concat([head(3, b.length), b]);
  }
  if (Buffer.isBuffer(v)) return Buffer.concat([head(2, v.length), v]);
  if (v instanceof Map) {
    const parts = [head(5, v.size)];
    for (const [k, x] of v) parts.push(cbor(k), cbor(x));
    return Buffer.concat(parts);
  }
  throw new Error("cbor");
}

function rpOk(rpId: string, origin: string): boolean {
  try {
    const host = new URL(origin).hostname;
    return !!rpId && (host === rpId || host.endsWith(`.${rpId}`));
  } catch {
    return false;
  }
}

export class FakeApp {
  server: net.Server;
  conns = new Set<net.Socket>();
  received: any[] = [];
  items = defaultItems();
  passkeys: StoredPasskey[] = [];
  locked = false;
  denyPasskey = false;
  private listeners: ((m: any) => void)[] = [];

  socketPath: string;

  constructor(socketPath: string) {
    this.socketPath = socketPath;
    this.server = this.makeServer();
  }

  private makeServer(): net.Server {
    return net.createServer((sock) => {
      this.conns.add(sock);
      let buf = "";
      sock.on("data", (d) => {
        buf += d.toString("utf8");
        let i: number;
        while ((i = buf.indexOf("\n")) >= 0) {
          const line = buf.slice(0, i);
          buf = buf.slice(i + 1);
          if (!line.trim()) continue;
          const msg = JSON.parse(line);
          this.received.push(msg);
          for (const l of this.listeners) l(msg);
          if (msg.request !== undefined) continue;
          const reply = this.handle(msg);
          if (reply) sock.write(JSON.stringify({ ...reply, id: msg.id }) + "\n");
        }
      });
      sock.on("close", () => this.conns.delete(sock));
      sock.on("error", () => {});
    });
  }

  listen(): Promise<void> {
    return new Promise((r) => this.server.listen(this.socketPath, () => r()));
  }

  async stop(): Promise<void> {
    for (const c of this.conns) c.destroy();
    this.conns.clear();
    await new Promise<void>((r) => this.server.close(() => r()));
  }

  async restart(): Promise<void> {
    this.server = this.makeServer();
    await this.listen();
  }

  emit(event: Record<string, unknown>): void {
    for (const c of this.conns) c.write(JSON.stringify(event) + "\n");
  }

  waitFor(pred: (m: any) => boolean, timeout = 10000): Promise<any> {
    const hit = this.received.find(pred);
    if (hit) return Promise.resolve(hit);
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("fake app: timed out waiting")), timeout);
      const l = (m: any) => {
        if (pred(m)) {
          clearTimeout(timer);
          this.listeners = this.listeners.filter((x) => x !== l);
          resolve(m);
        }
      };
      this.listeners.push(l);
    });
  }

  ops(op: string): any[] {
    return this.received.filter((m) => m.op === op);
  }

  private summary(i: FakeItem) {
    const user = Object.entries(i.fields).find(([k]) => ["username", "email", "아이디", "이메일"].includes(k.toLowerCase()))?.[1] ?? null;
    return { id: i.id, title: i.title, type: i.type, username: ["card", "national_id"].includes(i.type) ? null : user, totp: !!i.totp, sites: i.sites };
  }

  payload(i: FakeItem) {
    const designations: Record<string, string> = {};
    for (const k of Object.keys(i.fields)) {
      const d = designation(i.type, k, i.fields);
      if (d) designations[k] = d;
    }
    return { fields: { ...i.fields }, designations, totp: i.totp ?? null };
  }

  private fail(code: string, error = code) {
    return { ok: false, code, error };
  }

  handle(msg: any): any {
    const needUnlocked = ["match", "search", "fill", "save", "passkey-list", "passkey-create", "passkey-get"];
    if (needUnlocked.includes(msg.op) && this.locked) return this.fail("locked", "the vault is locked");
    switch (msg.op) {
      case "hello":
        return { ok: true, app: "0.0.0-test", locked: this.locked };
      case "status":
        return { ok: true, locked: this.locked, items: this.items.length };
      case "show-unlock":
        return { ok: true };
      case "lock":
        this.locked = true;
        setTimeout(() => this.emit({ event: "locked" }), 5);
        return { ok: true };
      case "match":
        return { ok: true, items: this.items.filter((i) => i.sites.length && fillsOn(i, msg.url) === "ok").map((i) => this.summary(i)) };
      case "search": {
        const q = String(msg.query ?? "").toLowerCase();
        return { ok: true, items: this.items.filter((i) => !q || i.title.toLowerCase().includes(q) || i.sites.some((s) => s.includes(q))).map((i) => this.summary(i)) };
      }
      case "fill": {
        const item = this.items.find((i) => i.id === msg.item);
        if (!item) return this.fail("no-item");
        const f = fillsOn(item, msg.url);
        if (f !== "ok") return this.fail(f);
        return { ok: true, ...this.payload(item) };
      }
      case "generate":
        return { ok: true, password: GENERATED };
      case "save":
        return { ok: true, saved: "new-item" };
      case "passkey-list": {
        if (!rpOk(msg.rpId, msg.origin)) return this.fail("other-site");
        const allow: string[] = msg.allow ?? [];
        return {
          ok: true,
          passkeys: this.passkeys
            .filter((p) => p.rpId === msg.rpId && (allow.length === 0 || allow.includes(p.credentialId)))
            .map((p) => ({ item: p.item, title: p.title, credentialId: p.credentialId, userName: p.userName, displayName: p.displayName })),
        };
      }
      case "passkey-create": {
        if (!rpOk(msg.rpId, msg.origin)) return this.fail("other-site");
        if (this.denyPasskey) return this.fail("denied", "the person did not allow it");
        if ((msg.exclude ?? []).some((c: string) => this.passkeys.some((p) => p.credentialId === c))) return this.fail("exists");
        const { privateKey, publicKey } = crypto.generateKeyPairSync("ec", { namedCurve: "P-256" });
        const credId = crypto.randomBytes(16);
        const jwk = publicKey.export({ format: "jwk" });
        const cose = cbor(new Map<number, unknown>([[1, 2], [3, -7], [-1, 1], [-2, Buffer.from(jwk.x!, "base64url")], [-3, Buffer.from(jwk.y!, "base64url")]]));
        const rpHash = crypto.createHash("sha256").update(msg.rpId).digest();
        const len = Buffer.from([credId.length >> 8, credId.length & 255]);
        const authData = Buffer.concat([rpHash, Buffer.from([0x5d]), Buffer.alloc(4), Buffer.alloc(16), len, credId, cose]);
        const att = cbor(new Map<string, unknown>([["fmt", "none"], ["attStmt", new Map()], ["authData", authData]]));
        const item = `pk-${this.passkeys.length + 1}`;
        this.passkeys.push({ item, title: msg.rpId, credentialId: b64u(credId), rpId: msg.rpId, userHandle: msg.userHandle, userName: msg.userName, displayName: msg.displayName, key: privateKey, counter: 0 });
        return {
          ok: true,
          item,
          credentialId: b64u(credId),
          attestationObject: b64u(att),
          authenticatorData: b64u(authData),
          publicKey: b64u(publicKey.export({ format: "der", type: "spki" }) as Buffer),
          publicKeyAlgorithm: -7,
          transports: ["internal", "hybrid"],
        };
      }
      case "passkey-get": {
        if (!rpOk(msg.rpId, msg.origin)) return this.fail("other-site");
        if (this.denyPasskey) return this.fail("denied", "the person did not allow it");
        const p = this.passkeys.find((x) => x.credentialId === msg.credentialId && x.rpId === msg.rpId);
        if (!p) return this.fail("not-found");
        p.counter++;
        const rpHash = crypto.createHash("sha256").update(p.rpId).digest();
        const counter = Buffer.alloc(4);
        counter.writeUInt32BE(p.counter);
        const authData = Buffer.concat([rpHash, Buffer.from([0x1d]), counter]);
        const sig = crypto.sign("sha256", Buffer.concat([authData, Buffer.from(msg.clientDataHash, "base64url")]), p.key);
        return { ok: true, credentialId: p.credentialId, authenticatorData: b64u(authData), signature: b64u(sig), userHandle: p.userHandle };
      }
    }
    return this.fail("bad-request", `unknown op ${msg.op}`);
  }
}
