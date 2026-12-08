import { chromium } from "playwright-core";
import { writeFileSync } from "node:fs";

const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="7" fill="#5646d6"/><path d="M12 4.6c.55 4.2 3.2 6.85 7.4 7.4-4.2.55-6.85 3.2-7.4 7.4-.55-4.2-3.2-6.85-7.4-7.4 4.2-.55 6.85-3.2 7.4-7.4z" fill="#fff"/></svg>`;
const browser = await chromium.launch({ headless: true });
const page = await browser.newPage();
for (const size of [16, 32, 48, 128]) {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<html><body style="margin:0;background:transparent">${svg.replace("<svg ", `<svg width="${size}" height="${size}" `)}</body></html>`);
  const png = await page.screenshot({ omitBackground: true, clip: { x: 0, y: 0, width: size, height: size } });
  writeFileSync(new URL(`../static/icons/icon-${size}.png`, import.meta.url), png);
}
await browser.close();
