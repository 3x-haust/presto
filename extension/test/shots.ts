import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { setup, waitConnected, EXT_ID, root, type Env } from "./harness.ts";
import { defaultItems } from "./fake-app.ts";

function shotItems() {
  return [
    ...defaultItems(),
    { id: "gh", title: "GitHub", type: "login", sites: ["https://github.com"], fields: { username: "ada-lovelace", password: "gh-pass-1" } },
    { id: "fg", title: "Figma", type: "login", sites: ["https://figma.com"], fields: { username: "ada@studio.kr", password: "fg-pass-1" } },
    { id: "nf", title: "Netflix", type: "login", sites: ["https://netflix.com"], fields: { username: "ada@example.com", password: "nf-pass-1" } },
    { id: "nt", title: "Notion", type: "login", sites: ["https://notion.so"], fields: { username: "ada@studio.kr", password: "nt-pass-1" } },
  ];
}
import type { Page } from "playwright-core";

const out = join(root, "..", "docs", "shots", "extension");
mkdirSync(out, { recursive: true });

async function waitMenuShown(env: Env, page: Page): Promise<void> {
  await env.menuFrame(page);
  await page.waitForTimeout(450);
}

async function popup(env: Env, tab: number, name: string, prep?: (p: Page) => Promise<void>): Promise<void> {
  const p = await env.context.newPage();
  await p.setViewportSize({ width: 640, height: 520 });
  await p.goto(`chrome-extension://${EXT_ID}/popup.html?tab=${tab}`);
  await p.waitForSelector(".row, .state h2");
  if (prep) await prep(p);
  await p.waitForTimeout(250);
  await p.screenshot({ path: join(out, `${name}.png`) });
  await p.close();
}

for (const locale of ["en-US", "ko-KR"]) {
  for (const scheme of ["light", "dark"] as const) {
    const tag = `${locale.slice(0, 2)}-${scheme}`;
    const env = await setup({ locale, colorScheme: scheme, viewport: { width: 900, height: 560 } });
    await waitConnected(env);

    const page = await env.context.newPage();
    await page.goto(env.url("www.presto-test.com", locale === "ko-KR" ? "korean-login.html" : "login.html"));
    await page.click(locale === "ko-KR" ? "#mb_id" : "#email");
    await waitMenuShown(env, page);
    await page.screenshot({ path: join(out, `inline-menu-${tag}.png`), clip: { x: 200, y: 20, width: 500, height: 400 } });

    const signup = await env.context.newPage();
    await signup.setViewportSize({ width: 900, height: 900 });
    await signup.goto(env.url("www.presto-test.com", "signup.html"));
    await signup.click("#pw1");
    await waitMenuShown(env, signup);
    await signup.screenshot({ path: join(out, `inline-generate-${tag}.png`), clip: { x: 200, y: 180, width: 500, height: 440 } });
    await signup.close();

    const pk = await env.context.newPage();
    await pk.goto(env.local("passkey.html"));
    pk.evaluate(() => (window as any).register()).catch(() => {});
    for (let i = 0; i < 60; i++) {
      const f = pk.frames().find((x) => x.url().startsWith(`chrome-extension://${EXT_ID}/menu.html`));
      if (f && (await f.locator(".card-body").count().catch(() => 0))) break;
      await pk.waitForTimeout(50);
    }
    await pk.waitForTimeout(450);
    await pk.screenshot({ path: join(out, `passkey-card-${tag}.png`), clip: { x: 500, y: 0, width: 400, height: 260 } });
    await pk.close();

    const opt = await env.context.newPage();
    await opt.setViewportSize({ width: 720, height: 820 });
    await opt.goto(`chrome-extension://${EXT_ID}/options.html`);
    await env.settings({ excluded: ["bank.example.com"] });
    await opt.waitForTimeout(400);
    await opt.screenshot({ path: join(out, `settings-${tag}.png`) });
    await opt.close();
    await env.settings({ excluded: [] });

    const tab = await env.tabId(page);
    env.app.items = shotItems() as any;
    await popup(env, tab, `popup-unlocked-${tag}`);
    await popup(env, tab, `popup-menu-${tag}`, async (p) => {
      await p.locator(".row.sel [data-act=\"more\"]").click();
      await p.waitForTimeout(150);
    });
    await popup(env, tab, `popup-search-${tag}`, async (p) => {
      await p.fill("#q", locale === "ko-KR" ? "한국" : "visa");
      await p.waitForTimeout(400);
    });
    env.app.items = [];
    await popup(env, tab, `popup-empty-${tag}`);
    env.app.items = defaultItems();
    env.app.locked = true;
    env.app.emit({ event: "locked" });
    await popup(env, tab, `popup-locked-${tag}`);
    await page.bringToFront();
    await page.mouse.click(10, 10);
    await page.waitForTimeout(200);
    await page.click(locale === "ko-KR" ? "#mb_password" : "#password");
    await waitMenuShown(env, page);
    await page.screenshot({ path: join(out, `inline-locked-${tag}.png`), clip: { x: 200, y: 20, width: 500, height: 400 } });
    env.app.locked = false;
    await env.app.stop();
    await popup(env, tab, `popup-closed-${tag}`);

    await env.close();
    console.log("shots", tag);
  }
}
