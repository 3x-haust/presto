import { build } from "esbuild";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = new URL(".", import.meta.url).pathname;
const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
const key = readFileSync(join(root, "manifest-key.txt"), "utf8").trim();
const watch = process.argv.includes("--watch");

const entries = {
  background: "src/background.ts",
  content: "src/content/index.ts",
  webauthn: "src/webauthn.ts",
  popup: "src/popup/popup.ts",
  menu: "src/menu/menu.ts",
  options: "src/options/options.ts",
};

const icons = { 16: "icons/icon-16.png", 32: "icons/icon-32.png", 48: "icons/icon-48.png", 128: "icons/icon-128.png" };
const pages = ["http://*/*", "https://*/*"];

function manifest(target) {
  const m = {
    manifest_version: 3,
    name: "__MSG_name__",
    description: "__MSG_description__",
    version: pkg.version,
    default_locale: "en",
    icons,
    action: { default_popup: "popup.html", default_icon: icons, default_title: "Presto" },
    options_ui: { page: "options.html", open_in_tab: true },
    permissions: ["nativeMessaging", "storage", "scripting", "alarms"],
    host_permissions: ["<all_urls>"],
    content_scripts: [
      { matches: pages, js: ["webauthn.js"], all_frames: true, run_at: "document_start", world: "MAIN" },
      { matches: pages, js: ["content.js"], all_frames: true, run_at: "document_start" },
    ],
    web_accessible_resources: [{ resources: ["menu.html"], matches: pages }],
  };
  if (target === "chrome") {
    m.key = key;
    m.background = { service_worker: "background.js" };
    m.minimum_chrome_version = "111";
  } else {
    m.background = { scripts: ["background.js"] };
    m.browser_specific_settings = {
      gecko: { id: "presto@presto.dev", strict_min_version: "128.0", data_collection_permissions: { required: ["none"] } },
    };
  }
  return m;
}

const out = join(root, "dist");
rmSync(out, { recursive: true, force: true });
const js = join(out, "js");
await build({
  entryPoints: entries,
  outdir: js,
  bundle: true,
  format: "iife",
  target: ["chrome111", "firefox128"],
  minify: !watch,
  legalComments: "none",
  logLevel: "warning",
});
await build({
  entryPoints: { detect: "test/detect-entry.ts" },
  outdir: join(out, "test"),
  bundle: true,
  format: "iife",
  target: ["chrome111"],
  logLevel: "warning",
});

for (const target of ["chrome", "firefox"]) {
  const dir = join(out, target);
  mkdirSync(dir, { recursive: true });
  cpSync(js, dir, { recursive: true });
  cpSync(join(root, "static"), dir, { recursive: true });
  for (const page of ["popup/popup", "menu/menu", "options/options"]) {
    const name = page.split("/")[1];
    cpSync(join(root, "src", `${page}.html`), join(dir, `${name}.html`));
    cpSync(join(root, "src", `${page}.css`), join(dir, `${name}.css`));
  }
  writeFileSync(join(dir, "manifest.json"), JSON.stringify(manifest(target), null, 2));
}
rmSync(js, { recursive: true, force: true });
console.log("built dist/chrome and dist/firefox");
