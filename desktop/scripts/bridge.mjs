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
execFileSync('cargo', ['build', '--release', '-p', 'presto-bridge', '--target', triple], { cwd: workspace, env, stdio: 'inherit' });
const ext = triple.includes('windows') ? '.exe' : '';
const from = join(workspace, 'target', triple, 'release', `presto-bridge${ext}`);
const dir = join(root, 'src-tauri', 'binaries');
mkdirSync(dir, { recursive: true });
copyFileSync(from, join(dir, `presto-bridge-${triple}${ext}`));
console.log(`presto-bridge-${triple}${ext} ready`);
