import { chromium } from "playwright-core";
import { writeFileSync } from "node:fs";

const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="100 100 824 824"><rect x="100" y="100" width="824" height="824" rx="185" fill="#B8E548"/><rect x="104" y="104" width="816" height="816" rx="181" fill="none" stroke="#1E3A12" stroke-opacity=".14" stroke-width="8"/><g fill="#1E3A12" stroke="#1E3A12" stroke-width="28" stroke-linejoin="round"><circle cx="512" cy="430" r="108"/><path d="M470 480h84l36 238H434z"/></g></svg>`;
const browser = await chromium.launch({ headless: true });
const page = await browser.newPage();
for (const size of [16, 32, 48, 128]) {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<html><body style="margin:0;background:transparent">${svg.replace("<svg ", `<svg width="${size}" height="${size}" `)}</body></html>`);
  const png = await page.screenshot({ omitBackground: true, clip: { x: 0, y: 0, width: size, height: size } });
  writeFileSync(new URL(`../static/icons/icon-${size}.png`, import.meta.url), png);
}
await browser.close();
