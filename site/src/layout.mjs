export const GITHUB = "#";

export const mark = (cls = "mark") => `<svg class="${cls}" viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="7.2" fill="#B8E548"/><rect x=".16" y=".16" width="31.68" height="31.68" rx="7.05" fill="none" stroke="#1E3A12" stroke-opacity=".14" stroke-width=".32"/><g fill="#1E3A12" stroke="#1E3A12" stroke-width="1.1" stroke-linejoin="round"><circle cx="16" cy="12.8" r="4.2"/><path d="M14.37 14.76h3.26l1.4 9.24h-6.06z"/></g></svg>`;

const titles = {
  "index.html": ["Presto: 비밀번호를 안 쳐도 되는 비밀번호 관리자", "Presto: the password manager that types for you"],
  "security.html": ["보안 설계 · Presto", "Security design · Presto"],
};
const descriptions = {
  "index.html": [
    "무료 오픈소스 비밀번호 관리자. 어디서나 자동 입력, 서버도 계정도 없이 내 클라우드 폴더에 종단간 암호화로 저장해요.",
    "A free, open source password manager. Autofill everywhere, no server, no account: your vault sits end-to-end encrypted in your own cloud folder.",
  ],
  "security.html": [
    "Presto의 키 설계, 쓰는 암호, 클라우드와 에이전트가 볼 수 있는 것과 없는 것, 아직 안 된 것.",
    "Presto's key design, the algorithms it uses, what the cloud and AI agents can and cannot see, and what is not done yet.",
  ],
};

export function page({ lang, L, base, file }, body) {
  const other = lang === "ko" ? `${base}en/${file}` : `${base}${file}`;
  const pick = (pair) => (lang === "ko" ? pair[0] : pair[1]);
  const home = `${base}${lang === "en" ? "en/" : ""}`;
  const here = (f) => `${base}${lang === "en" ? "en/" : ""}${f}`;
  return `<!DOCTYPE html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; img-src 'self' data:; base-uri 'none'; form-action 'none'">
<meta name="referrer" content="no-referrer">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#ffffff" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#1a1b19" media="(prefers-color-scheme: dark)">
<title>${pick(titles[file])}</title>
<meta name="description" content="${pick(descriptions[file])}">
<link rel="alternate" hreflang="ko" href="${lang === "ko" ? file : `../${file}`}">
<link rel="alternate" hreflang="en" href="${lang === "en" ? file : `en/${file}`}">
<link rel="icon" href="${base}favicon.svg" type="image/svg+xml">
<link rel="stylesheet" href="${base}assets/style.css">
</head>
<body>
<a class="skip" href="#main">${L("본문으로", "Skip to content")}</a>
<header class="top">
  <div class="wrap top-in">
    <a class="brand" href="${home === "" ? "./" : home}" aria-label="Presto">${mark()}<span>Presto</span></a>
    <nav class="nav" aria-label="${L("사이트", "Site")}">
      <a href="${here("security.html")}"${file === "security.html" ? ' aria-current="page"' : ""}>${L("보안", "Security")}</a>
      <a class="nav-faq" href="${here("index.html")}#faq">${L("자주 묻는 질문", "FAQ")}</a>
      <a href="${GITHUB}">GitHub</a>
      <a class="lang" href="${other}" hreflang="${lang === "ko" ? "en" : "ko"}" lang="${lang === "ko" ? "en" : "ko"}">${lang === "ko" ? "English" : "한국어"}</a>
    </nav>
  </div>
</header>
<main id="main">
${body}
</main>
<footer class="foot">
  <div class="wrap foot-in">
    <div class="foot-brand">${mark()}<div><strong>Presto</strong><p>${L("무료 오픈소스 비밀번호 관리자. MIT 라이선스.", "A free, open source password manager. MIT licensed.")}</p></div></div>
    <nav class="foot-nav" aria-label="${L("바닥글", "Footer")}">
      <a href="${here("index.html")}#download">${L("받기", "Download")}</a>
      <a href="${here("security.html")}">${L("보안", "Security")}</a>
      <a href="${here("index.html")}#faq">${L("자주 묻는 질문", "FAQ")}</a>
      <a href="${GITHUB}">GitHub</a>
      <a href="${other}" hreflang="${lang === "ko" ? "en" : "ko"}" lang="${lang === "ko" ? "en" : "ko"}">${lang === "ko" ? "English" : "한국어"}</a>
    </nav>
    <p class="foot-note">${L(
      "이 사이트는 Presto의 하나뿐인 서버예요. 쿠키도, 추적도, 외부 글꼴도 없어요.",
      "This site is the only server Presto has. No cookies, no trackers, no outside fonts."
    )}</p>
  </div>
</footer>
</body>
</html>
`;
}
