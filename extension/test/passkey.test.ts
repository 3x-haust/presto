import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { setup, waitConnected, EXT_ID, type Env } from "./harness.ts";
import type { Frame, Page } from "playwright-core";

let env: Env;
let page: Page;
let cdp: import("playwright-core").CDPSession;
let authenticatorId = "";

before(async () => {
  env = await setup();
  await waitConnected(env);
  page = await env.context.newPage();
  cdp = await env.context.newCDPSession(page);
  await cdp.send("WebAuthn.enable");
  ({ authenticatorId } = await cdp.send("WebAuthn.addVirtualAuthenticator", {
    options: { protocol: "ctap2", transport: "internal", hasResidentKey: true, hasUserVerification: true, isUserVerified: true, automaticPresenceSimulation: true },
  }));
  await page.goto(env.local("passkey.html"));
});
after(async () => env?.close());

async function card(): Promise<Frame> {
  for (let i = 0; i < 100; i++) {
    for (const f of page.frames()) {
      if (!f.url().startsWith(`chrome-extension://${EXT_ID}/menu.html`)) continue;
      if (await f.locator(".card-body").count().catch(() => 0)) return f;
    }
    await page.waitForTimeout(50);
  }
  throw new Error("no passkey card");
}

const prestoIds = () => env.app.passkeys.map((p) => p.credentialId);

test("create: Presto card saves a passkey and returns a PublicKeyCredential", async () => {
  const result = page.evaluate(() => (window as any).register());
  const c = await card();
  assert.match(await c.locator("h1").innerText(), /localhost/);
  await c.locator('[data-act="create"]').click();
  const r = await result;
  const create = env.app.ops("passkey-create")[0];
  assert.equal(create.rpId, "localhost");
  assert.equal(create.origin, `http://localhost:${env.http}`);
  assert.equal(create.userName, "ada@example.com");
  assert.equal(Buffer.from(create.userHandle, "base64url").toString(), "user-42");
  assert.ok(prestoIds().includes(r.id));
  assert.equal(r.isPKC, true);
  assert.equal(r.alg, -7);
  assert.equal(r.attachment, "platform");
  assert.deepEqual(r.transports, ["internal", "hybrid"]);
  assert.equal(r.clientType, "webauthn.create");
  assert.equal(r.clientOrigin, `http://localhost:${env.http}`);
  assert.equal(r.challengeOk, true);
  assert.equal(r.crossOrigin, false);
  assert.ok(r.authDataLen > 37 && r.attLen > r.authDataLen);
  assert.equal(r.json, -7);
});

test("get with allowCredentials signs without a card", async () => {
  const id = prestoIds()[0];
  const r = await page.evaluate((x) => (window as any).signIn([x]), id);
  assert.equal(r.ok, true);
  assert.equal(r.id, id);
  assert.equal(r.clientType, "webauthn.get");
  assert.equal(r.challengeOk, true);
  assert.equal(r.userHandle, "user-42");
  const get = env.app.ops("passkey-get").at(-1);
  assert.equal(typeof get.clientDataHash, "string");
  assert.ok(!get.clientDataHash.includes("="));
});

test("discoverable get shows the picker card", async () => {
  const result = page.evaluate(() => (window as any).signIn([]));
  const c = await card();
  await c.locator(".row[data-passkey]").first().click();
  const r = await result;
  assert.equal(r.ok, true);
  assert.ok(prestoIds().includes(r.id));
});

test("use another device falls back to the browser", async () => {
  const result = page.evaluate(() => (window as any).register());
  const c = await card();
  await c.locator('.actions [data-act="other"]').click();
  const r = await result;
  assert.ok(!prestoIds().includes(r.id));
  assert.equal(r.isPKC, true);
});

test("excluded credential gives InvalidStateError", async () => {
  const before = env.app.ops("passkey-create").length;
  const result = page.evaluate((ex) => (window as any).register({ exclude: ex }).then(() => "ok", (e: Error) => e.name), prestoIds());
  const c = await card();
  await c.locator('[data-act="create"]').click();
  assert.equal(await result, "InvalidStateError");
  assert.equal(env.app.ops("passkey-create").length, before + 1);
});

test("declining in the app gives NotAllowedError", async () => {
  env.app.denyPasskey = true;
  const result = page.evaluate(() => (window as any).register().then(() => "ok", (e: Error) => e.name));
  const c = await card();
  await c.locator('[data-act="create"]').click();
  assert.equal(await result, "NotAllowedError");
  env.app.denyPasskey = false;
});

test("closing the card falls back to the browser", async () => {
  const result = page.evaluate(() => (window as any).signIn([]));
  const c = await card();
  await c.locator('.head [data-act="other"]').click();
  const r = await result;
  assert.ok(!prestoIds().includes(r.id));
});

test("conditional mediation offers passkeys in the inline menu", async () => {
  await cdp.send("WebAuthn.clearCredentials", { authenticatorId });
  await page.evaluate(() => (window as any).startConditional());
  await page.waitForTimeout(300);
  await page.click("#user");
  const menu = await env.menuFrame(page);
  await menu.locator(".row[data-passkey]").first().click();
  const r = await page.evaluate(() => (window as any).conditional);
  assert.equal(r.ok, true);
  assert.ok(prestoIds().includes(r.id));
});

test("app closed: requests go straight to the browser", async () => {
  await env.app.stop();
  const r = await page.evaluate(() => (window as any).register());
  assert.ok(!prestoIds().includes(r.id));
  await env.app.restart();
});
