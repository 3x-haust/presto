import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { brands } from "./brands.mjs";

export const GITHUB = "#";

const here = dirname(fileURLToPath(import.meta.url));
const wordmarkSource = readFileSync(join(here, "..", "..", "desktop", "src", "assets", "wordmark.svg"), "utf8");
const symbol = readFileSync(join(here, "..", "..", "desktop", "src", "assets", "symbol.svg"), "utf8");
const iconSource = readFileSync(join(here, "..", "..", "desktop", "src", "components", "Icon.svelte"), "utf8");
const glyphs = Object.fromEntries([...iconSource.matchAll(/^\s+(\w+): '(.+)',$/gm)].map((m) => [m[1], m[2]]));

let marks = 0;
export const mark = (cls = "mark") => {
  const id = `sym${++marks}`;
  return symbol
    .replace(/<svg [^>]*>/, `<svg class="${cls}" viewBox="0 0 695 799" aria-hidden="true">`)
    .replaceAll("presto-sym", id)
    .replace(/\n\s*/g, "");
};

const WORD_GAP = 18;

export const wordmark = (cls = "wordmark") => {
  const id = `wm${++marks}`;
  const svg = wordmarkSource
    .replace(/<svg [^>]*>/, `<svg class="${cls}" viewBox="0 0 ${338 + WORD_GAP} 104" role="img" aria-label="Presto">`)
    .replaceAll("paint0_linear_104_266", id)
    .replace(/\n\s*/g, "");
  const letters = svg.match(/<path [^>]*fill="white"[^>]*\/>/g).join("").replaceAll('fill="white"', 'fill="currentColor"');
  return svg
    .replace(/<path [^>]*fill="white"[^>]*\/>/g, "")
    .replace("<defs>", `<g transform="translate(${WORD_GAP} 0)">${letters}</g><defs>`);
};

export const appIcon = (cls = "") => `<span class="appicon ${cls}">${mark()}</span>`;

export const icon = (name, cls = "ico") => {
  const body = glyphs[name];
  if (!body) throw new Error(`no icon ${name}`);
  return `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true">${body}</svg>`;
};

export const brand = (name, cls = "logo") =>
  `<svg class="${cls}" viewBox="0 0 24 24" aria-hidden="true"><path d="${brands[name]}"/></svg>`;

const titles = {
  "index.html": ["Presto: 무료 오픈소스 비밀번호 관리자", "Presto: free, open source password manager"],
  "security.html": ["보안 설계 · Presto", "Security design · Presto"],
};
const descriptions = {
  "index.html": [
    "무료 오픈소스 비밀번호 관리자. 어디서나 자동 입력하고, 서버나 계정 없이 내 클라우드 폴더에 종단간 암호화해 저장해요.",
    "A free, open source password manager. Autofill everywhere, no server, no account: your vault sits end-to-end encrypted in your own cloud folder.",
  ],
  "security.html": [
    "Presto의 키 설계, 암호 알고리즘, 클라우드와 에이전트가 볼 수 있는 것과 없는 것, 아직 안 된 것.",
    "Presto's key design, the algorithms it uses, what the cloud and AI agents can and cannot see, and what is not done yet.",
  ],
};

export function page({ lang, L, base, file }, body) {
  const other = lang === "ko" ? `${base}en/${file}` : `${base}${file}`;
  const pick = (pair) => (lang === "ko" ? pair[0] : pair[1]);
  const home = `${base}${lang === "en" ? "en/" : ""}`;
  const to = (f) => `${base}${lang === "en" ? "en/" : ""}${f}`;
  const otherLang = `href="${other}" hreflang="${lang === "ko" ? "en" : "ko"}" lang="${lang === "ko" ? "en" : "ko"}"`;
  return `<!DOCTYPE html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'">
<meta name="referrer" content="no-referrer">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#0b0c0e" media="(prefers-color-scheme: dark)">
<title>${pick(titles[file])}</title>
<meta name="description" content="${pick(descriptions[file])}">
<link rel="alternate" hreflang="ko" href="${lang === "ko" ? file : `../${file}`}">
<link rel="alternate" hreflang="en" href="${lang === "en" ? file : `en/${file}`}">
<link rel="icon" href="${base}favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="${base}assets/style.css">
</head>
<body${file === "index.html" ? ' class="home"' : ""}>
<a class="skip" href="#main">${L("본문 바로가기", "Skip to content")}</a>
<header class="top">
  <div class="top-in">
    <a class="brand" href="${home === "" ? "./" : home}">${wordmark()}</a>
    <nav class="nav" aria-label="${L("사이트", "Site")}">
      <a href="${to("security.html")}"${file === "security.html" ? ' aria-current="page"' : ""}>${L("보안", "Security")}</a>
      <a class="nav-faq" href="${to("index.html")}#faq">${L("자주 묻는 질문", "FAQ")}</a>
      <a class="nav-gh" href="${GITHUB}">GitHub</a>
      <a class="lang" ${otherLang}>${lang === "ko" ? "EN" : "한국어"}</a>
      <a class="btn btn-dark btn-sm" href="${to("index.html")}#download">${L("다운로드", "Download")}</a>
    </nav>
  </div>
</header>
<main id="main">
${body}
</main>
<footer class="foot">
  <a class="foot-brand" href="${home === "" ? "./" : home}">${wordmark()}</a>
  <nav class="foot-nav" aria-label="${L("바닥글", "Footer")}">
    <a href="${to("security.html")}">${L("보안 설계", "Security")}</a>
    <a href="${to("index.html")}#faq">${L("자주 묻는 질문", "FAQ")}</a>
    <a href="${GITHUB}">GitHub</a>
    <a ${otherLang}>${lang === "ko" ? "English" : "한국어"}</a>
  </nav>
  <p class="foot-note">${L(
    "MIT 라이선스. 이 사이트가 Presto의 유일한 서버예요. 쿠키, 추적, 외부 글꼴이 없어요.",
    "MIT licensed. This site is Presto's only server. No cookies, trackers or outside fonts."
  )}</p>
</footer>
</body>
</html>
`;
}
