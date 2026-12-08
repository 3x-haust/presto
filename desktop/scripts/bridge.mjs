import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const workspace = join(root, '..');
const env = { ...process.env };
delete env.RUSTUP_TOOLCHAIN;
const triple =
  process.env.TAURI_ENV_TARGET_TRIPLE ||
  execFileSync('rustc', ['--print', 'host-tuple'], { env, encoding: 'utf8' }).trim();
const ext = triple.includes('windows') ? '.exe' : '';
const dir = join(root, 'src-tauri', 'binaries');
mkdirSync(dir, { recursive: true });
const out = join(dir, `presto-bridge-${triple}${ext}`);
const cargo = (t) =>
  execFileSync('cargo', ['build', '--release', '--locked', '-p', 'presto-bridge', '--target', t], { cwd: workspace, env, stdio: 'inherit' });
if (triple === 'universal-apple-darwin') {
  const parts = ['aarch64-apple-darwin', 'x86_64-apple-darwin'];
  parts.forEach(cargo);
  execFileSync('lipo', ['-create', '-output', out, ...parts.map((t) => join(workspace, 'target', t, 'release', 'presto-bridge'))]);
} else {
  cargo(triple);
  copyFileSync(join(workspace, 'target', triple, 'release', `presto-bridge${ext}`), out);
}
console.log(`presto-bridge-${triple}${ext} ready`);
