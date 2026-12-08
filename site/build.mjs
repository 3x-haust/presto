import { cp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import home from "./src/home.mjs";
import security from "./src/security.mjs";
import { page } from "./src/layout.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const out = join(root, "dist");

const langs = [
  { lang: "ko", dir: "" },
  { lang: "en", dir: "en" },
];
const pages = [
  { file: "index.html", body: home },
  { file: "security.html", body: security },
];

await rm(out, { recursive: true, force: true });
await mkdir(join(out, "assets"), { recursive: true });
await cp(join(root, "public"), out, { recursive: true });
await writeFile(join(out, "assets", "style.css"), await readFile(join(root, "src", "style.css")));
await writeFile(join(out, "assets", "presto.js"), await readFile(join(root, "src", "presto.js")));

for (const { lang, dir } of langs) {
  const L = (ko, en) => (lang === "ko" ? ko : en);
  const base = dir ? "../" : "";
  for (const p of pages) {
    const ctx = { lang, L, base, file: p.file };
    const html = page(ctx, p.body(ctx));
    await mkdir(join(out, dir), { recursive: true });
    await writeFile(join(out, dir, p.file), html);
  }
}

console.log(`built ${langs.length * pages.length} pages into ${out}`);
