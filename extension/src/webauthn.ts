(() => {
  const CH = "presto-webauthn";
  const w = window as any;
  if (w.__prestoWebAuthn || !w.CredentialsContainer || !w.PublicKeyCredential) return;
  w.__prestoWebAuthn = true;

  type Res = { result?: any; error?: { name: string; message: string }; fallback?: boolean; value?: boolean };

  const proto = CredentialsContainer.prototype;
  const nativeCreate = proto.create;
  const nativeGet = proto.get;
  const waiting = new Map<string, (r: Res) => void>();

  addEventListener("message", (e: MessageEvent) => {
    const d = e.data;
    if (e.source !== window || !d || d.channel !== CH || d.dir !== "res") return;
    const done = waiting.get(d.id);
    if (done) {
      waiting.delete(d.id);
      done(d);
    }
  });

  const newId = () => Math.random().toString(36).slice(2) + Date.now().toString(36);

  function ask(kind: string, data: unknown, signal?: AbortSignal | null, id = newId()): Promise<Res> {
    return new Promise((resolve, reject) => {
      waiting.set(id, resolve);
      if (signal) {
        signal.addEventListener(
          "abort",
          () => {
            if (!waiting.has(id)) return;
            waiting.delete(id);
            window.postMessage({ channel: CH, dir: "req", id, kind: "cancel" }, "*");
            reject(signal.reason ?? new DOMException("The operation was aborted.", "AbortError"));
          },
          { once: true },
        );
      }
      window.postMessage({ channel: CH, dir: "req", id, kind, data }, "*");
    });
  }

  function bytes(src: BufferSource): Uint8Array {
    if (src instanceof ArrayBuffer) return new Uint8Array(src);
    return new Uint8Array(src.buffer, src.byteOffset, src.byteLength);
  }

  function b64u(src: BufferSource): string {
    const b = bytes(src);
    let s = "";
    for (let i = 0; i < b.length; i++) s += String.fromCharCode(b[i]);
    return btoa(s).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  }

  function buf(s: string): ArrayBuffer {
    const t = atob(s.replace(/-/g, "+").replace(/_/g, "/") + "===".slice((s.length + 3) % 4));
    const out = new Uint8Array(t.length);
    for (let i = 0; i < t.length; i++) out[i] = t.charCodeAt(i);
    return out.buffer;
  }

  function define(obj: object, props: Record<string, unknown>): void {
    for (const [k, v] of Object.entries(props)) {
      Object.defineProperty(obj, k, { value: v, enumerable: typeof v !== "function", configurable: true });
    }
  }

  function fail(e: { name: string; message: string }): never {
    throw new DOMException(e.message, e.name);
  }

  function credential(kind: "create" | "get", r: any, ext: Record<string, unknown>): PublicKeyCredential {
    const rawId = buf(r.credentialId);
    const clientDataJSON = buf(r.clientDataJSON);
    let response: any;
    let json: any;
    if (kind === "create") {
      const RespProto = w.AuthenticatorAttestationResponse?.prototype ?? Object.prototype;
      response = Object.create(RespProto);
      const transports: string[] = r.transports ?? ["internal", "hybrid"];
      define(response, {
        clientDataJSON,
        attestationObject: buf(r.attestationObject),
        getAuthenticatorData: () => buf(r.authenticatorData),
        getPublicKey: () => buf(r.publicKey),
        getPublicKeyAlgorithm: () => r.publicKeyAlgorithm ?? -7,
        getTransports: () => transports.slice(),
      });
      json = {
        clientDataJSON: r.clientDataJSON,
        attestationObject: r.attestationObject,
        authenticatorData: r.authenticatorData,
        publicKey: r.publicKey,
        publicKeyAlgorithm: r.publicKeyAlgorithm ?? -7,
        transports,
      };
    } else {
      const RespProto = w.AuthenticatorAssertionResponse?.prototype ?? Object.prototype;
      response = Object.create(RespProto);
      define(response, {
        clientDataJSON,
        authenticatorData: buf(r.authenticatorData),
        signature: buf(r.signature),
        userHandle: r.userHandle ? buf(r.userHandle) : null,
      });
      json = {
        clientDataJSON: r.clientDataJSON,
        authenticatorData: r.authenticatorData,
        signature: r.signature,
        userHandle: r.userHandle || undefined,
      };
    }
    const cred = Object.create(PublicKeyCredential.prototype);
    define(cred, {
      id: r.credentialId,
      rawId,
      type: "public-key",
      response,
      authenticatorAttachment: "platform",
      getClientExtensionResults: () => ({ ...ext }),
      toJSON: () => ({
        id: r.credentialId,
        rawId: r.credentialId,
        type: "public-key",
        authenticatorAttachment: "platform",
        response: json,
        clientExtensionResults: { ...ext },
      }),
    });
    return cred;
  }

  async function create(this: CredentialsContainer, options?: CredentialCreationOptions): Promise<Credential | null> {
    const pk = options?.publicKey;
    if (!pk) return nativeCreate.call(this, options);
    if (options?.signal?.aborted) throw options.signal.reason ?? new DOMException("Aborted", "AbortError");
    const params = pk.pubKeyCredParams ?? [];
    const es256 = params.length === 0 || params.some((p) => p.type === "public-key" && p.alg === -7);
    const attach = pk.authenticatorSelection?.authenticatorAttachment;
    if (!es256 || attach === "cross-platform") return nativeCreate.call(this, options);
    const res = await ask(
        "create",
        {
          rpId: pk.rp?.id ?? "",
          rpName: pk.rp?.name ?? "",
          challenge: b64u(pk.challenge),
          userHandle: b64u(pk.user.id),
          userName: pk.user.name ?? "",
          displayName: pk.user.displayName ?? "",
          exclude: (pk.excludeCredentials ?? []).map((c) => b64u(c.id)),
        },
      options?.signal,
    );
    if (res.fallback) return nativeCreate.call(this, options);
    if (res.error) fail(res.error);
    const ext: Record<string, unknown> = {};
    if ((pk.extensions as any)?.credProps) ext.credProps = { rk: true };
    return credential("create", res.result, ext);
  }

  async function get(this: CredentialsContainer, options?: CredentialRequestOptions): Promise<Credential | null> {
    const pk = options?.publicKey;
    if (!pk) return nativeGet.call(this, options);
    if (options?.signal?.aborted) throw options.signal.reason ?? new DOMException("Aborted", "AbortError");
    const data = {
      rpId: pk.rpId ?? "",
      challenge: b64u(pk.challenge),
      allow: (pk.allowCredentials ?? []).map((c) => b64u(c.id)),
      conditional: options?.mediation === "conditional",
    };
    if (!data.conditional) {
      const res = await ask("get", data, options?.signal);
      if (res.fallback) return nativeGet.call(this, options);
      if (res.error) fail(res.error);
      return credential("get", res.result, {});
    }
    const inner = new AbortController();
    const outer = options?.signal;
    outer?.addEventListener("abort", () => inner.abort(outer.reason), { once: true });
    const self = this;
    const askId = newId();
    return new Promise<Credential | null>((resolve, reject) => {
      let settled = false;
      let prestoDone = false;
      let nativeDone = false;
      let nativeError: unknown = null;
      const win = (v: Credential | null) => {
        if (settled) return;
        settled = true;
        resolve(v);
      };
      const lose = (e: unknown) => {
        if (settled) return;
        settled = true;
        reject(e);
      };
      nativeGet
        .call(self, { ...options, signal: inner.signal })
        .then((v) => {
          nativeDone = true;
          if (!settled) {
            waiting.delete(askId);
            window.postMessage({ channel: CH, dir: "req", id: askId, kind: "cancel" }, "*");
            win(v);
          }
        })
        .catch((e) => {
          nativeDone = true;
          nativeError = e;
          if (prestoDone && !settled) lose(e);
        });
      ask("get", data, outer, askId)
        .then((res) => {
          prestoDone = true;
          if (res.fallback) {
            if (nativeDone && nativeError) lose(nativeError);
            return;
          }
          inner.abort();
          if (res.error) lose(new DOMException(res.error.message, res.error.name));
          else win(credential("get", res.result, {}));
        })
        .catch(lose);
    });
  }

  const wrap = <T extends Function>(fn: T, like: Function): T => {
    Object.defineProperty(fn, "name", { value: like.name });
    Object.defineProperty(fn, "toString", { value: () => like.toString(), configurable: true });
    return fn;
  };

  proto.create = wrap(function (this: CredentialsContainer, o?: CredentialCreationOptions) {
    return create.call(this, o);
  }, nativeCreate);
  proto.get = wrap(function (this: CredentialsContainer, o?: CredentialRequestOptions) {
    return get.call(this, o);
  }, nativeGet);

  const PKC = w.PublicKeyCredential;
  const uvpa = PKC.isUserVerifyingPlatformAuthenticatorAvailable;
  if (typeof uvpa === "function") {
    PKC.isUserVerifyingPlatformAuthenticatorAvailable = wrap(async function () {
      const native = await uvpa.call(PKC).catch(() => false);
      if (native) return true;
      const r = await Promise.race([ask("available", {}), new Promise<Res>((r) => setTimeout(() => r({ value: false }), 600))]);
      return !!r.value;
    }, uvpa);
  }
})();
