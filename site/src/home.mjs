import { GITHUB, mark } from "./layout.mjs";

const icon = (d) => `<svg class="feat-ico" viewBox="0 0 24 24" aria-hidden="true">${d}</svg>`;
const icons = {
  fill: '<rect x="3" y="6" width="18" height="12" rx="2.5"/><path d="M7 12h.01M10.5 12h.01M14 12h.01M17.5 10v4"/>',
  code: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/>',
  passkey: '<circle cx="9" cy="8" r="3.5"/><path d="M3.5 19.5c.4-3 2.6-5 5.5-5 1 0 1.9.2 2.7.6"/><circle cx="17" cy="12.5" r="2.6"/><path d="M17 15.1v5.4M17 18h2"/>',
  touch: '<path d="M8 6.2A7 7 0 0 1 19 12v1.5M5 10a7 7 0 0 1 1.3-2.4M5 13.5V12M8.5 18.5c.7-1.5 1-3.4 1-6.5a2.5 2.5 0 0 1 5 0v1c0 2.5-.4 4.6-1.2 6.5M12 12v1c0 2.6-.5 4.8-1.5 6.5M16.8 16.5c-.2 1.2-.5 2.3-.9 3.2"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m20 20-4.4-4.4"/>',
};

const shot = (img, name, L, alt, w, h, cls) =>
  `<picture class="${cls}"><source srcset="${img}/${name}-dark-${L("ko", "en")}.webp" media="(prefers-color-scheme: dark)"><img src="${img}/${name}-light-${L("ko", "en")}.webp" width="${w}" height="${h}" alt="${alt}" decoding="async"></picture>`;

export default function home({ L, base }) {
  const IMG = `${base}assets/img`;
  const sec = `${base}${L("", "en/")}security.html`;
  const soon = L("출시 예정", "Coming soon");
  const dl = (name, sub, primary = false) =>
    `<a class="dl${primary ? " dl-primary" : ""}" href="#" aria-disabled="true"><span class="dl-name">${name}</span><span class="dl-sub">${sub}</span></a>`;

  return `
<section class="hero">
  <div class="wrap hero-in">
    <h1>${L("비밀번호,<br>이제 안 쳐도 돼요.", "Stop typing<br>passwords.")}</h1>
    <div class="hero-text">
      <p class="hero-lede">${L(
        "Presto가 대신 채워요.<br>무료 오픈소스. 서버도 계정도 없어요.",
        "Presto fills them in for you.<br>Free and open source. No server, no account."
      )}</p>
      <div class="dl-row" role="list">
        ${dl("Mac", soon, true)}
        ${dl("Windows", soon)}
        ${dl("iPhone", soon)}
        ${dl("Android", soon)}
        ${dl(L("브라우저 확장", "Extensions"), soon)}
      </div>
      <p class="hero-note">${L(
        "개발 중이에요. 컴퓨터 앱과 브라우저 확장 프로그램부터 출시해요.",
        "In development. Computer apps and browser extensions ship first."
      )} <a href="${GITHUB}">${L("GitHub에서 코드 보기", "See the code on GitHub")}</a></p>
    </div>
  </div>
  <div class="wrap">
    <figure class="stage">
      ${shot(IMG, "app", L, L("Presto Mac 앱: 항목 목록과 GitHub 로그인", "The Presto Mac app: the item list and a GitHub login"), 1080, 700, "window")}
    </figure>
  </div>
</section>

<section class="sec" id="feel">
  <div class="wrap">
    <h2>${L("어디서나 자동으로 채워요.", "Autofill, everywhere.")}</h2>
    <p class="lede">${L(
      "웹사이트, 앱, 휴대폰에서.",
      "On websites, in apps and on your phone."
    )}</p>

    <div class="feats">
      <article class="feat">
        ${icon(icons.fill)}
        <h3>${L("어디서나 자동 입력", "Autofill everywhere")}</h3>
        <p>${L(
          "브라우저와 휴대폰 키보드에서 채워요. 새 비밀번호는 저장하고, 바뀐 비밀번호는 업데이트해요. 주소·카드·주민등록번호도 채워요.",
          "Fills in the browser and above your phone's keyboard. Saves new passwords and updates changed ones. Addresses, cards and ID numbers too."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.code)}
        <h3>${L("일회용 코드", "One-time codes")}</h3>
        <p>${L(
          "2단계 인증 코드를 비밀번호와 함께 채워요.",
          "Two-factor codes fill in with the password."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.passkey)}
        <h3>${L("패스키", "Passkeys")}</h3>
        <p>${L(
          "패스키를 만들고 모든 기기에서 사용해요.",
          "Create passkeys and use them on all your devices."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.touch)}
        <h3>Touch ID · Face ID</h3>
        <p>${L(
          "Touch ID, Face ID, Windows Hello로 잠금 해제해요. 금고 비밀번호는 가끔만 입력해요.",
          "Unlock with Touch ID, Face ID or Windows Hello. Enter your vault password only now and then."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.search)}
        <h3>${L("빠른 찾기", "Quick access")}</h3>
        <p>${L(
          "어디서든 단축키 하나로 찾고, 복사하고, 채워요.",
          "Find, copy and fill from anywhere with one shortcut."
        )}</p>
      </article>
    </div>
  </div>
</section>

<section class="sec sec-split" id="no-server">
  <div class="wrap split">
    <div class="split-text">
      <h2>${L("서버도, 계정도 없어요.", "No server. No account.")}</h2>
      <p class="lede">${L(
        "금고는 이미 쓰는 클라우드 폴더에 파일로 저장돼요. 기기에서 암호화한 다음 올라가서 클라우드 회사도 Presto도 열 수 없어요.",
        "Your vault is a file in the cloud folder you already use. It's encrypted on your device before upload, so neither the cloud provider nor Presto can open it."
      )}</p>
      <ul class="points">
        <li><strong>${L("내 클라우드 폴더", "Your cloud folder")}</strong>${L(
          "iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV.",
          "iCloud Drive, Dropbox, Google Drive, OneDrive or WebDAV."
        )}</li>
        <li><strong>${L("가입 없음", "No sign-up")}</strong>${L(
          "이메일도 계정도 필요 없어요.",
          "No email, no account."
        )}</li>
        <li><strong>${L("오프라인 사용", "Works offline")}</strong>${L(
          "금고가 기기에도 있어서 인터넷 없이 모든 기능을 써요.",
          "The vault is on your device too, so everything works offline."
        )}</li>
        <li><strong>${L("자동 병합", "Automatic merge")}</strong>${L(
          "두 기기에서 동시에 수정해도 항목별로 병합해요.",
          "Edits from two devices merge item by item."
        )}</li>
      </ul>
    </div>
    <div class="folder" aria-hidden="true">
      <div class="folder-path"><span>iCloud Drive</span><span>Presto</span><span>Q7f2kM</span></div>
      <div class="folder-row"><span class="file-ico"></span><span class="file-name">k3Jx9aQw2Lm0.presto</span><span class="file-meta">${L("방금", "Just now")}</span></div>
      <div class="folder-row"><span class="file-ico"></span><span class="file-name">Wq0b7LrT5nYe.presto</span><span class="file-meta">${L("어제", "Yesterday")}</span></div>
      <div class="peek">
        <p class="peek-label">${L("클라우드에 보이는 것", "What the cloud sees")}</p>
        <code>{"items":{"Xb2Lq…":{"data":"q8Fz0TnV1kEw9sPaJ3xRm7YcUo2Hd5LgBv6NiQe4ZtWpKy8CfMa1Sr0DjXn"…</code>
      </div>
    </div>
  </div>
</section>

<section class="sec sec-tint" id="agents">
  <div class="wrap split split-rev">
    <div class="split-text">
      <h2>${L("AI 에이전트는 비밀번호를 보지 않고 로그인해요.", "AI agents sign in without seeing your password.")}</h2>
      <p class="lede">${L(
        "Claude 같은 에이전트가 로그인이 필요하면 Presto에 요청해요. 승인하면 Presto가 에이전트의 브라우저에 직접 채워요.",
        "When an agent like Claude needs to sign in, it asks Presto. Approve it, and Presto fills the agent's browser itself."
      )}</p>
      <ul class="points">
        <li><strong>${L("값은 전달하지 않음", "Values stay in Presto")}</strong>${L(
          "에이전트는 항목 이름과 사이트만 봐요. 비밀번호와 코드는 받지 않아요.",
          "Agents see item names and sites, never passwords or codes."
        )}</li>
        <li><strong>${L("매번 승인", "Approve each use")}</strong>${L(
          "사용할 때마다 Touch ID로 승인해요. 주소가 일치할 때만 채워요.",
          "Each use needs Touch ID. Presto fills only on a matching address."
        )}</li>
        <li><strong>${L("활동 기록", "Activity log")}</strong>${L(
          "어떤 에이전트가 언제, 무엇을, 왜 썼는지 기록해요.",
          "Which agent used what, when and why."
        )}</li>
        <li><strong>${L("민감한 항목 제외", "Sensitive items excluded")}</strong>${L(
          "신분증·은행 계좌·카드는 기본으로 에이전트가 사용할 수 없어요.",
          "ID cards, bank accounts and cards are off-limits to agents by default."
        )}</li>
      </ul>
      <p class="more"><a href="${sec}#agents">${L("에이전트가 볼 수 있는 것과 없는 것", "What agents can and cannot see")}</a></p>
    </div>
    <figure class="shot-agent">
      ${shot(IMG, "agent", L, L("에이전트의 로그인 요청을 승인하는 Presto 창", "Presto asking whether an agent may sign in"), 420, 336, "crop")}
    </figure>
  </div>
</section>

<section class="sec sec-ivory" id="free">
  <div class="wrap free">
    <h2>${L("무료예요. 앞으로도.", "Free. For good.")}</h2>
    <p class="lede">${L("유료 플랜, 체험 기간, 잠긴 기능이 없어요.", "No paid plan, no trial, no locked features.")}</p>
    <div class="free-cols">
      <p><strong>${L("구독 없음", "No subscription")}</strong>${L(
        "운영할 서버가 없어서 구독도 없어요. 모든 기능이 무료예요.",
        "No server to run means no subscription. Every feature is free."
      )}</p>
      <p><strong>${L("오픈소스", "Open source")}</strong>${L(
        "MIT 라이선스. 누구나 읽고, 수정하고, 빌드할 수 있어요.",
        "MIT licensed. Anyone can read, change and build it."
      )}</p>
      <p><strong>${L("광고·추적 없음", "No ads, no tracking")}</strong>${L(
        "앱도 이 사이트도 아무것도 수집하지 않아요.",
        "Neither the apps nor this site collect anything."
      )}</p>
    </div>
  </div>
</section>

<section class="sec sec-line" id="progress">
  <div class="wrap">
    <h2>${L("개발 현황", "Roadmap")}</h2>
    <ol class="steps">
      <li class="now"><span class="step-n">1</span><div><strong>${L("컴퓨터 앱 · 브라우저 확장 · CLI", "Computer apps · browser extensions · CLI")}</strong><p>${L(
        "금고, 암호화, 명령줄 도구 완료. 앱과 확장 프로그램 개발 중.",
        "Vault, encryption and command line tool done. Apps and extensions in progress."
      )}</p><span class="state"><span class="dot dot-now"></span>${L("개발 중", "In progress")}</span></div></li>
      <li><span class="step-n">2</span><div><strong>${L("클라우드 폴더로 동기화", "Sync through your cloud folder")}</strong><p>${L("iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV.", "iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV.")}</p><span class="state"><span class="dot"></span>${L("다음", "Next")}</span></div></li>
      <li><span class="step-n">3</span><div><strong>${L("iPhone · Android 앱과 자동 입력", "iPhone and Android apps with autofill")}</strong><p>${L("키보드 위에서 바로 채우기.", "Fill right above the keyboard.")}</p><span class="state"><span class="dot"></span>${L("계획", "Planned")}</span></div></li>
      <li><span class="step-n">4</span><div><strong>${L("패스키 · 공유 · 외부 보안 감사", "Passkeys · sharing · outside security audit")}</strong><p>${L("가족·팀과 금고 공유, 외부 전문가 보안 감사.", "Shared vaults for family and teams, and an outside security audit.")}</p><span class="state"><span class="dot"></span>${L("계획", "Planned")}</span></div></li>
    </ol>
  </div>
</section>

<section class="sec sec-lime" id="download">
  <div class="wrap get">
    <div class="get-head">
      ${mark("get-mark")}
      <h2>${L("다운로드", "Download")}</h2>
      <p class="lede">${L("출시되면 여기서 받을 수 있어요.", "Available here at launch.")}</p>
    </div>
    <div class="get-groups">
      <div class="get-group"><h3>${L("컴퓨터", "Computer")}</h3><div class="dl-col">${dl("Mac", soon, true)}${dl("Windows", soon)}${dl("Linux", soon)}</div></div>
      <div class="get-group"><h3>${L("휴대폰", "Phone")}</h3><div class="dl-col">${dl("iPhone", soon)}${dl("Android", soon)}</div></div>
      <div class="get-group"><h3>${L("브라우저", "Browser")}</h3><div class="dl-col">${dl("Chrome", soon)}${dl("Safari", soon)}${dl("Firefox", soon)}${dl("Edge", soon)}</div></div>
    </div>
  </div>
</section>

<section class="sec sec-line" id="faq">
  <div class="wrap faq">
    <h2>${L("자주 묻는 질문", "FAQ")}</h2>
    <div class="faq-list">
      <details>
        <summary>${L("금고 비밀번호를 잊어버렸어요.", "I forgot my vault password.")}</summary>
        <p>${L(
          "처음 설정할 때 받은 복구 키(12개 단어)로 금고를 열고 새 비밀번호를 설정하세요. 서버가 없어서 Presto가 대신 재설정할 수 없어요. 복구 키는 종이에 적거나 인쇄해 두세요.",
          "Open your vault with the 12-word recovery key from setup and set a new password. There's no server, so Presto can't reset it for you. Write the recovery key down or print it."
        )}</p>
      </details>
      <details>
        <summary>${L("기기를 잃어버렸어요.", "I lost my device.")}</summary>
        <p>${L(
          "금고는 클라우드 폴더와 다른 기기에도 있어요. 새 기기에서 금고 비밀번호와 비밀 키(복구 키트에 있어요)를 입력하거나 복구 키로 여세요. 잃어버린 기기는 잠겨 있어서 다른 사람이 열 수 없어요.",
          "Your vault is also in your cloud folder and on your other devices. On a new device, enter your vault password and secret key (it's in your recovery kit), or use your recovery key. The lost device is locked, so nobody else can open it."
        )}</p>
      </details>
      <details>
        <summary>${L("1Password, Bitwarden, Chrome에서 옮길 수 있나요?", "Can I switch from 1Password, Bitwarden or Chrome?")}</summary>
        <p>${L(
          "네. 쓰던 앱에서 내보낸 파일을 가져오세요. 1Password, Bitwarden, Chrome, Apple 암호 파일을 인식하고, 이미 있는 항목은 건너뛰어요. Presto에서도 CSV나 JSON으로 내보낼 수 있어요.",
          "Yes. Export from your old app and import the file. Presto recognizes files from 1Password, Bitwarden, Chrome, Apple Passwords and more, and skips items you already have. You can export to CSV or JSON too."
        )}</p>
      </details>
      <details>
        <summary>${L("인터넷이 없어도 되나요?", "Does it work offline?")}</summary>
        <p>${L(
          "네. 금고가 기기에도 있어서 잠금 해제, 채우기, 수정 모두 돼요. 다시 연결되면 다른 기기와 동기화해요.",
          "Yes. The vault is on your device, so unlocking, filling and editing all work. Devices sync when you're back online."
        )}</p>
      </details>
      <details>
        <summary>${L("Presto가 없어지면 어떻게 돼요?", "What if Presto goes away?")}</summary>
        <p>${L(
          "운영하는 서버가 없어서 꺼질 것도 없어요. 앱은 계속 동작하고 금고 파일은 내 폴더에 남아요. 코드가 공개돼 있어 누구나 이어서 빌드할 수 있어요.",
          "There's no server to shut down. The apps keep working and the vault file stays in your folder. The code is open, so anyone can keep building it."
        )}</p>
      </details>
    </div>
  </div>
</section>
`;
}
