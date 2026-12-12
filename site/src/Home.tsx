import { motion } from "motion/react";
import styled from "styled-components";

import { Link, ease, motionPresets } from "@axolotl/kit";

import { AppIcon, Brand, GITHUB, Icon, Mark, Shot, Wordmark, useL } from "./graphics";
import type { BrandName } from "./brands";
import type { GlyphName } from "./glyphs";
import { PrestoLayout } from "./Layout";

const { rise, enter, item } = motionPresets;

function DownIcon() {
  return (
    <svg className="btn-ico" viewBox="0 0 16 16" aria-hidden="true">
      <path d="M8 2.5v10M3.5 8 8 12.5 12.5 8" />
    </svg>
  );
}

export function PrestoHome() {
  return (
    <PrestoLayout page="home">
      <HeroSection />
      <StorySection />
      <FactsSection />
      <FeelSection />
      <VaultSection />
      <AgentsSection />
      <MoreSection />
      <GetSection />
      <FaqSection />
      <EndingSection />
    </PrestoLayout>
  );
}

const os: [BrandName, string][] = [
  ["apple", "Mac"],
  ["windows", "Windows"],
  ["linux", "Linux"],
  ["android", "Android"],
  ["chrome", "Chrome"],
];

const dock: [string, GlyphName | null][] = [
  ["d-folder", "folder"],
  ["d-globe", "globe"],
  ["d-presto", null],
  ["d-term", "terminal"],
  ["d-gear", "gear"],
];

function HeroSection() {
  const L = useL();
  return (
    <Hero className="hero" aria-labelledby="hero-title">
      <motion.div className="panel hero-intro" {...enter(0)}>
        <AppIcon className="hero-icon" />
        <h1 id="hero-title">
          {L("비밀번호,", "Stop typing")}
          <br />
          {L("이제 안 쳐도 돼요.", "passwords.")}
          <span className="sub">{L("로그인 칸을 누르면 Presto가 채워요.", "Tap the sign-in field and Presto fills it.")}</span>
        </h1>
        <div className="cta">
          <Link className="btn btn-dark btn-lg" href="#download">
            <DownIcon />
            {L("다운로드", "Download")}
          </Link>
          <a className="btn btn-lg" href={GITHUB}>
            GitHub
          </a>
        </div>
        <ul className="os" aria-label={L("지원 기기", "Platforms")}>
          {os.map(([logo, title]) => (
            <li key={title} title={title}>
              <Brand name={logo} />
            </li>
          ))}
        </ul>
      </motion.div>
      <motion.figure className="panel hero-stage" {...enter(1)}>
        <Shot name="app" className="window" alt={L("Presto Mac 앱: 항목 목록과 GitHub 로그인", "The Presto Mac app: the item list and a GitHub login")} />
        <div className="dock" aria-hidden="true">
          {dock.map(([cls, glyph]) => (
            <span key={cls} className={`dock-app ${cls}`}>
              {glyph ? <Icon name={glyph} className="dock-ico" /> : <Mark />}
            </span>
          ))}
          <span className="dock-sep" />
          <span className="dock-app d-trash">
            <Icon name="trash" className="dock-ico" />
          </span>
        </div>
      </motion.figure>
      <motion.figure className="panel hero-phone" {...enter(2)}>
        <div className="phone">
          <div className="phone-screen">
            <Shot name="phone" className="screen" alt={L("iPhone의 Presto: 항목 목록", "Presto on iPhone: the item list")} />
            <span className="status" aria-hidden="true">
              <b>9:41</b>
              <i className="island" />
              <span className="sb">
                <svg viewBox="0 0 18 12">
                  <rect x="0" y="8" width="3" height="4" rx="1" />
                  <rect x="5" y="5.5" width="3" height="6.5" rx="1" />
                  <rect x="10" y="3" width="3" height="9" rx="1" />
                  <rect x="15" y="0" width="3" height="12" rx="1" />
                </svg>
                <svg viewBox="0 0 27 13">
                  <rect x="0.5" y="0.5" width="23" height="12" rx="3.5" fill="none" stroke="currentColor" opacity="0.4" />
                  <rect x="2" y="2" width="18" height="9" rx="2" />
                  <rect x="24.5" y="4.5" width="2" height="4" rx="1" opacity="0.4" />
                </svg>
              </span>
            </span>
            <span className="home-bar" aria-hidden="true" />
          </div>
        </div>
      </motion.figure>
    </Hero>
  );
}

const Hero = styled.section`
  && { display: grid; grid-template-columns: minmax(400px, 0.3fr) minmax(0, 1fr) minmax(270px, 0.26fr); gap: var(--gap); height: min(calc(100vh - 2 * var(--gap)), 800px); min-height: 620px; margin-bottom: var(--gap); }
  .panel { margin: 0; }
  .hero-intro { display: flex; flex-direction: column; justify-content: flex-end; gap: 28px; padding: 40px; }
  .hero-icon { width: 80px; height: 80px; }
  h1 { font-family: var(--display); font-size: clamp(30px, 2.5vw, 42px); line-height: 1.1; letter-spacing: -0.035em; font-weight: 600; }
  [data-lang="ko"] & h1 { line-height: 1.22; letter-spacing: -0.025em; }
  h1 .sub { display: block; margin-top: 4px; color: var(--ink-3); font-weight: 500; }
  .os { display: flex; gap: 20px; color: var(--ink-2); }
  .os .logo { width: 19px; height: 19px; fill: currentColor; }

  .hero-stage { position: relative; background: var(--stage); }
  .window { position: absolute; left: 9%; top: 12%; width: 122%; }
  .window img { width: 100%; border-radius: 12px; box-shadow: 0 0 0 0.5px var(--win-edge), 0 40px 80px -30px rgb(20 30 60 / 0.5), 0 12px 24px -12px rgb(20 30 60 / 0.3); }
  .dock { position: absolute; left: 50%; bottom: 16px; z-index: 2; display: flex; align-items: center; gap: 7px; padding: 6px; border-radius: 19px; transform: translateX(-50%); background: rgb(255 255 255 / 0.32); -webkit-backdrop-filter: blur(22px) saturate(1.7); backdrop-filter: blur(22px) saturate(1.7); box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.55), 0 12px 30px -12px rgb(20 30 60 / 0.35); }
  .dock-app { position: relative; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 22.5%; box-shadow: inset 0 0 0 0.5px rgb(0 0 0 / 0.08), 0 2px 5px rgb(0 0 0 / 0.12); }
  .dock-ico { width: 24px; height: 24px; stroke-width: 1.7; }
  .d-folder { background: linear-gradient(180deg, #6cc4ff, #2f8ef0); color: #fff; }
  .d-globe { background: linear-gradient(180deg, #ffffff, #e9edf2); color: #2f7bf0; }
  .d-presto { background: var(--tile); }
  .d-presto .mark { width: 72%; height: 72%; }
  .d-presto::after { content: ""; position: absolute; bottom: -5px; left: 50%; width: 4px; height: 4px; margin-left: -2px; border-radius: 50%; background: rgb(0 0 0 / 0.55); }
  .d-term { background: linear-gradient(180deg, #3a3c41, #1c1d20); color: #e9eaec; }
  .d-gear { background: linear-gradient(180deg, #d9dbe0, #a9adb5); color: #44474d; }
  .d-trash { background: rgb(255 255 255 / 0.35); color: #5b5f66; box-shadow: none; }
  .dock-sep { width: 1px; height: 34px; margin: 0 2px; background: rgb(0 0 0 / 0.15); }
  [data-scheme="dark"] & .dock { background: rgb(30 32 36 / 0.45); box-shadow: inset 0 0 0 0.5px rgb(255 255 255 / 0.14), 0 12px 30px -12px rgb(0 0 0 / 0.6); }
  [data-scheme="dark"] & .d-presto::after { background: rgb(255 255 255 / 0.7); }
  [data-scheme="dark"] & .dock-sep { background: rgb(255 255 255 / 0.15); }
  [data-scheme="dark"] & .d-trash { background: rgb(255 255 255 / 0.08); color: #b5b8be; }

  .hero-phone { display: grid; place-items: center; padding: 28px; background: var(--stage-2); }
  .phone { width: min(100%, 270px); padding: 9px; border-radius: 48px; background: #101112; box-shadow: inset 0 0 0 1.5px #3b3d41, inset 0 0 0 4px #1d1e20, 0 30px 60px -18px rgb(20 40 30 / 0.55); }
  .phone-screen { position: relative; border-radius: 39px; overflow: hidden; }
  .screen img { width: 100%; height: auto; }
  .status { position: absolute; inset: 0 0 auto; display: flex; align-items: center; justify-content: space-between; height: 40px; padding: 4px 22px 0 30px; color: #000; font: 600 13px/1 var(--font); }
  .island { position: absolute; left: 50%; top: 9px; width: 76px; height: 22px; margin-left: -38px; border-radius: 12px; background: #000; }
  .sb { display: flex; gap: 5px; align-items: center; }
  .sb svg { height: 9.5px; width: auto; fill: currentColor; }
  .home-bar { position: absolute; left: 50%; bottom: 7px; width: 88px; height: 4px; margin-left: -44px; border-radius: 2px; background: #000; opacity: 0.85; }
  [data-scheme="dark"] & .status { color: #fff; }
  [data-scheme="dark"] & .home-bar { background: #fff; }

  @media (max-width: 1180px) {
    && { grid-template-columns: minmax(320px, 0.42fr) minmax(0, 1fr); }
    .hero-phone { display: none; }
  }
  @media (max-width: 960px) {
    && { grid-template-columns: 1fr; height: auto; min-height: 0; }
    .hero-intro { padding: 48px 28px 36px; }
    .hero-stage { aspect-ratio: 1.3; }
    .window { left: 7%; top: 10%; width: 120%; }
    .hero-phone { display: grid; padding: 40px 28px; }
  }
  @media (max-width: 640px) {
    .hero-intro { padding: 40px 22px 32px; }
    .hero-stage { aspect-ratio: 1.05; }
    .window { left: -132%; top: 9%; width: 263%; }
    .dock { gap: 5px; padding: 4px; border-radius: 13px; bottom: 10px; }
    .dock-app { width: 30px; height: 30px; }
    .dock-ico { width: 17px; height: 17px; }
    .dock-sep { height: 24px; }
    .phone { width: 230px; }
  }
`;

function StorySection() {
  const L = useL();
  return (
    <Story {...rise} className="story">
      <p>
        <span className="lead">{L("Presto는 무료 오픈소스 비밀번호 관리자예요.", "Presto is a password manager. It is free and open source.")}</span>{" "}
        {L(
          "브라우저든 앱이든 휴대폰이든 로그인 칸이 보이면 아이디와 비밀번호를 넣어 줘요. 인증 코드와 패스키도요. 금고는 암호화된 파일 하나라서 iCloud Drive나 Google Drive처럼 지금 쓰는 폴더에 두면 돼요.",
          "Wherever a sign-in field shows up, in a browser, an app or on your phone, it puts in your username and password. Codes and passkeys too. Your vault is one encrypted file, so it sits in a folder you already sync, like iCloud Drive or Google Drive.",
        )}
      </p>
      <p>{L("가입할 계정이 없어요. 저희가 돌리는 서버도 없어요.", "There is no account to make, and we run no server.")}</p>
      <div className="tilt" aria-hidden="true">
        <div className="tilt-plane">
          <Shot name="app" className="tilt-soft" alt="" />
          <Shot name="app" className="tilt-sharp" alt="" />
        </div>
      </div>
    </Story>
  );
}

const Story = styled(motion.section)`
  && { position: relative; margin: 0 calc(50% - 50vw) var(--gap); padding: clamp(64px, 8vw, 128px) clamp(20px, 5vw, 88px) 0; overflow: hidden; }
  p { max-width: 31em; font-family: var(--display); font-size: clamp(22px, 2.1vw, 30px); line-height: 1.34; letter-spacing: -0.02em; color: var(--ink-3); }
  [data-lang="ko"] & p { line-height: 1.5; letter-spacing: -0.015em; }
  p + p { margin-top: 20px; }
  .lead { color: var(--ink); }
  .tilt { position: relative; height: clamp(360px, 46vw, 680px); margin: -24px calc(-1 * clamp(20px, 5vw, 88px)) 0; perspective: 1600px; overflow: hidden; -webkit-mask-image: linear-gradient(to bottom, transparent 0, #000 22%); mask-image: linear-gradient(to bottom, transparent 0, #000 22%, #000 70%, transparent 100%); }
  .tilt-plane { position: absolute; left: 50%; top: 42%; width: 1500px; margin-left: -620px; transform: translateY(-30%) rotateX(56deg) rotateZ(-32deg); transform-style: preserve-3d; }
  .tilt-plane picture { display: block; }
  .tilt-plane img { width: 100%; border-radius: 22px; }
  .tilt-sharp { position: absolute; inset: 0; -webkit-mask-image: linear-gradient(100deg, transparent 18%, #000 34%, #000 58%, transparent 76%); mask-image: linear-gradient(100deg, transparent 18%, #000 34%, #000 58%, transparent 76%); }
  .tilt-soft img { filter: blur(5px); opacity: 0.85; }
  @media (max-width: 960px) {
    && { padding-left: max(clamp(20px, 5vw, 88px), env(safe-area-inset-left)); padding-right: max(clamp(20px, 5vw, 88px), env(safe-area-inset-right)); }
  }
  @media (max-width: 640px) {
    .tilt-plane { width: 900px; margin-left: -380px; }
  }
`;

function FactsSection() {
  const L = useL();
  return (
    <Facts {...rise} className="block" aria-label={L("한눈에", "At a glance")}>
      <div>
        <b>{L("0원", "$0")}</b>
        <span>{L("유료 요금제가 없어요. 모든 기능이 무료예요.", "There is no paid plan. Every feature is free.")}</span>
      </div>
      <div>
        <b>{L("0대", "0")}</b>
        <span>{L("저희가 운영하는 서버 수예요.", "Servers we run.")}</span>
      </div>
      <div>
        <b>{L("1개", "1")}</b>
        <span>{L("금고 파일 수예요. 내 클라우드 폴더에 있어요.", "Vault file, kept in your own cloud folder.")}</span>
      </div>
    </Facts>
  );
}

const Facts = styled(motion.section)`
  && { display: grid; grid-template-columns: repeat(3, 1fr); padding-top: 24px; padding-bottom: 24px; }
  div { display: grid; gap: 8px; padding: 8px 32px 8px 0; }
  div + div { padding-left: 32px; border-left: 1px solid var(--line); }
  b { font-family: var(--display); font-size: clamp(44px, 5vw, 72px); line-height: 1; letter-spacing: -0.045em; font-weight: 700; }
  span { color: var(--ink-2); font-size: 16px; max-width: 16em; }
  @media (max-width: 960px) {
    && { grid-template-columns: 1fr; gap: 28px; }
    div + div { padding-left: 0; border-left: 0; padding-top: 28px; border-top: 1px solid var(--line); }
  }
  @media (max-width: 640px) {
    && { padding-top: 16px; padding-bottom: 16px; }
  }
`;

function FeelSection() {
  const L = useL();
  return (
    <Feel {...rise} className="block" id="feel">
      <div className="feature-copy">
        <p className="eyebrow">{L("자동 입력", "Autofill")}</p>
        <h2>
          {L("칸을 누르면", "Tap the field")}
          <br />
          {L("벌써 채워져 있어요.", "and it's already filled.")}
        </h2>
        <p>
          {L(
            "github.com에서 로그인 칸을 누르면 GitHub 항목만 떠요. 새로 만든 비밀번호는 저장하고, 바꾼 비밀번호는 고쳐 둬요. 배송지 주소와 카드 번호도 같은 방식으로 채워요.",
            "Tap the sign-in field on github.com and only your GitHub items show up. New passwords get saved, changed ones get updated. Shipping addresses and card numbers fill the same way.",
          )}
        </p>
      </div>
      <div className="demo-fill" aria-hidden="true">
        <div className="form">
          <span className="form-title">{L("로그인", "Sign in")}</span>
          <span className="form-label">{L("아이디", "Username")}</span>
          <span className="form-input focus">
            <Mark className="form-mark" />
          </span>
          <div className="menu">
            <span className="menu-site">
              <Mark className="menu-mark" />
              github.com
            </span>
            <span className="menu-row on">
              <span className="tile">
                <Brand name="github" className="tile-logo" />
              </span>
              <span>
                <b>GitHub</b>
                <i>mina.park</i>
              </span>
              <em>{L("채우기", "Fill")}</em>
            </span>
            <span className="menu-row">
              <span className="tile">
                <Brand name="github" className="tile-logo" />
              </span>
              <span>
                <b>GitHub (work)</b>
                <i>mina@studio.kr</i>
              </span>
            </span>
            <span className="menu-row">
              <span className="tile">
                <Icon name="wand" className="tile-ico" />
              </span>
              <span>
                <b>{L("비밀번호 생성", "Suggest a password")}</b>
                <i>{L("새 비밀번호 칸 모두 채우기", "Fills every new password field")}</i>
              </span>
            </span>
          </div>
        </div>
      </div>
    </Feel>
  );
}

const Feel = styled(motion.section)`
  && { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 72px; align-items: center; }
  .feature-copy p:not(.eyebrow) { margin-top: 24px; color: var(--ink-2); font-size: 18px; max-width: 26em; }
  .demo-fill { position: relative; display: grid; place-items: center; padding: 40px 0 0; }
  .demo-fill::before { content: ""; position: absolute; inset: -10% -6%; background: radial-gradient(closest-side, rgb(56 239 125 / 0.2), transparent); z-index: -1; }
  .form { position: relative; width: min(100%, 400px); padding: 30px 28px 210px; border-radius: 20px; background: var(--surface); box-shadow: 0 0 0 1px var(--line), 0 40px 80px -40px rgb(0 0 0 / 0.35); }
  .form-title { display: block; font-size: 22px; font-weight: 600; margin-bottom: 18px; }
  .form-label { display: block; font-size: 13px; color: var(--ink-2); margin-bottom: 6px; }
  .form-input { display: flex; justify-content: flex-end; align-items: center; height: 42px; padding: 0 12px; border-radius: 10px; box-shadow: inset 0 0 0 1px var(--line); }
  .form-input.focus { box-shadow: inset 0 0 0 1.5px #67c3ce, 0 0 0 4px rgb(103 195 206 / 0.2); }
  .form-mark { width: 16px; height: 18px; }
  .menu { position: absolute; left: 24px; right: -40px; top: 142px; padding: 6px; border-radius: 14px; background: var(--surface); box-shadow: 0 0 0 0.5px rgb(0 0 0 / 0.14), 0 24px 48px -14px rgb(0 0 0 / 0.35); }
  .menu-site { display: flex; align-items: center; gap: 6px; padding: 6px 8px 8px; font-size: 12px; color: var(--ink-3); }
  .menu-mark { width: 12px; height: 14px; }
  .menu-row { display: flex; align-items: center; gap: 10px; padding: 7px 8px; border-radius: 9px; font-size: 13px; }
  .menu-row.on { background: var(--panel); }
  .menu-row > span:nth-child(2) { flex: 1; display: grid; }
  .menu-row b { font-weight: 500; }
  .menu-row i { font-style: normal; color: var(--ink-2); font-size: 12px; }
  .menu-row em { font-style: normal; font-size: 12px; color: var(--ink-2); }
  @media (max-width: 960px) {
    && { grid-template-columns: 1fr; gap: 48px; }
  }
  @media (max-width: 640px) {
    .menu { right: -8px; }
  }
`;

function VaultSection() {
  const L = useL();
  return (
    <Vault {...rise} className="block" id="no-server">
      <p className="eyebrow">{L("서버 없음", "No server")}</p>
      <h2>
        {L("금고는 내 클라우드 폴더에 있고,", "Your vault sits in your cloud folder.")}
        <br />
        {L(
          <>
            열 수 있는 건 <span className="nw">내 기기뿐이에요.</span>
          </>,
          <>Only your devices can open it.</>,
        )}
      </h2>
      <p className="vault-lede">
        {L(
          "파일은 올리기 전에 기기에서 먼저 암호화돼요. 그래서 클라우드 회사나 저희가 파일을 가져가도 안은 못 봐요. 비행기 안에서도 다 되고, 노트북과 휴대폰에서 따로 고친 건 항목 단위로 합쳐요.",
          "The file is encrypted on your device before it goes up. If the cloud company or we got hold of it, we still couldn't read it. It all works on a plane, and edits made on your laptop and phone merge item by item.",
        )}
      </p>
      <div className="vault-art" aria-hidden="true">
        <div className="v-side">
          <span className="v-label">{L("내 기기", "Your device")}</span>
          <div className="v-card">
            <span className="tile">
              <Brand name="github" className="tile-logo" />
            </span>
            <span>
              <b>GitHub</b>
              <i>mina.park</i>
            </span>
          </div>
          <div className="v-card">
            <span className="tile">
              <Icon name="wifi" className="tile-ico" />
            </span>
            <span>
              <b>{L("집 와이파이", "Home Wi-Fi")}</b>
              <i>mina-home-5G</i>
            </span>
          </div>
          <div className="v-card">
            <span className="tile">
              <Icon name="card" className="tile-ico" />
            </span>
            <span>
              <b>{L("생활비 카드", "Everyday card")}</b>
              <i>•••• 4242</i>
            </span>
          </div>
        </div>
        <div className="v-wire">
          <span className="v-lock">
            <Icon name="key" className="v-lock-ico" />
          </span>
          <span>XChaCha20-Poly1305</span>
        </div>
        <div className="v-side">
          <span className="v-label">iCloud Drive › Presto</span>
          <div className="v-cipher">
            q8Fz0TnV1kEw9sPaJ3xRm7YcUo2Hd5LgBv6NiQe4ZtWpKy8CfMa1Sr0DjXnL3uGh7RbTq2VwYe9IoPs5AzKx4MdNc1Fj6HlUg8BiOr0Ty3EwQa7Sv2Zm5Xk9Lp4Cn1Rd6Ju8Gh0Fb3Ye7Wt2Mq5Ks9Vx4Nz1Pa6Lc8Jd0Hf3Rg7Tb2
          </div>
          <span className="v-file">k3Jx9aQw2Lm0.presto</span>
        </div>
      </div>
      <p className="clouds">{"iCloud\u00a0Drive\u00a0· Dropbox\u00a0· Google\u00a0Drive\u00a0· OneDrive\u00a0· WebDAV"}</p>
    </Vault>
  );
}

const Vault = styled(motion.section)`
  && { text-align: center; }
  h2 { margin: 0 auto; }
  .vault-lede { margin: 24px auto 0; max-width: 34em; color: var(--ink-2); font-size: 18px; }
  .vault-art { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 28px; margin: 72px auto 0; max-width: 980px; text-align: left; }
  .v-side { display: grid; gap: 8px; }
  .v-label { font-size: 13px; color: var(--ink-3); margin-bottom: 4px; }
  .v-card { display: flex; align-items: center; gap: 12px; padding: 12px 14px; border-radius: 14px; background: var(--surface); box-shadow: 0 0 0 1px var(--line), 0 12px 30px -20px rgb(0 0 0 / 0.3); font-size: 14px; }
  .v-card > span:last-child { display: grid; }
  .v-card b { font-weight: 500; }
  .v-card i { font-style: normal; color: var(--ink-2); font-size: 13px; }
  .v-wire { position: relative; display: grid; justify-items: center; gap: 10px; width: 180px; font: 11.5px var(--mono); color: var(--ink-3); }
  .v-wire::before { content: ""; position: absolute; left: -14px; right: -14px; top: 22px; border-top: 1.5px dashed color-mix(in srgb, var(--ok) 60%, transparent); }
  .v-lock { position: relative; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; background: var(--page); box-shadow: 0 0 0 1.5px var(--ok); color: var(--ok); }
  .v-lock-ico { width: 20px; height: 20px; }
  .v-cipher { padding: 16px; border-radius: 14px; background: var(--panel); font: 12px/1.65 var(--mono); color: var(--ink-3); word-break: break-all; height: 172px; overflow: hidden; -webkit-mask-image: linear-gradient(#000 60%, transparent); mask-image: linear-gradient(#000 60%, transparent); }
  .v-file { font: 12.5px var(--mono); color: var(--ink-2); }
  .clouds { margin-top: 56px; font-size: 14px; color: var(--ink-3); }
  @media (max-width: 960px) {
    .vault-art { grid-template-columns: 1fr; gap: 20px; }
    .v-wire { width: auto; padding: 8px 0; }
    .v-wire::before { left: 50%; right: auto; top: -10px; bottom: -10px; border-top: 0; border-left: 1.5px dashed color-mix(in srgb, var(--ok) 60%, transparent); }
    .v-wire span:last-child { position: relative; background: var(--page); padding: 2px 6px; }
  }
  @media (max-width: 899px) {
    .v-wire { font-size: 12px; }
    .nw { white-space: nowrap; }
    .clouds { text-wrap: balance; }
  }
`;

function AgentsSection() {
  const L = useL();
  const why = L("배포 상태 확인", "check the deploy");
  return (
    <Band {...rise} className="band" id="agents">
      <div className="band-in">
        <div className="agents-copy">
          <p className="eyebrow">{L("AI 에이전트", "AI agents")}</p>
          <h2>
            {L("에이전트가 로그인해도", "Agents can sign in")}
            <br />
            {L("비밀번호는 안 보여요.", "without seeing the password.")}
          </h2>
          <p>
            {L(
              "Claude Code 같은 에이전트가 아는 건 항목 이름과 사이트 주소뿐이에요. 비밀번호는 Presto가 직접 입력해요. 신분증, 계좌, 카드 항목은 처음부터 막혀 있어요.",
              "An agent like Claude Code only learns the item name and the site address. Presto types the password itself. ID, bank account and card items are blocked from the start.",
            )}
          </p>
          <ol className="flow">
            <li>
              <span>1</span>
              {L("에이전트가 GitHub에 로그인하겠다고 요청해요.", "An agent asks to sign in to GitHub.")}
            </li>
            <li>
              <span>2</span>
              {L("Mac에 승인 창이 뜨고, Touch ID로 허락해요.", "Your Mac asks, and you allow it with Touch ID.")}
            </li>
            <li>
              <span>3</span>
              {L("주소가 github.com일 때만 Presto가 채워요.", "Presto fills only if the address is github.com.")}
            </li>
            <li>
              <span>4</span>
              {L("어느 에이전트가 언제, 무슨 일로 썼는지 기록돼요.", "Which agent used it, when and for what is written down.")}
            </li>
          </ol>
          <Link className="more-link" href="/presto/security#agents">
            {L("에이전트가 볼 수 있는 것과 없는 것", "What agents can and cannot see")}
          </Link>
        </div>
        <div className="agents-art" aria-hidden="true">
          <div className="term">
            <div className="term-bar">
              <i />
              <i />
              <i />
              <span>~/code/storefront</span>
            </div>
            <pre>
              <span className="c-dim">›</span>
              {` ${L("배포 상태 확인해줘", "check the deploy")}\n\n`}
              <span className="c-ok">●</span>
              {` Bash(presto fill github --why "${why}")\n  `}
              <span className="c-dim">{`⎿  ${L("Presto에서 승인을 기다리는 중…", "Waiting for approval in Presto…")}`}</span>
              {"\n  "}
              <span className="c-dim">⎿</span>
              {`  {"filled": true, "title": "GitHub"}\n\n`}
              <span className="c-ok">●</span>
              {` ${L("마지막 배포가 성공했어요.", "The last deploy succeeded.")}`}
            </pre>
          </div>
          <motion.div className="ask" initial={{ opacity: 0, y: 16, scale: 0.97 }} whileInView={{ opacity: 1, y: 0, scale: 1 }} viewport={{ once: true }} transition={{ duration: 0.6, delay: 0.35, ease }}>
            <strong>{L("Claude Code의 로그인 요청", "Claude Code wants to sign in")}</strong>
            <span className="ask-item">
              <span className="tile tile-dark">
                <Brand name="github" className="tile-logo" />
              </span>
              <span>
                <b>GitHub</b>
                <i>{why}</i>
              </span>
            </span>
            <span className="ask-note">{L("Claude Code에게 비밀번호는 표시되지 않아요.", "Claude Code never sees the password.")}</span>
            <span className="ask-btns">
              <span className="b">{L("거부", "Deny")}</span>
              <span className="b b-dark">{L("허용", "Allow")}</span>
            </span>
          </motion.div>
        </div>
      </div>
    </Band>
  );
}

const Band = styled(motion.section)`
  && { margin: 0 calc(50% - 50vw); background: #0b0c0e; color: #ececef; }
  [data-scheme="dark"] && { background: linear-gradient(180deg, #111214, #16171a); box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.06), inset 0 -1px 0 rgb(255 255 255 / 0.06); }
  .band-in { display: grid; grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr); gap: 72px; align-items: center; max-width: 1200px; margin: 0 auto; padding: clamp(88px, 10vw, 150px) 32px; }
  h2 { font-family: var(--display); font-size: clamp(30px, 3vw, 44px); line-height: 1.1; letter-spacing: -0.035em; font-weight: 650; }
  [data-lang="ko"] & h2 { line-height: 1.25; letter-spacing: -0.025em; }
  .agents-copy > p:not(.eyebrow) { margin-top: 24px; color: #94969d; font-size: 17px; max-width: 28em; }
  .eyebrow { color: var(--green); }
  .flow { display: grid; gap: 0; margin-top: 36px; border-top: 1px solid rgb(255 255 255 / 0.1); }
  .flow li { display: grid; grid-template-columns: 28px 1fr; gap: 12px; padding: 14px 0; border-bottom: 1px solid rgb(255 255 255 / 0.1); font-size: 16px; }
  .flow span { font: 600 13px/1.6 var(--mono); color: var(--green); }
  .more-link { color: #ececef; }
  .agents-art { position: relative; padding-bottom: 120px; }
  .term { border-radius: 16px; background: #050506; box-shadow: 0 0 0 1px rgb(255 255 255 / 0.08), 0 40px 80px -30px rgb(0 0 0 / 0.8); overflow: hidden; }
  .term-bar { display: flex; align-items: center; gap: 7px; height: 36px; padding: 0 14px; border-bottom: 1px solid rgb(255 255 255 / 0.06); color: #8e9098; font: 12px var(--mono); }
  .term-bar i { width: 11px; height: 11px; border-radius: 50%; background: #3a3c40; }
  .term-bar span { margin-left: 8px; }
  pre { margin: 0; padding: 18px 20px 26px; font-size: 13px; line-height: 1.7; color: #d8dade; white-space: pre-wrap; }
  .c-dim { color: #7b7e86; }
  .c-ok { color: var(--green); }
  .ask { position: absolute; right: -24px; bottom: 0; display: grid; gap: 14px; width: min(84%, 360px); padding: 22px; border-radius: 16px; background: #fff; color: #15171c; font-size: 14px; box-shadow: 0 40px 80px -24px rgb(0 0 0 / 0.8); }
  .ask strong { font-size: 17px; }
  .ask-item { display: flex; align-items: center; gap: 12px; }
  .ask-item > span:last-child { display: grid; }
  .ask-item b { font-weight: 500; }
  .ask-item i { font-style: normal; color: #6e727a; font-size: 13px; }
  .ask-note { color: #6e727a; }
  .ask-btns { display: flex; justify-content: flex-end; gap: 8px; }
  .ask-btns .b { padding: 7px 14px; border-radius: 9px; box-shadow: inset 0 0 0 1px rgb(20 24 40 / 0.14); font-weight: 500; }
  .ask-btns .b-dark { background: #1b1d22; color: #fff; box-shadow: none; }
  @media (max-width: 960px) {
    .band-in { grid-template-columns: 1fr; gap: 48px; padding-left: max(24px, env(safe-area-inset-left)); padding-right: max(24px, env(safe-area-inset-right)); }
    .ask { right: 0; }
  }
  @media (max-width: 640px) {
    .band-in { padding-top: 72px; padding-bottom: 72px; }
    pre { padding: 16px 16px 22px; font-size: 12px; }
    .agents-art { padding-bottom: 0; }
    .ask { position: relative; width: 100%; margin-top: -24px; }
    pre { font-size: 12px; }
  }
`;

function MoreSection() {
  const L = useL();
  const feats: [GlyphName, string, string][] = [
    ["fingerprint", "Touch ID · Face ID", L("평소엔 지문이나 얼굴로 열어요.", "Most days you unlock with a finger or a glance.")],
    ["clock", L("일회용 코드", "One-time codes"), L("2단계 인증 코드도 비밀번호 다음에 바로 넣어요.", "Two-factor codes go in right after the password.")],
    ["passkey", L("패스키", "Passkeys"), L("한 기기에서 만든 패스키를 다른 기기에서도 써요.", "A passkey made on one device works on the others.")],
    ["command", L("빠른 찾기", "Quick access"), L("단축키를 누르고 이름 몇 글자만 치면 찾아요.", "Press the shortcut, type a few letters, done.")],
    ["shieldCheck", L("보안 점검", "Security check"), L("유출됐거나 여러 곳에 쓴 비밀번호를 찾아 줘요.", "Finds passwords that leaked or that you reuse.")],
    ["users", L("공유", "Sharing"), L("와이파이 비밀번호를 가족과 같이 써요.", "Share the Wi-Fi password with your family.")],
    ["download", L("가져오기", "Import"), L("쓰던 앱에서 내보낸 파일을 그대로 넣어요.", "Drop in the export from the app you used before.")],
    ["terminal", "CLI", L("터미널에서 사람과 에이전트가 같은 명령을 써요.", "People and agents use the same commands in a terminal.")],
  ];
  return (
    <More {...rise} className="block">
      <h2>{L("이런 것도 돼요", "It also does these")}</h2>
      <ul className="feats">
        {feats.map(([glyph, title, body], i) => (
          <motion.li key={glyph} {...item(i)}>
            <Icon name={glyph} className="feat-ico" />
            <div>
              <strong>{title}</strong>
              <span>{body}</span>
            </div>
          </motion.li>
        ))}
      </ul>
    </More>
  );
}

const More = styled(motion.section)`
  && { margin-top: 24px; font-size: 16px; }
  .feats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 56px 40px; margin-top: 56px; }
  .feats li { display: grid; gap: 4px; align-content: start; }
  .feats div { display: grid; gap: 4px; }
  .feats strong { margin-top: 14px; font-weight: 600; font-size: 17px; }
  .feats span { color: var(--ink-2); font-size: 15px; }
  .feat-ico { width: 30px; height: 30px; stroke-width: 1.3; color: var(--ink); }
  @media (max-width: 1180px) {
    .feats { grid-template-columns: repeat(2, 1fr); }
  }
  @media (max-width: 640px) {
    .feats { grid-template-columns: 1fr 1fr; gap: 36px 20px; }
  }
`;

function GetSection() {
  const L = useL();
  const app = L("앱", "App");
  const ext = L("확장", "Extension");
  const plats: [BrandName, string, string, boolean][] = [
    ["apple", "Mac", app, true],
    ["windows", "Windows", app, true],
    ["linux", "Linux", app, true],
    ["chrome", "Chrome · Edge", ext, true],
    ["safari", "Safari", ext, true],
    ["firefox", "Firefox", ext, true],
    ["apple", "iPhone · iPad", app, false],
    ["android", "Android", app, false],
  ];
  return (
    <Get {...rise} className="block" id="download">
      <div className="get-copy">
        <p className="eyebrow">{L("출시", "Availability")}</p>
        <h2>{L("아직 만들고 있어요.", "Still being built.")}</h2>
        <p>
          {L(
            "Mac, Windows, Linux 앱과 브라우저 확장이 먼저 나와요. iPhone과 Android 앱은 그다음이에요. 어디서 열어도 같은 금고예요.",
            "The Mac, Windows and Linux apps and the browser extensions come first. iPhone and Android follow. Every one of them opens the same vault.",
          )}
        </p>
        <div className="free">
          <AppIcon className="free-icon" />
          <p>
            <strong>{L("계속 무료예요.", "It stays free.")}</strong>{" "}
            {L(
              "서버 비용이 들지 않아서 구독료를 받을 이유가 없어요. 코드는 MIT 라이선스로 공개해요.",
              "We pay for no servers, so there's nothing to charge a subscription for. The code is MIT licensed.",
            )}{" "}
            <a href={GITHUB}>GitHub</a>
          </p>
        </div>
      </div>
      <ul className="plats">
        {plats.map(([logo, name, kind, first], i) => (
          <motion.li key={name} {...item(i)}>
            <Brand name={logo} className="plat-logo" />
            <strong>{name}</strong>
            <span className="plat-kind">{kind}</span>
            <span className={first ? "plat-when first" : "plat-when"}>{first ? L("먼저 출시", "First") : L("다음", "Next")}</span>
          </motion.li>
        ))}
      </ul>
    </Get>
  );
}

const Get = styled(motion.section)`
  && { display: grid; grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr); gap: 72px; align-items: start; }
  .get-copy > p:not(.eyebrow) { margin-top: 24px; color: var(--ink-2); font-size: 18px; max-width: 26em; }
  .free { display: flex; gap: 18px; align-items: flex-start; margin-top: 48px; padding-top: 28px; border-top: 1px solid var(--line); }
  .free-icon { width: 56px; height: 56px; flex: none; }
  .free p { color: var(--ink-2); font-size: 15.5px; }
  .free strong { color: var(--ink); }
  .free a { color: var(--ink); text-underline-offset: 4px; }
  .plats { display: grid; }
  .plats li { display: grid; grid-template-columns: 22px 1fr auto 6.5em; align-items: center; gap: 14px; padding: 16px 0; border-bottom: 1px solid var(--line); font-size: 16.5px; }
  .plats li:first-child { border-top: 1px solid var(--line); }
  .plats strong { font-weight: 500; }
  .plat-logo { width: 18px; height: 18px; fill: currentColor; }
  .plat-kind { color: var(--ink-3); font-size: 14px; }
  .plat-when { justify-self: end; font-size: 13.5px; color: var(--ink-3); }
  .plat-when.first { color: var(--ok); font-weight: 600; }
  @media (max-width: 960px) {
    && { grid-template-columns: 1fr; gap: 48px; }
    .free a { position: relative; }
    .free a::after { content: ""; position: absolute; inset: min(0px, calc(50% - 22px)); }
  }
  @media (max-width: 640px) {
    .plats li { grid-template-columns: 22px 1fr auto; }
    .plat-kind { display: none; }
  }
`;

function FaqSection() {
  const L = useL();
  const items: [string, string][] = [
    [
      L("금고 비밀번호를 잊어버렸어요.", "I forgot my vault password."),
      L(
        "처음 설정할 때 받은 복구 키(12개 단어)로 금고를 열고 새 비밀번호를 설정하세요. 서버가 없어서 Presto가 대신 재설정할 수 없어요. 복구 키는 종이에 적거나 인쇄해 두세요.",
        "Open your vault with the 12-word recovery key from setup and set a new password. There's no server, so Presto can't reset it for you. Write the recovery key down or print it.",
      ),
    ],
    [
      L("기기를 잃어버렸어요.", "I lost my device."),
      L(
        "금고는 클라우드 폴더와 다른 기기에도 있어요. 새 기기에서 금고 비밀번호와 비밀 키(복구 키트에 있어요)를 입력하거나 복구 키로 여세요. 잃어버린 기기는 잠겨 있어서 다른 사람이 열 수 없어요.",
        "Your vault is also in your cloud folder and on your other devices. On a new device, enter your vault password and secret key (it's in your recovery kit), or use your recovery key. The lost device is locked, so nobody else can open it.",
      ),
    ],
    [
      L("1Password, Bitwarden, Chrome에서 옮길 수 있나요?", "Can I switch from 1Password, Bitwarden or Chrome?"),
      L(
        "네. 쓰던 앱에서 내보낸 파일을 가져오세요. 1Password, Bitwarden, Chrome, Apple 암호 파일을 인식하고, 이미 있는 항목은 건너뛰어요. Presto에서도 CSV나 JSON으로 내보낼 수 있어요.",
        "Yes. Export from your old app and import the file. Presto recognizes files from 1Password, Bitwarden, Chrome, Apple Passwords and more, and skips items you already have. You can export to CSV or JSON too.",
      ),
    ],
    [
      L("인터넷이 없어도 되나요?", "Does it work offline?"),
      L(
        "네. 금고가 기기에도 있어서 잠금 해제, 채우기, 수정 모두 돼요. 다시 연결되면 다른 기기와 동기화해요.",
        "Yes. The vault is on your device, so unlocking, filling and editing all work. Devices sync when you're back online.",
      ),
    ],
    [
      L("Presto가 없어지면 어떻게 돼요?", "What if Presto goes away?"),
      L(
        "운영하는 서버가 없어서 꺼질 것도 없어요. 앱은 계속 동작하고 금고 파일은 내 폴더에 남아요. 코드가 공개돼 있어 누구나 이어서 빌드할 수 있어요.",
        "There's no server to shut down. The apps keep working and the vault file stays in your folder. The code is open, so anyone can keep building it.",
      ),
    ],
  ];
  return (
    <Faq {...rise} className="block" id="faq">
      <h2>{L("자주 묻는 질문", "FAQ")}</h2>
      <div className="faq-list">
        {items.map(([q, a]) => (
          <details key={q}>
            <summary>{q}</summary>
            <p>{a}</p>
          </details>
        ))}
      </div>
    </Faq>
  );
}

const Faq = styled(motion.section)`
  && { max-width: 820px; }
  h2 { text-align: center; margin-bottom: 48px; }
  details { border-top: 1px solid var(--line); }
  details:last-child { border-bottom: 1px solid var(--line); }
  summary { list-style: none; cursor: pointer; padding: 22px 40px 22px 0; font-weight: 600; font-size: 17px; position: relative; }
  summary::-webkit-details-marker { display: none; }
  summary::before, summary::after { content: ""; position: absolute; right: 8px; top: 50%; width: 12px; height: 1.5px; background: var(--ink-3); transition: transform 0.2s ease; }
  summary::after { transform: rotate(90deg); }
  details[open] summary::after { transform: rotate(0deg); }
  details p { padding: 0 40px 24px 0; color: var(--ink-2); font-size: 16px; line-height: 1.7; }
`;

function EndingSection() {
  const L = useL();
  return (
    <Ending {...rise} className="ending" aria-label={L("다운로드", "Download")}>
      <Wordmark className="ending-mark" />
      <p>{L("다음 로그인부터는 안 쳐도 돼요.", "Starting with your next sign-in, skip the typing.")}</p>
      <div className="cta">
        <Link className="btn btn-dark btn-lg" href="#download">
          <DownIcon />
          {L("다운로드", "Download")}
        </Link>
        <Link className="btn btn-lg" href="/presto/security">
          {L("보안 설계", "Security")}
        </Link>
      </div>
    </Ending>
  );
}

const Ending = styled(motion.section)`
  && { position: relative; display: grid; justify-items: center; gap: 22px; padding: clamp(100px, 12vw, 180px) 24px; text-align: center; }
  &&::before { content: ""; position: absolute; left: 50%; top: 50%; width: min(900px, 100%); height: 420px; transform: translate(-50%, -50%); background: radial-gradient(closest-side, rgb(56 239 125 / 0.16), transparent); z-index: -1; }
  .ending-mark { height: 72px; width: auto; color: var(--ink); }
  p { font-size: 20px; color: var(--ink-2); }
  .cta { justify-content: center; margin-top: 10px; }
  @media (max-width: 640px) {
    .ending-mark { height: 52px; }
  }
`;
