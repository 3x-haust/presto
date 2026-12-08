import { after, before, test } from "node:test";
import assert from "node:assert/strict";
import { setup, waitConnected, EXT_ID, type Env } from "./harness.ts";
import { GENERATED } from "./fake-app.ts";
import type { Frame, Page } from "playwright-core";

let env: Env;

before(async () => {
  env = await setup();
  await waitConnected(env);
});
after(async () => env?.close());

const W = "www.presto-test.com";

async function open(path: string, host = W): Promise<Page> {
  const page = await env.context.newPage();
  await page.goto(env.url(host, path));
  return page;
}

async function state(page: Page): Promise<Record<string, string>> {
  return page.evaluate(() => (window as any).state);
}

async function pickRow(menu: Frame, title: string): Promise<void> {
  await menu.locator(".row", { hasText: title }).first().click();
}

async function noMenu(page: Page, ms = 800): Promise<boolean> {
  await page.waitForTimeout(ms);
  return !page.frames().some((f) => f.url().startsWith(`chrome-extension://${EXT_ID}/menu.html`));
}

test("says hello as the extension", () => {
  const hello = env.app.ops("hello")[0];
  assert.equal(hello.client, "extension");
  assert.equal(hello.browser, "chrome");
});

test("inline menu fills a login so the page's framework sees it", async () => {
  const page = await open("login.html");
  await page.click("#email");
  const menu = await env.menuFrame(page);
  assert.equal(await menu.locator(".row").count(), 3);
  await pickRow(menu, "ada@presto-test.com");
  await page.waitForFunction(() => (window as any).state.password);
  assert.deepEqual(await state(page), { email: "ada@presto-test.com", password: "correct horse 1!" });
  assert.equal(await page.inputValue("#password"), "correct horse 1!");
  const fill = env.app.ops("fill").at(-1);
  assert.equal(fill.item, "login1");
  assert.match(fill.url, /^https:\/\/www\.presto-test\.com:\d+\/login\.html$/);
  assert.ok(await noMenu(page, 300));
  await page.close();
});

test("popup lists this site first and fills the tab", async () => {
  const page = await open("korean-login.html");
  const tab = await env.tabId(page);
  const popup = await env.context.newPage();
  await popup.goto(`chrome-extension://${EXT_ID}/popup.html?tab=${tab}`);
  await popup.waitForSelector(".row");
  const labels = await popup.locator(".label").allInnerTexts();
  assert.match(labels[0], /This site/i);
  const titles = await popup.locator(".row .title").allInnerTexts();
  assert.deepEqual(titles.slice(0, 3).sort(), ["Presto Test", "Presto Test (work)", "한국 사이트"].sort());
  assert.ok(titles.includes("Shinhan Visa"));
  await popup.fill("#q", "한국");
  await popup.waitForFunction(() => document.querySelectorAll(".row").length === 1);
  await popup.locator(".row", { hasText: "한국 사이트" }).locator('[data-act="fill"]').click();
  await page.waitForFunction(() => (window as any).state.mb_password);
  assert.deepEqual(await state(page), { mb_id: "hong", mb_password: "비밀-번호-3" });
  const stored = await env.sw.evaluate(() => chrome.storage.local.get(null));
  assert.ok(!JSON.stringify(stored).includes("비밀-번호-3"));
  await popup.close();
  await page.close();
});

test("two-step login fills the username, then the password", async () => {
  const page = await open("two-step.html");
  await page.click("#identifier");
  await pickRow(await env.menuFrame(page), "ada.work");
  await page.waitForFunction(() => (window as any).state.identifier);
  assert.equal(await page.inputValue("#identifier"), "ada.work");
  await page.click("#next");
  await page.click("#pw");
  await pickRow(await env.menuFrame(page), "ada.work");
  await page.waitForFunction(() => (window as any).state.pw);
  assert.equal(await page.inputValue("#pw"), "work-pass-2");
  await page.close();
});

test("sign-up: generate fills both password boxes", async () => {
  const page = await open("signup.html");
  await page.click("#pw1");
  const menu = await env.menuFrame(page);
  await menu.locator('[data-act="generate"]').click();
  await page.waitForFunction(() => (window as any).state.pw2);
  assert.equal(await page.inputValue("#pw1"), GENERATED);
  assert.equal(await page.inputValue("#pw2"), GENERATED);
  assert.equal(await page.inputValue("#mail"), "");
  await page.close();
});

test("card form: number, name, expiry selects and CVC", async () => {
  const page = await open("card.html");
  await page.click("#ccnum");
  const menu = await env.menuFrame(page);
  assert.deepEqual(await menu.locator(".row .title").allInnerTexts(), ["Shinhan Visa"]);
  await pickRow(menu, "Shinhan Visa");
  await page.waitForFunction(() => (window as any).state.cvc);
  assert.deepEqual(await state(page), { ccname: "ADA LOVELACE", ccnum: "4111 1111 1111 1111", "exp-month": "12", "exp-year": "2028", cvc: "123" });
  await page.close();
});

test("Korean form: resident registration number goes into both boxes", async () => {
  const page = await open("korean.html");
  await page.click("#nm");
  const menu = await env.menuFrame(page);
  const titles = await menu.locator(".row .title").allInnerTexts();
  assert.deepEqual(titles.sort(), ["Ada Lovelace", "주민등록증"].sort());
  await pickRow(menu, "주민등록증");
  await page.waitForFunction(() => (window as any).state.jumin2);
  assert.deepEqual(await state(page), { nm: "홍길동", jumin1: "900101", jumin2: "1234567" });
  await page.close();
});

test("one-time code is filled from the item's TOTP", async () => {
  const page = await open("otp.html");
  await page.click("#code");
  const menu = await env.menuFrame(page);
  assert.deepEqual(await menu.locator(".row .title").allInnerTexts(), ["Presto Test"]);
  await pickRow(menu, "Presto Test");
  await page.waitForFunction(() => (window as any).state.code);
  assert.equal(await page.inputValue("#code"), "123456");
  await page.close();
});

test("cross-site iframe is never filled", async () => {
  const page = await open("iframe.html");
  const frame = page.frames().find((f) => f.url().includes("evil-widget.net"))!;
  await frame.waitForSelector("#fu");
  const tab = await env.tabId(page);
  const popup = await env.context.newPage();
  await popup.goto(`chrome-extension://${EXT_ID}/popup.html?tab=${tab}`);
  await popup.locator(".row", { hasText: "ada@presto-test.com" }).locator('[data-act="fill"]').click();
  await page.waitForFunction(() => (window as any).state.p);
  assert.equal(await page.inputValue("#u"), "ada@presto-test.com");
  assert.equal(await frame.inputValue("#fu"), "");
  assert.equal(await frame.inputValue("#fp"), "");
  await popup.close();

  const direct = await env.sw.evaluate(
    async ({ tab, url }) => {
      const res = await chrome.scripting.executeScript({ target: { tabId: tab, allFrames: true }, func: () => location.href });
      const f = res.find((r) => String(r.result).includes("evil-widget.net"))!;
      return chrome.tabs.sendMessage(tab, { type: "fill", url, payload: { fields: { u: "x", p: "y" }, designations: { u: "username", p: "password" } } }, { frameId: f.frameId });
    },
    { tab, url: page.url() },
  );
  assert.deepEqual(direct, { filled: 0, refused: true });
  assert.equal(await frame.inputValue("#fp"), "");

  await frame.click("#fu");
  const menu = await env.menuFrame(page);
  assert.deepEqual(await menu.locator(".row .title").allInnerTexts(), ["Widget"]);
  await page.close();
});

test("sign-in submit sends save to the app and shows nothing in the page", async () => {
  const page = await open("login.html");
  await page.locator("#email").pressSequentially("new@presto-test.com");
  await page.keyboard.press("Escape");
  await page.locator("#password").pressSequentially("typed-pass-9");
  await page.click('button[type="submit"]');
  const save = await env.app.waitFor((m) => m.op === "save");
  assert.equal(save.username, "new@presto-test.com");
  assert.equal(save.password, "typed-pass-9");
  assert.match(save.url, /^https:\/\/www\.presto-test\.com:\d+\/login\.html/);
  assert.ok(await noMenu(page, 200));
  await page.close();
});

test("agent fill: answers the active tab and fills only the same URL", async () => {
  const page = await open("login.html");
  await page.bringToFront();
  env.app.emit({ event: "active-tab", request: 901 });
  const answer = await env.app.waitFor((m) => m.op === "active-tab" && m.request === 901);
  assert.equal(answer.url, page.url());
  const payload = env.app.payload(env.app.items[0]);
  env.app.emit({ event: "fill", request: 902, url: page.url() + "#moved", ...payload });
  const no = await env.app.waitFor((m) => m.op === "filled" && m.request === 902);
  assert.equal(no.ok, false);
  assert.equal(await page.inputValue("#password"), "");
  env.app.emit({ event: "fill", request: 903, url: page.url(), ...payload });
  const yes = await env.app.waitFor((m) => m.op === "filled" && m.request === 903);
  assert.equal(yes.ok, true);
  assert.equal(await page.inputValue("#password"), "correct horse 1!");
  await page.close();
});

test("locked: menu offers unlock, then lists items after the unlocked event", async () => {
  env.app.locked = true;
  env.app.emit({ event: "locked" });
  const page = await open("login.html");
  await page.click("#password");
  const menu = await env.menuFrame(page);
  await menu.locator('[data-act="unlock"]').click();
  await env.app.waitFor((m) => m.op === "show-unlock");
  env.app.locked = false;
  env.app.emit({ event: "unlocked" });
  await menu.waitForSelector(".row[data-item]");
  assert.equal(await menu.locator(".row[data-item]").count(), 3);
  await page.close();
});

test("http pages are off by default", async () => {
  const page = await env.context.newPage();
  await page.goto(`http://www.plain-http.com:${env.http}/login.html`);
  await page.click("#email");
  assert.ok(await noMenu(page));
  await env.settings({ allowInsecure: true });
  await page.click("#password");
  await env.menuFrame(page);
  await env.settings({ allowInsecure: false });
  await page.close();
});

test("excluded domains get no menu", async () => {
  await env.settings({ excluded: ["presto-test.com"] });
  const page = await open("login.html");
  await page.click("#email");
  assert.ok(await noMenu(page));
  await env.settings({ excluded: [] });
  await page.close();
});

test("app closed: popup says Presto isn't open, then reconnects", async () => {
  await env.app.stop();
  const page = await open("login.html");
  const tab = await env.tabId(page);
  const popup = await env.context.newPage();
  await popup.goto(`chrome-extension://${EXT_ID}/popup.html?tab=${tab}`);
  await popup.waitForFunction(() => document.querySelector(".state h2")?.textContent === "Presto isn't open");
  await env.app.restart();
  await popup.locator('[data-act="retry"]').click();
  await popup.waitForSelector(".row");
  await popup.close();
  await page.close();
});
