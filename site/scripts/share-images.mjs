import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const site = resolve(import.meta.dirname, "..");
const { chromium } = createRequire(join(site, "../desktop/package.json"))("playwright-core");

const type = (p) => (p.endsWith(".svg") ? "image/svg+xml" : p.endsWith(".webp") ? "image/webp" : "image/png");
const asset = (p) => `data:${type(p)};base64,${readFileSync(join(site, p)).toString("base64")}`;
const icon = asset("public/icon.svg");

const font = `-apple-system, BlinkMacSystemFont, "SF Pro Display", "Apple SD Gothic Neo", "Pretendard", system-ui, sans-serif`;
const mono = `ui-monospace, "SF Mono", Menlo, monospace`;
const base = `*{margin:0;box-sizing:border-box}html,body{width:100%;height:100%}body{font-family:${font};-webkit-font-smoothing:antialiased}`;
const stage = `radial-gradient(120% 90% at 0% 0%, #cfe9f0 0%, transparent 60%), radial-gradient(110% 90% at 100% 100%, #d9d3f6 0%, transparent 62%), linear-gradient(160deg, #d3f1de, #c6e6e9 50%, #d7d2f4)`;
const chip = `padding:16px 22px;border-radius:14px;background:#1b1d20`;

const jobs = [
  ["public/icon-32.png", 32, 32, `<body style="display:grid;place-items:center"><img src="${icon}" style="height:30px"></body>`],
  ["public/icon-180.png", 180, 180, `<body style="background:linear-gradient(160deg,#fbfcfb,#eef0ee);display:grid;place-items:center"><img src="${icon}" style="height:124px"></body>`],
  [
    "public/og/home.png",
    1200,
    630,
    `<body style="background:${stage};position:relative;overflow:hidden">
      <img src="${asset("src/assets/app-light-ko.webp")}" style="position:absolute;left:560px;top:96px;width:900px;border-radius:14px;box-shadow:0 30px 80px rgb(20 40 40 / .22),0 0 0 1px rgb(0 0 0 / .06)">
      <div style="position:absolute;left:72px;top:72px;bottom:72px;width:460px;display:flex;flex-direction:column;justify-content:space-between">
        <div style="display:flex;align-items:center;gap:16px">
          <span style="width:72px;height:72px;border-radius:18px;background:#fff;display:grid;place-items:center;box-shadow:0 6px 20px rgb(0 0 0 / .08)"><img src="${icon}" style="height:50px"></span>
          <b style="font-size:40px;letter-spacing:-0.02em;color:#15171c">Presto</b>
        </div>
        <div>
          <p style="font-size:58px;font-weight:700;letter-spacing:-0.035em;line-height:1.16;color:#15171c">비밀번호,<br>이제 안 쳐도 돼요.</p>
          <p style="margin-top:22px;font-size:24px;color:#4d5560">무료 오픈소스 비밀번호 관리자</p>
        </div>
      </div>
    </body>`,
  ],
  [
    "public/og/security.png",
    1200,
    630,
    `<body style="background:radial-gradient(70% 90% at 85% 10%, rgb(47 201 118 / .22), transparent 60%),radial-gradient(60% 80% at 100% 100%, rgb(126 110 214 / .25), transparent 60%),#0b0c0e;color:#ececef;padding:72px 80px;display:flex;flex-direction:column;justify-content:space-between">
      <div style="display:flex;align-items:center;gap:14px"><img src="${icon}" style="height:44px"><b style="font-size:32px">Presto</b><span style="font-size:32px;color:#8d8f96">보안 설계</span></div>
      <div style="display:flex;align-items:center;gap:18px;font:500 22px ${mono}">
        <span style="${chip}">금고 비밀번호</span><span style="color:#5f6168">+</span>
        <span style="${chip}">비밀 키</span><span style="color:#5f6168">→</span>
        <span style="${chip}">Argon2id</span><span style="color:#5f6168">→</span>
        <span style="${chip};background:#2fc976;color:#06160d">금고 키</span>
      </div>
      <p style="font-size:54px;font-weight:700;letter-spacing:-0.035em;line-height:1.2">금고를 어떻게 잠그는지<br>전부 적어 뒀어요.</p>
    </body>`,
  ],
];

const browser = await chromium.launch();
for (const [out, width, height, body] of jobs) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  await page.setContent(`<!doctype html><html><head><meta charset="utf-8"><style>${base}</style></head>${body}</html>`);
  await page.waitForTimeout(150);
  await page.screenshot({ path: join(site, out), omitBackground: out.endsWith("-32.png") });
  await page.close();
}
await browser.close();
console.log(`wrote ${jobs.length} files`);
