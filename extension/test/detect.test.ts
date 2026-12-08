import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { join } from "node:path";
import { setup, root, type Env } from "./harness.ts";
import type { Page } from "playwright-core";

let env: Env;
let page: Page;

before(async () => {
  env = await setup();
  page = await env.context.newPage();
});
after(async () => env?.close());

async function detect(path: string, host = "www.presto-test.com") {
  await page.goto(env.url(host, path));
  await page.addScriptTag({ path: join(root, "dist", "test", "detect.js") });
  return page.evaluate(() => (window as any).PrestoDetect.scan()) as Promise<{ kind: string; fields: { kind: string; id: string; menu: string | null }[] }[]>;
}

const kinds = (form: { fields: { kind: string; id: string }[] }) => Object.fromEntries(form.fields.map((f) => [f.id, f.kind]));

test("ordinary login", async () => {
  const forms = await detect("login.html");
  assert.equal(forms.length, 1);
  assert.equal(forms[0].kind, "login");
  assert.deepEqual(kinds(forms[0]), { email: "email", password: "password" });
  assert.deepEqual(forms[0].fields.map((f) => f.menu), ["login", "login"]);
});

test("two-step login, step one", async () => {
  const forms = await detect("two-step.html");
  assert.equal(forms[0].kind, "login-username");
  assert.deepEqual(kinds(forms[0]), { identifier: "username" });
});

test("two-step login, step two", async () => {
  await detect("two-step.html");
  await page.click("#next");
  const forms = await page.evaluate(() => (window as any).PrestoDetect.scan());
  assert.equal(forms[0].kind, "login-password");
  assert.deepEqual(kinds(forms[0]), { pw: "password" });
});

test("sign-up with confirm", async () => {
  const forms = await detect("signup.html");
  assert.equal(forms[0].kind, "signup");
  assert.deepEqual(kinds(forms[0]), { fullname: "name", mail: "email", pw1: "new-password", pw2: "new-password" });
  assert.equal(forms[0].fields.find((f) => f.id === "pw1")!.menu, "new-password");
});

test("change password", async () => {
  const forms = await detect("change.html");
  assert.equal(forms[0].kind, "change-password");
  assert.deepEqual(kinds(forms[0]), { cur: "password", new1: "new-password", new2: "new-password" });
});

test("card form with month/year selects", async () => {
  const forms = await detect("card.html");
  assert.equal(forms[0].kind, "card");
  assert.deepEqual(kinds(forms[0]), { ccname: "cc-name", ccnum: "cc-number", expm: "cc-exp-month", expy: "cc-exp-year", cvc: "cc-csc" });
});

test("Korean identity form with split resident registration number", async () => {
  const forms = await detect("korean.html");
  assert.equal(forms[0].kind, "identity");
  assert.deepEqual(kinds(forms[0]), { nm: "name", jumin1: "kr-rrn-1", jumin2: "kr-rrn-2", hp: "tel", addr: "street-address" });
});

test("Korean login labels", async () => {
  const forms = await detect("korean-login.html");
  assert.equal(forms[0].kind, "login");
  assert.deepEqual(kinds(forms[0]), { mb_id: "username", mb_password: "password" });
});

test("one-time code field", async () => {
  const forms = await detect("otp.html");
  assert.equal(forms[0].kind, "otp");
  assert.deepEqual(kinds(forms[0]), { code: "otp" });
});

test("fill splits the resident registration number and card expiry", async () => {
  await detect("korean.html");
  await page.evaluate(() =>
    (window as any).PrestoDetect.fill({ fields: { name: "홍길동", rrn: "900101-1234567" }, designations: { name: "name", rrn: "kr-rrn" } }),
  );
  assert.equal(await page.inputValue("#jumin1"), "900101");
  assert.equal(await page.inputValue("#jumin2"), "1234567");
  assert.equal(await page.inputValue("#nm"), "홍길동");
  await detect("card.html");
  await page.evaluate(() =>
    (window as any).PrestoDetect.fill({ fields: { n: "4111 1111 1111 1111", e: "12/28", c: "123", h: "ADA" }, designations: { n: "cc-number", e: "cc-exp", c: "cc-csc", h: "cc-name" } }),
  );
  assert.equal(await page.inputValue("#expm"), "12");
  assert.equal(await page.inputValue("#expy"), "2028");
  assert.equal(await page.inputValue("#ccnum"), "4111 1111 1111 1111");
  const state = await page.evaluate(() => (window as any).state);
  assert.equal(state.cvc, "123");
});
