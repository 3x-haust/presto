import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const desktop = join(root, "..", "desktop");
const img = join(root, "src", "assets");
const work = mkdtempSync(join(tmpdir(), "presto-site-"));

const shots = (dir, only, env = {}) =>
  execFileSync(process.execPath, ["scripts/shots.mjs", join(work, dir), only], { cwd: desktop, stdio: "inherit", env: { ...process.env, ...env } });
shots("mac", "^07-items$");
shots("phone", "^35-narrow-list$", { SHOTS_PLATFORM: "ios", SHOTS_SIZE: "393x852", SHOTS_INSET: "54,0" });

for (const scheme of ["light", "dark"]) {
  for (const lang of ["ko", "en"]) {
    const webp = (src, out) => execFileSync("cwebp", ["-quiet", "-q", "84", src, "-o", join(img, out)]);
    webp(join(work, "mac", `${scheme}-${lang}`, "07-items.png"), `app-${scheme}-${lang}.webp`);
    webp(join(work, "phone", `${scheme}-${lang}`, "35-narrow-list.png"), `phone-${scheme}-${lang}.webp`);
  }
}
rmSync(work, { recursive: true, force: true });
console.log("site images written");
