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

const pathD = inner.match(/ d="([^"]+)"/)[1];
const stops = [...inner.matchAll(/<stop(?: offset="([\d.]+)")? stop-color="(#[0-9A-Fa-f]{6})"/g)].map((m) => [Number(m[1] ?? 0), m[2]]);
const [gy1, gy2] = [inner.match(/y1="([-\d.]+)"/)[1], inner.match(/y2="([-\d.]+)"/)[1]].map(Number);

function commands(d) {
  const out = [];
  const re = /([MLHVCZ])([^MLHVCZ]*)/g;
  let m;
  let x = 0;
  let y = 0;
  while ((m = re.exec(d))) {
    const n = (m[2].match(/-?\d*\.?\d+(?:e-?\d+)?/g) ?? []).map(Number);
    if (m[1] === 'M' || m[1] === 'L') {
      for (let i = 0; i < n.length; i += 2) out.push([i === 0 ? m[1] : 'L', (x = n[i]), (y = n[i + 1])]);
    } else if (m[1] === 'H') for (const v of n) out.push(['L', (x = v), y]);
    else if (m[1] === 'V') for (const v of n) out.push(['L', x, (y = v)]);
    else if (m[1] === 'C') {
      for (let i = 0; i < n.length; i += 6) {
        out.push(['C', ...n.slice(i, i + 6)]);
        x = n[i + 4];
        y = n[i + 5];
      }
    } else out.push(['Z']);
  }
  return out;
}

const f = (v) => Number(v.toFixed(2));
const swiftLines = commands(pathD).map(([c, ...n]) => {
  const p = (i) => `q(${f(n[i])}, ${f(n[i + 1])})`;
  if (c === 'M') return `        p.move(to: ${p(0)})`;
  if (c === 'L') return `        p.addLine(to: ${p(0)})`;
  if (c === 'C') return `        p.addCurve(to: ${p(4)}, control1: ${p(0)}, control2: ${p(2)})`;
  return '        p.closeSubpath()';
});
const hex = (h) => `0x${h.slice(1).toUpperCase()}`;
const ios = join(repo, 'mobile/ios/Shared/UI/Symbol.swift');
if (existsSync(dirname(ios))) {
  writeFileSync(
    ios,
    `import SwiftUI

struct PrestoSymbolShape: Shape {
    static let size = CGSize(width: ${sw}, height: ${sh})

    func path(in r: CGRect) -> Path {
        let k = min(r.width / Self.size.width, r.height / Self.size.height)
        let ox = r.midX - Self.size.width * k / 2, oy = r.midY - Self.size.height * k / 2
        func q(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: ox + x * k, y: oy + y * k) }
        var p = Path()
${swiftLines.join('\n')}
        return p
    }
}

struct PrestoSymbol: View {
    var mono: Color?

    var body: some View {
        if let mono {
            PrestoSymbolShape().fill(mono)
        } else {
            PrestoSymbolShape().fill(LinearGradient(
                stops: [${stops.map(([o, c]) => `.init(color: Color(Theme.rgb(${hex(c)})), location: ${(o * (gy2 - gy1) / (gy2 - gy1)).toFixed(2)})`).join(', ')}],
                startPoint: UnitPoint(x: 0.5, y: ${f(gy1 / sh)}), endPoint: UnitPoint(x: 0.5, y: ${f(gy2 / sh)})))
        }
    }
}
`,
  );
}

const drawables = join(repo, 'mobile/android/autofill/src/main/res/drawable');
if (existsSync(drawables)) {
  const gradient = `<aapt:attr name="android:fillColor"><gradient android:type="linear" android:startX="${f(sw / 2)}" android:startY="${f(gy1)}" android:endX="${f(sw / 2)}" android:endY="${f(gy2)}">${stops.map(([o, c]) => `<item android:offset="${o}" android:color="#FF${c.slice(1).toUpperCase()}"/>`).join('')}</gradient></aapt:attr>`;
  const vector = (side, body) => `<?xml version="1.0" encoding="utf-8"?>
<vector xmlns:android="http://schemas.android.com/apk/res/android" xmlns:aapt="http://schemas.android.com/aapt"
    android:width="24dp" android:height="24dp" android:viewportWidth="${side}" android:viewportHeight="${side}">
${body}
</vector>
`;
  const symbolAt = (side, height) => {
    const k = height / sh;
    return `    <group android:translateX="${f((side - sw * k) / 2)}" android:translateY="${f((side - sh * k) / 2)}" android:scaleX="${k.toFixed(5)}" android:scaleY="${k.toFixed(5)}">
        <path android:pathData="${pathD}">${gradient}</path>
    </group>`;
  };
  writeFileSync(join(drawables, 'presto_mark.xml'), vector(1024, symbolAt(1024, 1000)));
  writeFileSync(
    join(drawables, 'presto_icon.xml'),
    vector(1024, `    <path android:fillColor="@color/presto_icon_tile" android:pathData="M230,0 H794 A230,230 0 0 1 1024,230 V794 A230,230 0 0 1 794,1024 H230 A230,230 0 0 1 0,794 V230 A230,230 0 0 1 230,0 Z"/>
${symbolAt(1024, 1024 * FILL)}`),
  );
}

const cliMark = join(repo, 'cli/src/mark.rs');
if (existsSync(dirname(cliMark))) {
  const rows = 12;
  const h = rows * 2;
  const w = Math.round((h * sw) / sh);
  await page.setViewportSize({ width: w, height: h });
  await page.setContent(`<html><body style="margin:0;background:transparent">${svg(inner, 0).replace(/<svg [^>]*>/, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${sw} ${sh}" width="${w}" height="${h}" style="display:block">`)}</body></html>`);
  const px = await page.evaluate(async ({ w, h }) => {
    const el = document.querySelector('svg');
    const img = new Image();
    img.src = 'data:image/svg+xml,' + encodeURIComponent(new XMLSerializer().serializeToString(el));
    await img.decode();
    const c = document.createElement('canvas');
    c.width = w;
    c.height = h;
    const g = c.getContext('2d');
    g.drawImage(img, 0, 0, w, h);
    return Array.from(g.getImageData(0, 0, w, h).data);
  }, { w, h });
  const at = (x, y) => {
    const i = (y * w + x) * 4;
    return px[i + 3] >= 110 ? `Some((${px[i]}, ${px[i + 1]}, ${px[i + 2]}))` : 'None';
  };
  const lines = [];
  for (let r = 0; r < rows; r++) {
    const cells = [];
    for (let x = 0; x < w; x++) cells.push(`(${at(x, r * 2)}, ${at(x, r * 2 + 1)})`);
    lines.push(`    &[${cells.join(', ')}],`);
  }
  writeFileSync(
    cliMark,
    `pub type Rgb = (u8, u8, u8);\n\n#[rustfmt::skip]\npub const MARK: &[&[(Option<Rgb>, Option<Rgb>)]] = &[\n${lines.join('\n')}\n];\n`,
  );
}

await browser.close();
rmSync(work, { recursive: true, force: true });
console.log('icons written');
