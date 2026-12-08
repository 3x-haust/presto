import { chromium, type BrowserContext, type Page, type Worker } from "playwright-core";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, chmodSync } from "node:fs";
import http from "node:http";
import https from "node:https";
import { tmpdir } from "node:os";
import { dirname, extname, join } from "node:path";
import type { AddressInfo } from "node:net";
import { FakeApp } from "./fake-app.ts";

const here = dirname(new URL(import.meta.url).pathname);
export const root = join(here, "..");
export const dist = join(root, "dist", "chrome");
export const EXT_ID = readFileSync(join(root, "extension-id.txt"), "utf8").trim();
const fixtures = join(here, "fixtures");

const TYPES: Record<string, string> = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css" };

function serve(req: http.IncomingMessage, res: http.ServerResponse, frameSrc: () => string): void {
  const path = (req.url ?? "/").split("?")[0];
  const file = join(fixtures, path === "/" ? "login.html" : path.replace(/^\/+/, ""));
  if (!file.startsWith(fixtures) || !existsSync(file)) {
    res.writeHead(404).end("not found");
    return;
  }
  let body: string | Buffer = readFileSync(file);
  if (file.endsWith("iframe.html")) body = body.toString("utf8").replace("FRAME_SRC", frameSrc());
  res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
}

function cert(dir: string): { key: Buffer; cert: Buffer } {
  const key = join(dir, "key.pem");
  const crt = join(dir, "cert.pem");
  execFileSync("openssl", ["req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", key, "-out", crt, "-days", "2", "-subj", "/CN=presto-test.com"], { stdio: "ignore" });
  return { key: readFileSync(key), cert: readFileSync(crt) };
}

export interface Env {
  context: BrowserContext;
  sw: Worker;
  app: FakeApp;
  https: number;
  http: number;
  url(host: string, path: string): string;
  local(path: string): string;
  host: "presto-bridge" | "node";
  close(): Promise<void>;
  tabId(page: Page): Promise<number>;
  settings(patch: Record<string, unknown>): Promise<void>;
  menuFrame(page: Page): Promise<import("playwright-core").Frame>;
}

export interface Options {
  locale?: string;
  colorScheme?: "light" | "dark";
  locked?: boolean;
  appRunning?: boolean;
  viewport?: { width: number; height: number };
}

export async function setup(opts: Options = {}): Promise<Env> {
  if (!existsSync(join(dist, "manifest.json"))) throw new Error("run npm run build first");
  const tmp = mkdtempSync(join(tmpdir(), "presto-ext-"));
  const home = join(tmp, "h");
  const profile = join(tmp, "profile");
  mkdirSync(home);
  mkdirSync(join(profile, "NativeMessagingHosts"), { recursive: true });

  const app = new FakeApp(join(home, "bridge.sock"));
  app.locked = !!opts.locked;
  if (opts.appRunning !== false) await app.listen();

  const realHost = join(root, "..", "target", "debug", "presto-bridge");
  let hostPath: string;
  let host: Env["host"];
  if (existsSync(realHost) && process.env.PRESTO_TEST_NODE_HOST !== "1") {
    hostPath = join(tmp, "presto-bridge");
    copyFileSync(realHost, hostPath);
    chmodSync(hostPath, 0o755);
    host = "presto-bridge";
  } else {
    hostPath = join(tmp, "host.sh");
    writeFileSync(hostPath, `#!/bin/sh\nexec "${process.execPath}" "${join(here, "fake-host.mjs")}" "$@"\n`);
    chmodSync(hostPath, 0o755);
    host = "node";
  }
  writeFileSync(
    join(profile, "NativeMessagingHosts", "com.presto.bridge.json"),
    JSON.stringify({ name: "com.presto.bridge", description: "Presto test host", path: hostPath, type: "stdio", allowed_origins: [`chrome-extension://${EXT_ID}/`] }),
  );

  let frameSrc = "";
  const tls = cert(tmp);
  const httpsServer = https.createServer(tls, (q, r) => serve(q, r, () => frameSrc));
  const httpServer = http.createServer((q, r) => serve(q, r, () => frameSrc));
  await new Promise<void>((r) => httpsServer.listen(0, "127.0.0.1", r));
  await new Promise<void>((r) => httpServer.listen(0, "127.0.0.1", r));
  const hp = (httpsServer.address() as AddressInfo).port;
  const pp = (httpServer.address() as AddressInfo).port;
  frameSrc = `https://evil-widget.net:${hp}/frame-login.html`;

  const context = await chromium.launchPersistentContext(profile, {
    channel: "chromium",
    headless: true,
    ignoreDefaultArgs: ["--disable-extensions"],
    ignoreHTTPSErrors: true,
    locale: opts.locale ?? "en-US",
    colorScheme: opts.colorScheme ?? "light",
    viewport: opts.viewport ?? { width: 900, height: 700 },
    env: { ...process.env, PRESTO_HOME: home, PRESTO_DEV_ANY_BROWSER: "1", PRESTO_FAKE_SOCKET: join(home, "bridge.sock") } as Record<string, string>,
    args: [
      `--disable-extensions-except=${dist}`,
      `--load-extension=${dist}`,
      "--host-resolver-rules=MAP *.presto-test.com 127.0.0.1, MAP presto-test.com 127.0.0.1, MAP evil-widget.net 127.0.0.1, MAP *.plain-http.com 127.0.0.1",
      "--no-first-run",
      "--no-default-browser-check",
    ],
  });
  const sw = context.serviceWorkers()[0] ?? (await context.waitForEvent("serviceworker"));

  const env: Env = {
    context,
    sw,
    app,
    https: hp,
    http: pp,
    host,
    url: (h, path) => `https://${h}:${hp}/${path}`,
    local: (path) => `http://localhost:${pp}/${path}`,
    async close() {
      await context.close().catch(() => {});
      httpsServer.close();
      httpServer.close();
      await app.stop().catch(() => {});
      rmSync(tmp, { recursive: true, force: true });
    },
    async tabId(page) {
      const url = page.url();
      return sw.evaluate(async (u) => {
        const tabs = await chrome.tabs.query({});
        return tabs.find((t) => t.url === u)!.id!;
      }, url);
    },
    async settings(patch) {
      await sw.evaluate(async (p) => {
        const got = await chrome.storage.local.get("settings");
        await chrome.storage.local.set({ settings: { ...(got.settings ?? {}), ...p } });
      }, patch);
    },
    async menuFrame(page) {
      for (let i = 0; i < 100; i++) {
        const f = page.frames().find((x) => x.url().startsWith(`chrome-extension://${EXT_ID}/menu.html`));
        if (f) {
          await f.waitForSelector(".row, .inline-state, .empty, .card-body", { timeout: 5000 });
          return f;
        }
        await page.waitForTimeout(50);
      }
      throw new Error("menu did not open");
    },
  };
  return env;
}

export async function waitConnected(env: Env): Promise<void> {
  for (let i = 0; i < 100; i++) {
    const s = await env.sw.evaluate(() => chrome.runtime.sendMessage({ type: "state" }).catch(() => null)).catch(() => null);
    if (env.app.ops("hello").length > 0) return;
    void s;
    await new Promise((r) => setTimeout(r, 100));
  }
  throw new Error("extension never said hello");
}
