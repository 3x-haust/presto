import { chromium } from 'playwright-core';
import { createServer } from 'vite';
import { mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const out = process.argv[2] ?? join(root, '../docs/shots/desktop');
const only = process.argv[3] ? new RegExp(process.argv[3]) : null;
mkdirSync(out, { recursive: true });

const WIDE = { width: 1080, height: 700 };
const PHONE = { width: 400, height: 780 };

const shots = [
  ['01-setup', 'state=setup'],
  ['01b-setup-password', 'state=setup', WIDE, 'setup-password'],
  ['02-setup-words', 'state=setup', WIDE, 'setup-words'],
  ['02b-setup-touch', 'state=setup&bio=on', WIDE, 'setup-touch'],
  ['02bb-setup-access', 'state=setup&bio=on', WIDE, 'setup-access'],
  ['02c-setup-browser', 'state=setup&bio=on&ext=on', WIDE, 'setup-browser'],
  ['02d-setup-import', 'state=setup&bio=on', WIDE, 'setup-import'],
  ['02e-perm', 'view=buddy', { width: 400, height: 420 }],
  ['02f-perm-granted', 'view=buddy&granted=1', { width: 400, height: 420 }],
  ['02g-pointer-download', 'view=pointer&guide=export&key=press&label=%ED%8C%8C%EC%9D%BC%20%EB%8B%A4%EC%9A%B4%EB%A1%9C%EB%93%9C&aimed=1', { width: 420, height: 84 }],
  ['02h-pointer-menu', 'view=pointer&guide=export&key=menu&labels=%ED%8C%8C%EC%9D%BC,File&aimed=1&up=0', { width: 420, height: 84 }],
  ['02hh-pointer-unlock', 'view=pointer&guide=export&key=unlock&label=%EC%95%94%ED%98%B8%20%EC%82%AC%EC%9A%A9%E2%80%A6&aimed=1', { width: 420, height: 84 }],
  ['02hm-pointer-side', 'view=pointer&guide=export&key=press&label=%EB%AA%A8%EB%93%A0%20%EC%95%94%ED%98%B8%EB%A5%BC%20%ED%8C%8C%EC%9D%BC%EB%A1%9C%20%EB%82%B4%EB%B3%B4%EB%82%B4%EA%B8%B0%E2%80%A6&aimed=1&side=left', { width: 420, height: 84 }],
  ['02i-pointer-auth', 'view=pointer&guide=export&key=auth&aimed=1', { width: 420, height: 84 }],
  ['02j-pointer-save', 'view=pointer&guide=export&key=save&labels=%EC%A0%80%EC%9E%A5,Save', { width: 420, height: 84 }],
  ['02k-pointer-next', 'view=pointer&guide=ext&key=press&labels=Chrome%EC%97%90%20%EC%B6%94%EA%B0%80,Add%20to%20Chrome&more=1', { width: 420, height: 84 }],
  ['02l-pointer-done', 'view=pointer&guide=export&done=Chrome%20Passwords.csv', { width: 420, height: 84 }],
  ['03-unlock', 'state=locked'],
  ['04-unlock-touchid', 'state=locked&bio=on&touch=wait'],
  ['05-forgot', 'state=locked', WIDE, null, 'forgot'],
  ['06-empty', 'state=empty'],
  ['06c-pick', 'ext=on', WIDE, null, 'pick'],
  ['07-items', '', WIDE, null, 'detail'],
  ['07b-picked', '', WIDE, null, 'picked'],
  ['07c-picked-delete', '', WIDE, null, 'picked-delete'],
  ['08-item-revealed', '', WIDE, null, 'revealed-pw'],
  ['08b-copied', '', WIDE, null, 'copied'],
  ['08c-agent-menu', '', WIDE, null, 'agent-menu'],
  ['08d-more-menu', '', WIDE, null, 'more-menu'],
  ['08e-large-type', '', WIDE, null, 'large-type'],
  ['08f-records', '', WIDE, null, 'records'],
  ['08g-issue', '', WIDE, null, 'issue'],
  ['08h-plus-menu', '', WIDE, null, 'plus-menu'],
  ['08i-sidebar-folded', '', WIDE, null, 'folded'],
  ['08k-category-menu', '', WIDE, null, 'category-menu'],
  ['08l-category-login', '', WIDE, null, 'category'],
  ['08m-sort-recent', '', WIDE, null, 'recent'],
  ['08j-sidebar-hidden', '', WIDE, null, 'side-hidden'],
  ['09-card', '', WIDE, null, 'card'],
  ['10-edit', '', WIDE, null, 'edit'],
  ['11-edit-generator', '', WIDE, null, 'edit-gen'],
  ['12-new-item', '', WIDE, null, 'new-item'],
  ['13-no-results', '', WIDE, null, 'search-empty'],
  ['14-watchtower', '', WIDE, null, 'watchtower'],
  ['15-watchtower-leaks', '', WIDE, null, 'watchtower-leaks'],
  ['16-generator', '', WIDE, null, 'generator'],
  ['17-activity', '', WIDE, null, 'activity'],
  ['18-settings', 'sync=on&bio=on', WIDE, null, 'settings'],
  ['18b-settings-security', 'sync=on&bio=on', WIDE, null, 'settings-security'],
  ['18c-settings-agents', 'sync=on&bio=on', WIDE, null, 'settings-agents'],
  ['18d-settings-data', 'sync=on&bio=on', WIDE, null, 'settings-data'],
  ['18e-settings-sync', 'sync=on&peers=on', WIDE, null, 'settings-sync'],
  ['18f-add-device', 'sync=on&peers=on', WIDE, null, 'add-device'],
  ['19-settings-sharing', 'sync=on&bio=on', WIDE, null, 'settings-sharing'],
  ['20-import', '', WIDE, null, 'import'],
  ['21-export', '', WIDE, null, 'export'],
  ['22-change-password', '', WIDE, null, 'change-password'],
  ['23-new-recovery', '', WIDE, null, 'new-recovery'],
  ['24-emergency-kit', '', WIDE, null, 'emergency'],
  ['25-reset', '', WIDE, null, 'reset'],
  ['26-share', '', WIDE, null, 'share'],
  ['27-receive', '', WIDE, null, 'receive'],
  ['28-touchid-offer', '', WIDE, null, 'biometric-offer'],
  ['29-agent-ask', '', WIDE, null, 'agent-ask'],
  ['30-save-ask', '', WIDE, null, 'save-ask'],
  ['31-passkey-ask', '', WIDE, null, 'passkey-ask'],
  ['32-drop', '', WIDE, null, 'drop'],
  ['33-quick', 'view=quick', { width: 760, height: 520 }],
  ['34-quick-locked', 'view=quick&state=locked', { width: 760, height: 520 }],
  ['35-narrow-list', '', PHONE],
  ['36-narrow-detail', '', PHONE, null, 'narrow-detail'],
  ['37-narrow-nav', '', PHONE, null, 'narrow-nav'],
  ['38-narrow-unlock', 'state=locked', PHONE],
  ['39-phone-join', 'platform=ios&state=setup', PHONE, 'join'],
  ['40-phone-join-password', 'platform=ios&state=setup', PHONE, 'join-password'],
  ['41-phone-settings-sync', 'platform=ios&peers=on', PHONE, null, 'settings-sync'],
  ['42-phone-settings', 'platform=ios&bio=on', PHONE, null, 'settings'],
];

const server = await createServer({ root, server: { port: 1431, strictPort: false }, logLevel: 'error' });
await server.listen();
const base = server.resolvedUrls.local[0];

const browser = await chromium.launch();
let n = 0;
const problems = [];
try {
  for (const scheme of ['light', 'dark']) {
    for (const lang of ['en', 'ko']) {
      const dir = join(out, `${scheme}-${lang}`);
      mkdirSync(dir, { recursive: true });
      for (const [name, query, size = WIDE, step, scene] of shots) {
        if (only && !only.test(name)) continue;
        const forced = process.env.SHOTS_SIZE?.split('x').map(Number);
        const ctx = await browser.newContext({
          viewport: forced ? { width: forced[0], height: forced[1] } : size,
          deviceScaleFactor: 2,
          colorScheme: scheme,
          locale: lang === 'ko' ? 'ko-KR' : 'en-US',
          reducedMotion: 'reduce',
        });
        const page = await ctx.newPage();
        page.on('pageerror', (e) => problems.push(`${name} ${scheme}-${lang}: ${e.message}`));
        page.on('console', (m) => m.type() === 'error' && problems.push(`${name} ${scheme}-${lang}: ${m.text()}`));
        const params = new URLSearchParams(query);
        params.set('lang', lang);
        if (process.env.SHOTS_PLATFORM && !params.has('platform')) params.set('platform', process.env.SHOTS_PLATFORM);
        if (scene) params.set('scene', scene);
        await page.goto(`${base}?${params}`);
        if (process.env.SHOTS_INSET) {
          const [top, bottom] = process.env.SHOTS_INSET.split(',').map(Number);
          await page.addStyleTag({ content: `#app { padding-top: ${top}px !important; padding-bottom: ${bottom}px !important; }` });
        }
        await page.waitForTimeout(500);
        const order = ['setup-password', 'setup-words', 'setup-touch', 'setup-access', 'setup-browser', 'setup-import'];
        const depth = order.indexOf(step);
        if (depth >= 0) {
          await page.click('.actions .primary');
          await page.waitForTimeout(300);
        }
        if (depth >= 1) {
          await page.fill('#pw1', 'correct horse battery');
          await page.fill('#pw2', 'correct horse battery');
          await page.keyboard.press('Enter');
          await page.waitForTimeout(500);
        }
        if (depth >= 2) {
          await page.check('.check input');
          await page.click('main > .primary');
          await page.waitForTimeout(500);
        }
        if (depth >= 3) {
          await page.click('.actions .other');
          await page.waitForTimeout(500);
        }
        if (depth >= 4) {
          await page.click('.actions .primary');
          await page.waitForTimeout(600);
        }
        if (depth >= 5) {
          await page.click('.actions .primary');
          await page.waitForTimeout(600);
        }
        if (step === 'join' || step === 'join-password') {
          await page.click('.other');
          await page.waitForTimeout(300);
        }
        if (step === 'join-password') {
          await page.fill('#pair-code', 'presto-pair:mock');
          await page.keyboard.press('Enter');
          await page.waitForTimeout(400);
        }
        if (scene === 'narrow-detail') {
          await page.click('[data-item]');
          await page.waitForTimeout(300);
        }
        if (scene === 'narrow-nav') {
          await page.click('.toolbar .side');
          await page.waitForTimeout(300);
        }
        await page.waitForTimeout(scene ? 700 : 300);
        await page.screenshot({ path: join(dir, `${name}.png`) });
        await ctx.close();
        n++;
      }
    }
  }
} finally {
  await browser.close();
  await server.close();
}
console.log(`${n} screenshots in ${out}`);
if (problems.length) {
  console.log('page problems:');
  for (const p of [...new Set(problems)]) console.log(' ', p);
  process.exitCode = 1;
}
