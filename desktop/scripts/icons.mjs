import { chromium } from 'playwright-core';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const repo = join(root, '..');
const icons = join(root, 'src-tauri/icons');
const apple = join(root, 'src-tauri/gen/apple/Assets.xcassets/AppIcon.appiconset');
const android = join(root, 'src-tauri/gen/android/app/src/main/res');

const FILL = 0.76;
const LIGHT = '#F4F7F5';
const DARK = '#101513';

const symbol = readFileSync(join(root, 'src/assets/symbol.svg'), 'utf8');
const [, sw, sh] = symbol.match(/viewBox="0 0 ([\d.]+) ([\d.]+)"/).map(Number);
const inner = symbol.replace(/^[\s\S]*?<svg[^>]*>/, '').replace(/<\/svg>\s*$/, '');
const solid = (fill) => inner.replace(/fill="url\(#presto-sym\)"/, `fill="${fill}"`);

const placed = (body, height, side = 1024) => {
  const k = height / sh;
  const x = (side - sw * k) / 2;
  const y = (side - sh * k) / 2;
  return `<g transform="translate(${x.toFixed(2)} ${y.toFixed(2)}) scale(${k.toFixed(5)})">${body}</g>`;
};
const svg = (body, side = 1024) =>
  `<svg xmlns="http://www.w3.org/2000/svg" width="${side}" height="${side}" viewBox="0 0 ${side} ${side}">${body}</svg>`;
const tile = (bg, body) => svg(`<rect width="1024" height="1024" fill="${bg}"/>${placed(body, 1024 * FILL)}`);

const color = (hex) => {
  const n = hex.replace('#', '');
  return `srgb:${[0, 2, 4].map((i) => (parseInt(n.slice(i, i + 2), 16) / 255).toFixed(5)).join(',')},1.00000`;
};

const doc = join(icons, 'Presto.icon');
rmSync(doc, { recursive: true, force: true });
mkdirSync(join(doc, 'Assets'), { recursive: true });
writeFileSync(join(doc, 'Assets/symbol.svg'), svg(placed(inner, 1024 * FILL)));
writeFileSync(
  join(doc, 'icon.json'),
  JSON.stringify(
    {
      'fill-specializations': [
        { value: { solid: color(LIGHT) } },
        { appearance: 'dark', value: { solid: color(DARK) } },
      ],
      groups: [
        {
          layers: [
            {
              'fill-specializations': [{ appearance: 'tinted', value: { solid: color('#FFFFFF') } }],
              glass: false,
              'image-name': 'symbol.svg',
              name: 'symbol',
            },
          ],
          shadow: { kind: 'neutral', opacity: 0.5 },
          specular: true,
          translucency: { enabled: false, value: 0.5 },
        },
      ],
      'supported-platforms': { squares: 'shared' },
    },
    null,
    2,
  ) + '\n',
);

const work = join(tmpdir(), `presto-icons-${process.pid}`);
mkdirSync(work, { recursive: true });
execFileSync('xcrun', [
  'actool', doc, '--compile', work, '--platform', 'macosx', '--minimum-deployment-target', '11.0',
  '--app-icon', 'Presto', '--output-partial-info-plist', join(work, 'partial.plist'),
  '--output-format', 'human-readable-text', '--errors', '--warnings',
], { stdio: 'inherit' });
copyFileSync(join(work, 'Assets.car'), join(icons, 'Assets.car'));
copyFileSync(join(work, 'Presto.icns'), join(icons, 'icon.icns'));

const preview = process.argv.includes('--preview') ? process.argv[process.argv.indexOf('--preview') + 1] : null;
const icontool = '/Applications/Icon Composer.app/Contents/Executables/icontool';
if (preview && existsSync(icontool)) {
  mkdirSync(preview, { recursive: true });
  for (const r of ['Default', 'Dark', 'Mono']) {
    execFileSync(icontool, [doc, '--export-preview', 'macOS', r, '256', '256', '1', join(preview, `${r}.png`)], { stdio: 'pipe' });
  }
}

const browser = await chromium.launch();
const page = await browser.newPage({ deviceScaleFactor: 1 });
async function png(markup, size, file, transparent = false) {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<html><body style="margin:0;background:transparent">${markup.replace(/<svg /, `<svg style="display:block;width:${size}px;height:${size}px" `)}</body></html>`);
  await page.screenshot({ path: file, omitBackground: transparent, clip: { x: 0, y: 0, width: size, height: size } });
}

const light = tile(LIGHT, inner);
const rounded = svg(`<rect x="100" y="100" width="824" height="824" rx="185" fill="${LIGHT}"/>${placed(inner, 824 * FILL)}`);
await png(rounded, 1024, join(icons, 'icon.png'), true);
for (const [n, f] of [[32, '32x32.png'], [64, '64x64.png'], [128, '128x128.png'], [256, '128x128@2x.png']]) {
  await png(rounded, n, join(icons, f), true);
}
for (const [n, f] of [[30, 'Square30x30Logo.png'], [44, 'Square44x44Logo.png'], [71, 'Square71x71Logo.png'], [89, 'Square89x89Logo.png'], [107, 'Square107x107Logo.png'], [142, 'Square142x142Logo.png'], [150, 'Square150x150Logo.png'], [284, 'Square284x284Logo.png'], [310, 'Square310x310Logo.png'], [50, 'StoreLogo.png']]) {
  await png(light, n, join(icons, f));
}
await png(svg(placed(solid('#000'), 40, 44), 44), 44, join(icons, 'tray.png'), true);

if (existsSync(apple)) {
  for (const f of readdirSync(apple)) rmSync(join(apple, f));
  await png(light, 1024, join(apple, 'AppIcon-light.png'));
  await png(tile(DARK, inner), 1024, join(apple, 'AppIcon-dark.png'));
  await png(tile('#000000', solid('#FFFFFF')), 1024, join(apple, 'AppIcon-tinted.png'));
  const one = (file, appearance) => ({
    ...(appearance ? { appearances: [{ appearance: 'luminosity', value: appearance }] } : {}),
    filename: file,
    idiom: 'universal',
    platform: 'ios',
    size: '1024x1024',
  });
  writeFileSync(
    join(apple, 'Contents.json'),
    JSON.stringify({ images: [one('AppIcon-light.png'), one('AppIcon-dark.png', 'dark'), one('AppIcon-tinted.png', 'tinted')], info: { author: 'xcode', version: 1 } }, null, 2) + '\n',
  );
}

if (existsSync(android)) {
  const dens = { mdpi: 1, hdpi: 1.5, xhdpi: 2, xxhdpi: 3, xxxhdpi: 4 };
  const fg = (body) => svg(placed(body, 60 * (1024 / 108)), 1024);
  for (const [d, k] of Object.entries(dens)) {
    const dir = join(android, `mipmap-${d}`);
    mkdirSync(dir, { recursive: true });
    await png(fg(inner), Math.round(108 * k), join(dir, 'ic_launcher_foreground.png'), true);
    await png(fg(solid('#FFFFFF')), Math.round(108 * k), join(dir, 'ic_launcher_monochrome.png'), true);
    await png(light, Math.round(48 * k), join(dir, 'ic_launcher.png'));
    await png(svg(`<circle cx="512" cy="512" r="512" fill="${LIGHT}"/>${placed(inner, 1024 * 0.7)}`), Math.round(48 * k), join(dir, 'ic_launcher_round.png'), true);
  }
  const adaptive = `<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
  <background android:drawable="@color/ic_launcher_background"/>
  <foreground android:drawable="@mipmap/ic_launcher_foreground"/>
  <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>
</adaptive-icon>
`;
  mkdirSync(join(android, 'mipmap-anydpi-v26'), { recursive: true });
  writeFileSync(join(android, 'mipmap-anydpi-v26/ic_launcher.xml'), adaptive);
  writeFileSync(join(android, 'mipmap-anydpi-v26/ic_launcher_round.xml'), adaptive);
  writeFileSync(join(android, 'values/ic_launcher_background.xml'), `<?xml version="1.0" encoding="utf-8"?>\n<resources>\n  <color name="ic_launcher_background">${LIGHT}</color>\n</resources>\n`);
}

const ext = join(repo, 'extension/static/icons');
for (const n of [16, 32, 48, 128]) await png(svg(placed(inner, n * 0.92 * (1024 / n), 1024)), n, join(ext, `icon-${n}.png`), true);
writeFileSync(join(repo, 'site/public/favicon.svg'), symbol);

await browser.close();
rmSync(work, { recursive: true, force: true });
console.log('icons written');
