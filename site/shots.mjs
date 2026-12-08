import { mkdir } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

import { serve } from "./serve.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const outDir = join(root, "..", "docs", "shots", "site");
const port = 4000 + Math.floor(Math.random() * 900);

const pages = [
  ["home", "index.html"],
  ["security", "security.html"],
];
const langs = [["ko", ""], ["en", "en/"]];
const sizes = [["desktop", { width: 1440, height: 900 }], ["phone", { width: 390, height: 844 }]];
const schemes = ["light", "dark"];
const only = process.argv[2];

await mkdir(outDir, { recursive: true });
const server = await serve(port);
const browser = await chromium.launch({ headless: true });
const problems = [];

try {
  for (const [size, viewport] of sizes) {
    for (const scheme of schemes) {
      const ctx = await browser.newContext({
        viewport,
        deviceScaleFactor: size === "phone" ? 2 : 1,
        colorScheme: scheme,
        reducedMotion: "reduce",
        isMobile: size === "phone",
        hasTouch: size === "phone",
      });
      const page = await ctx.newPage();
      page.on("console", (m) => m.type() === "error" && problems.push(`${page.url()}: ${m.text()}`));
      page.on("pageerror", (e) => problems.push(`${page.url()}: ${e.message}`));
      for (const [name, file] of pages) {
        for (const [lang, prefix] of langs) {
          const id = `${name}-${lang}-${size}-${scheme}`;
          if (only && !id.includes(only)) continue;
          await page.goto(`http://127.0.0.1:${port}/${prefix}${file}`, { waitUntil: "load" });
          await page.evaluate(() => document.querySelectorAll("details").forEach((d) => (d.open = true)));
          const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
          if (overflow > 0) problems.push(`${id}: page is ${overflow}px wider than the viewport`);
          await page.screenshot({ path: join(outDir, `${id}.png`), fullPage: true });
          console.log(id);
        }
      }
      await ctx.close();
    }
  }
} finally {
  await browser.close();
  server.close();
}

if (problems.length) {
  console.log("\nproblems:\n" + problems.join("\n"));
  process.exitCode = 1;
}
