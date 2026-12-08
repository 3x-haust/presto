import type { PasskeyAsk } from "../shared/types";

const CH = "presto-webauthn";

export interface Conditional extends PasskeyAsk {
  id: string;
  clientDataJSON: string;
}

export interface PasskeyHost {
  allowed(): boolean;
  openCard(mode: "passkey-create" | "passkey-get", ask: Record<string, unknown>, reqId: string): Promise<any>;
  cancelCard(reqId: string): void;
  send(msg: Record<string, unknown>): Promise<any>;
}

let conditional: Conditional | null = null;

export function currentConditional(): Conditional | null {
  return conditional;
}

function b64u(bytes: Uint8Array): string {
  let s = "";
  for (let i = 0; i < bytes.length; i++) s += String.fromCharCode(bytes[i]);
  return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function utf8b64u(text: string): string {
  return b64u(new TextEncoder().encode(text));
}

async function sha256b64u(text: string): Promise<string> {
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return b64u(new Uint8Array(d));
}

function clientData(type: "webauthn.create" | "webauthn.get", challenge: string): string {
  return JSON.stringify({ type, challenge, origin: location.origin, crossOrigin: false });
}

function reply(id: string, body: Record<string, unknown>): void {
  window.postMessage({ channel: CH, dir: "res", id, ...body }, "*");
}

const ERRORS: Record<string, [string, string]> = {
  denied: ["NotAllowedError", "The operation either timed out or was not allowed."],
  exists: ["InvalidStateError", "The authenticator already has a credential for this account."],
  "other-site": ["SecurityError", "The relying party ID is not valid for this page."],
  "not-found": ["NotAllowedError", "No matching passkey."],
  timeout: ["NotAllowedError", "The operation timed out."],
  abort: ["AbortError", "The operation was aborted."],
};

function asError(code: string | undefined): { name: string; message: string } {
  const [name, message] = ERRORS[code ?? ""] ?? ERRORS.denied;
  return { name, message };
}

function sameOriginFrame(): boolean {
  try {
    return window.top === window || window.top!.location.origin === location.origin;
  } catch {
    return false;
  }
}

function validRp(rpId: string): boolean {
  const host = location.hostname.toLowerCase();
  return rpId === host || host.endsWith(`.${rpId}`);
}

export function deliverConditional(r: { result?: any; error?: string }): void {
  const c = conditional;
  if (!c) return;
  conditional = null;
  if (r.result) reply(c.id, { result: { ...r.result, clientDataJSON: c.clientDataJSON } });
  else reply(c.id, { error: asError(r.error) });
}

export function startPasskeys(host: PasskeyHost): void {
  const pending = new Set<string>();

  async function handle(id: string, kind: string, d: any): Promise<void> {
    if (kind === "cancel") {
      if (conditional?.id === id) conditional = null;
      if (pending.has(id)) host.cancelCard(id);
      return;
    }
    if (kind === "available") {
      if (!host.allowed() || !sameOriginFrame()) return reply(id, { value: false });
      const s = await host.send({ type: "state" });
      return reply(id, { value: s?.state === "ready" });
    }
    if (!host.allowed() || !isSecureContext || !sameOriginFrame()) return reply(id, { fallback: true });
    const rpId = String(d.rpId || location.hostname).toLowerCase();
    if (!validRp(rpId)) return reply(id, { fallback: true });

    if (kind === "create") {
      const pre = await host.send({ type: "passkey-precheck", mode: "create", rpId });
      if (!pre || pre.fallback) return reply(id, { fallback: true });
      const json = clientData("webauthn.create", d.challenge);
      pending.add(id);
      const r = await host.openCard("passkey-create", { rpId, userName: d.userName, displayName: d.displayName, userHandle: d.userHandle, exclude: d.exclude }, id);
      pending.delete(id);
      if (!r || r.fallback) return reply(id, { fallback: true });
      if (r.error) return reply(id, { error: asError(r.error) });
      return reply(id, { result: { ...r.result, clientDataJSON: utf8b64u(json) } });
    }

    if (kind === "get") {
      const json = clientData("webauthn.get", d.challenge);
      const hash = await sha256b64u(json);
      const allow: string[] = d.allow ?? [];
      const pre = await host.send({ type: "passkey-precheck", mode: "get", rpId, allow });
      if (!pre || pre.fallback) return reply(id, { fallback: true });
      const found: any[] = pre.passkeys ?? [];
      if (!pre.locked && found.length === 0) return reply(id, { fallback: true });
      if (d.conditional) {
        conditional = { id, rpId, allow, hash, clientDataJSON: utf8b64u(json) };
        return;
      }
      let r: any;
      if (!pre.locked && allow.length > 0 && found.length === 1) {
        r = await host.send({ type: "passkey-get", rpId, credentialId: found[0].credentialId, clientDataHash: hash });
      } else {
        pending.add(id);
        r = await host.openCard("passkey-get", { rpId, allow, hash }, id);
        pending.delete(id);
      }
      if (!r || r.fallback) return reply(id, { fallback: true });
      if (r.error) return reply(id, { error: asError(r.error) });
      return reply(id, { result: { ...r.result, clientDataJSON: utf8b64u(json) } });
    }
    reply(id, { fallback: true });
  }

  addEventListener("message", (e: MessageEvent) => {
    const d = e.data;
    if (e.source !== window || !d || d.channel !== CH || d.dir !== "req" || typeof d.id !== "string") return;
    handle(d.id, d.kind, d.data ?? {}).catch(() => reply(d.id, { fallback: true }));
  });
}
