import { motion, useReducedMotion, useScroll, useTransform } from "motion/react";
import { useEffect, useState, type FocusEvent, type ReactNode } from "react";
import styled, { createGlobalStyle, useTheme } from "styled-components";

import { fonts, Legal, Link, Socials, useRoute, usePrefs } from "@axolotl/kit";

import { presto, prestoCss } from "./design";
import { GITHUB, Wordmark, useL, useLang } from "./graphics";

export type PageName = "home" | "security";


function useInitialHash() {
  useEffect(() => {
    const hash = useRoute.getState().hash;
    if (hash.length > 1) requestAnimationFrame(() => document.getElementById(decodeURIComponent(hash.slice(1)))?.scrollIntoView());
  }, []);
}

export function PrestoLayout({ page, children }: { page: PageName; children: ReactNode }) {
  const scheme = useTheme().scheme;
  const lang = useLang();
  const L = useL();
  const setLang = usePrefs((s) => s.setLang);
  const other = lang === "ko" ? "en" : "ko";
  const home = page === "home";
  useInitialHash();

  return (
    <Root data-scheme={scheme} data-lang={lang} data-home={home ? "" : undefined}>
      <PageStyle $scheme={scheme} $lang={lang} />
      <Link className="skip" href="#main">
        {L("본문 바로가기", "Skip to content")}
      </Link>
      <Top home={home}>
        <div className="top-in">
          <Link className="brand" href="/presto">
            <Wordmark />
          </Link>
          <nav className="nav" aria-label={L("사이트", "Site")}>
            <Link href="/presto/security" aria-current={page === "security" ? "page" : undefined}>
              {L("보안", "Security")}
            </Link>
            <Link className="nav-faq" href="/presto#faq">
              {L("자주 묻는 질문", "FAQ")}
            </Link>
            <a className="nav-gh" href={GITHUB}>
              GitHub
            </a>
            <button type="button" className="lang" lang={other} onClick={() => setLang(other)}>
              {lang === "ko" ? "EN" : "한국어"}
            </button>
            <Link className="btn btn-dark btn-sm" href="/presto#download">
              {L("다운로드", "Download")}
            </Link>
          </nav>
        </div>
      </Top>
      <main id="main">{children}</main>
      <footer className="foot">
        <div className="foot-main">
          <Link className="foot-brand" href="/presto">
            <Wordmark />
          </Link>
          <nav className="foot-nav" aria-label={L("바닥글", "Footer")}>
            <Link href="/presto/security">{L("보안 설계", "Security")}</Link>
            <Link href="/presto#faq">{L("자주 묻는 질문", "FAQ")}</Link>
            <a href={GITHUB}>{L("소스 코드", "Source code")}</a>
            <button type="button" lang={other} onClick={() => setLang(other)}>
              {lang === "ko" ? "English" : "한국어"}
            </button>
          </nav>
          <p className="foot-note">
            {L(
              "MIT 라이선스. 이 사이트는 쿠키와 외부 글꼴을 쓰지 않아요. 방문 수와 다운로드 버튼 누른 수만 PostHog로 익명으로 세요. 앱은 아무것도 보내지 않아요.",
              "MIT licensed. This site uses no cookies or outside fonts. It counts visits and download clicks anonymously with PostHog. The app sends nothing.",
            )}{" "}
            <Link className="foot-made" href="/">
              {L("아홀로틀이 만들어요", "Made by Axolotl")}
            </Link>
          </p>
          <Legal lang={lang} />
        </div>
        <Socials />
      </footer>
    </Root>
  );
}

function Top({ home, children }: { home: boolean; children: ReactNode }) {
  const { scrollY } = useScroll();
  const opacity = useTransform(scrollY, [40, 220], [0, 1]);
  const y = useTransform(scrollY, [40, 220], ["-100%", "0%"]);
  const visibility = useTransform(scrollY, (v) => (v > 40 ? "visible" : "hidden"));
  const reduce = useReducedMotion();
  const [focused, setFocused] = useState(false);
  const still = !home || reduce || focused;
  const leave = (e: FocusEvent<HTMLElement>) => {
    if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setFocused(false);
  };

  return (
    <motion.header
      className="top"
      style={{ opacity: still ? 1 : opacity, y: still ? 0 : y, visibility: still ? "visible" : visibility }}
      onFocus={() => setFocused(true)}
      onBlur={leave}
    >
      {children}
    </motion.header>
  );
}

const PageStyle = createGlobalStyle<{ $scheme: "light" | "dark"; $lang: "ko" | "en" }>`
  html, body { overflow-x: clip; }
  html body {
    background: ${(p) => presto[p.$scheme].page};
    color: ${(p) => presto[p.$scheme].ink};
    font: 16px/1.55 ${fonts.text};
    text-rendering: optimizeLegibility;
    word-break: ${(p) => (p.$lang === "ko" ? "keep-all" : "normal")};
    overflow-wrap: ${(p) => (p.$lang === "ko" ? "anywhere" : "normal")};
  }
`;

const Root = styled.div`
  ${prestoCss}

  color: var(--ink);
  font: 16px/1.55 var(--font);
  text-rendering: optimizeLegibility;

  h1, h2, h3 { margin: 0; font-weight: 600; text-wrap: balance; }
  p { margin: 0; text-wrap: pretty; }
  a { color: inherit; text-decoration: underline; }
  a:focus-visible, summary:focus-visible, button:focus-visible { outline: 2px solid #67c3ce; outline-offset: 3px; border-radius: 8px; }
  strong, b { font-weight: 600; }
  ul, ol { margin: 0; padding: 0; list-style: none; }
  code, pre { font-family: var(--mono); }
  img { display: block; max-width: 100%; height: auto; }

  .skip { position: absolute; left: -999px; top: 8px; background: var(--ink); color: var(--page); padding: 8px 12px; border-radius: 8px; z-index: 10; }
  .skip:focus { left: 8px; }
  .wrap { max-width: 1120px; margin: 0 auto; padding: 0 24px; }
  .narrow { max-width: 760px; }

  .top { position: sticky; top: 0; z-index: 20; background: color-mix(in srgb, var(--page) 84%, transparent); backdrop-filter: saturate(1.5) blur(16px); -webkit-backdrop-filter: saturate(1.5) blur(16px); }
  .top-in { display: flex; align-items: center; justify-content: space-between; max-width: 1360px; height: 64px; margin: 0 auto; padding: 0 36px; }
  .brand { display: inline-flex; color: var(--ink); }
  .wordmark { display: block; height: 26px; width: auto; }
  .nav { display: flex; align-items: center; gap: 2px; }
  .nav a:not(.btn), .nav .lang { text-decoration: none; font-size: 14.5px; padding: 6px 11px; border-radius: 9px; color: var(--ink-2); }
  .nav .lang { margin: 0; border: 0; background: none; font-family: inherit; font-weight: inherit; line-height: inherit; cursor: pointer; }
  .nav a:not(.btn):hover, .nav .lang:hover, .nav a[aria-current] { color: var(--ink); background: var(--btn); }
  .nav .btn { margin-left: 10px; }

  &[data-home] .top { position: fixed; inset: 0 0 auto; }
  &[data-home] main { padding-top: var(--gap); }

  .btn { display: inline-flex; align-items: center; gap: 8px; height: 42px; padding: 0 20px; border-radius: 999px; background: var(--btn); color: var(--ink); font-size: 15px; font-weight: 600; text-decoration: none; white-space: nowrap; transition: background 0.15s; }
  .btn:hover { background: var(--btn-hover); }
  .btn-dark { background: var(--ink); color: var(--panel); }
  .btn-dark:hover { background: color-mix(in srgb, var(--ink) 85%, var(--panel)); }
  .btn-sm { height: 34px; padding: 0 15px; font-size: 14px; }
  .btn-lg { height: 48px; padding: 0 22px; font-size: 16.5px; }
  .btn-ico { width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .cta { display: flex; flex-wrap: wrap; gap: 8px; }

  main { max-width: 1360px; margin: 0 auto; padding: 0 16px; isolation: isolate; }
  .panel { position: relative; border-radius: var(--r); background: var(--panel); overflow: hidden; }
  .panel h2 { font-family: var(--display); font-size: clamp(28px, 2.8vw, 40px); line-height: 1.18; letter-spacing: -0.03em; }
  &[data-lang="ko"] .panel h2 { line-height: 1.3; letter-spacing: -0.02em; }

  .appicon { display: grid; place-items: center; width: 64px; height: 64px; border-radius: 22.5%; background: var(--tile); box-shadow: var(--tile-edge), 0 10px 24px -10px rgb(16 21 19 / 0.35); }
  .appicon .mark { width: 72%; height: 72%; }

  .block { max-width: 1200px; margin: 0 auto; padding: clamp(80px, 10vw, 150px) 32px; }
  .block h2 { font-family: var(--display); font-size: clamp(32px, 3.6vw, 52px); line-height: 1.1; letter-spacing: -0.035em; font-weight: 650; }
  &[data-lang="ko"] .block h2 { line-height: 1.25; letter-spacing: -0.025em; }
  .eyebrow { margin-bottom: 18px; font-size: 14px; font-weight: 600; color: var(--ok); }
  .more-link { display: inline-block; margin-top: 28px; font-size: 15px; color: inherit; text-underline-offset: 5px; }

  .tile { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 8px; background: var(--tile); box-shadow: var(--tile-edge); color: var(--ink); flex: none; }
  .tile-logo { width: 17px; height: 17px; fill: currentColor; }
  .tile-ico { width: 17px; height: 17px; }
  .tile-dark { background: #15171c; color: #fff; box-shadow: none; }
  .ico, .feat-ico, .tile-ico, .v-lock-ico { fill: none; stroke: currentColor; stroke-width: 1.5; }

  .foot { display: grid; grid-template-columns: 1fr auto; gap: 40px 64px; width: calc(100% - 104px); max-width: 1256px; margin: 0 auto; padding: 56px 0 64px; border-top: 1px solid var(--line); color: var(--ink); }
  .foot-main { display: grid; align-content: start; gap: 22px; min-width: 0; }
  .foot-brand { display: inline-flex; justify-self: start; color: var(--ink); }
  .foot-brand .wordmark { height: 22px; }
  .foot-nav { display: flex; flex-wrap: wrap; gap: 4px 24px; font-size: 14px; }
  .foot-nav a, .foot-nav button { color: var(--ink-2); text-decoration: none; }
  .foot-nav button { margin: 0; padding: 0; border: 0; background: none; font: inherit; cursor: pointer; }
  .foot-nav a:hover, .foot-nav button:hover { color: var(--ink); }
  .foot-note { max-width: 640px; margin: 0; color: var(--ink-3); font-size: 13px; line-height: 1.6; }
  .foot-made { margin-left: 4px; color: var(--ink-2); text-underline-offset: 3px; }
  .foot-made:hover { color: var(--ink); }

  @media (max-width: 960px) {
    .top-in { padding: 0 20px; }
    .nav .nav-faq, .nav .nav-gh { display: none; }
    .block { padding-left: 24px; padding-right: 24px; }
    .foot { grid-template-columns: 1fr; gap: 32px; width: calc(100% - 56px); padding: 40px 0 48px; }
    .foot-nav { justify-content: flex-start; }
  }
  @media (max-width: 640px) {
    --r: 22px;
    --gap: 8px;
    main { padding: 0 8px; }
    .wrap { padding: 0 20px; }
    .nav .lang { display: none; }
    .wordmark { height: 22px; }
    .block { padding: 72px 16px; }
  }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after { animation: none !important; transition: none !important; }
  }
`;
