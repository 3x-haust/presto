import { GITHUB, appIcon, brand, icon, mark } from "./layout.mjs";

const shot = (img, name, L, alt, w, h, cls) =>
  `<picture class="${cls}"><source srcset="${img}/${name}-dark-${L("ko", "en")}.webp" media="(prefers-color-scheme: dark)"><img src="${img}/${name}-light-${L("ko", "en")}.webp" width="${w}" height="${h}" alt="${alt}" decoding="async"></picture>`;

const say = (lead, rest) => `<span class="lead">${lead}</span> ${rest}`;

export default function home({ L, base }) {
  const IMG = `${base}assets/img`;
  const sec = `${base}${L("", "en/")}security.html`;
  const arrowDown = `<svg class="pill-ico" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2.5v10M3.5 8 8 12.5 12.5 8"/></svg>`;

  const feature = (name, title, body) =>
    `<li>${icon(name, "feat-ico")}<strong>${title}</strong><span>${body}</span></li>`;

  const platform = (logo, name, on = false) =>
    `<li class="chip${on ? " chip-on" : ""}">${logo ? brand(logo, "chip-logo") : ""}${name}</li>`;

  return `
<section class="bento hero" aria-labelledby="hero-title">
  <div class="panel hero-intro">
    ${appIcon("hero-icon")}
    <h1 id="hero-title">${L("비밀번호,<br>이제 안 쳐도 돼요.", "Stop typing<br>passwords.")}<span class="sub">${L("Presto가 대신 채워요.", "Presto fills them in.")}</span></h1>
    <div class="cta">
      <a class="pill pill-dark" href="#download">${arrowDown}${L("다운로드", "Download")}</a>
      <a class="pill" href="${GITHUB}">GitHub</a>
    </div>
    <ul class="os" aria-label="${L("지원 기기", "Platforms")}">
      <li title="Mac">${brand("apple")}</li>
      <li title="Windows">${brand("windows")}</li>
      <li title="Linux">${brand("linux")}</li>
      <li title="Android">${brand("android")}</li>
      <li title="Chrome">${brand("chrome")}</li>
    </ul>
  </div>
  <figure class="panel hero-stage">
    ${shot(IMG, "app", L, L("Presto Mac 앱: 항목 목록과 GitHub 로그인", "The Presto Mac app: the item list and a GitHub login"), 1080, 700, "window")}
  </figure>
  <figure class="panel hero-phone">
    <div class="phone">${shot(IMG, "phone", L, L("iPhone의 Presto: 항목 목록", "Presto on iPhone: the item list"), 400, 780, "screen")}</div>
  </figure>
</section>

<section class="bento">
  <div class="panel statement">
    <p>${say(
      L("Presto는 무료 오픈소스 비밀번호 관리자예요.", "Presto is a free, open source password manager."),
      L(
        "웹사이트와 앱, 휴대폰에서 비밀번호와 일회용 코드, 패스키를 대신 채워요. 금고는 이미 쓰는 클라우드 폴더에 암호화된 파일로 있어요.",
        "It fills passwords, one-time codes and passkeys on websites, in apps and on your phone. Your vault is an encrypted file in the cloud folder you already use."
      )
    )}</p>
    <p class="quiet">${L("서버도, 계정도, 구독도 없어요.", "No server, no account, no subscription.")}</p>
  </div>
</section>

<section class="bento two" id="feel">
  <div class="panel card">
    <div class="demo demo-fill" aria-hidden="true">
      <div class="form">
        <span class="form-title">${L("로그인", "Sign in")}</span>
        <span class="form-label">${L("아이디", "Username")}</span>
        <span class="form-input focus">${mark("form-mark")}</span>
        <div class="menu">
          <span class="menu-site">${mark("menu-mark")}github.com</span>
          <span class="menu-row on"><span class="tile">${brand("github", "tile-logo")}</span><span><b>GitHub</b><i>mina.park</i></span><em>${L("채우기", "Fill")}</em></span>
          <span class="menu-row"><span class="tile">${brand("github", "tile-logo")}</span><span><b>GitHub (work)</b><i>mina@studio.kr</i></span></span>
          <span class="menu-row"><span class="tile">${icon("wand", "tile-ico")}</span><span><b>${L("비밀번호 생성", "Suggest a password")}</b><i>${L("새 비밀번호 칸 모두 채우기", "Fills every new password field")}</i></span></span>
        </div>
      </div>
    </div>
    <p class="card-text">${say(
      L("어디서나 자동으로 채워요.", "Autofill, everywhere."),
      L(
        "브라우저와 휴대폰 키보드에서 채우고, 새 비밀번호는 저장하고, 바뀐 비밀번호는 업데이트해요. 주소, 카드, 주민등록번호도 채워요.",
        "In the browser and above your phone's keyboard. Saves new passwords and updates changed ones. Addresses, cards and ID numbers too."
      )
    )}</p>
  </div>
  <div class="panel card" id="no-server">
    <p class="card-text first">${say(
      L("서버도, 계정도 없어요.", "No server. No account."),
      L(
        "금고는 기기에서 암호화한 다음 내 클라우드 폴더에 올라가요. 클라우드 회사도 Presto도 열 수 없어요.",
        "Your vault is encrypted on your device, then saved to your own cloud folder. Neither the cloud provider nor Presto can open it."
      )
    )}</p>
    <div class="folder" aria-hidden="true">
      <div class="folder-path"><span>iCloud Drive</span><span>Presto</span><span>Q7f2kM</span></div>
      <div class="folder-row"><span class="file-ico"></span><span class="file-name">k3Jx9aQw2Lm0.presto</span><span class="file-meta">${L("방금", "Just now")}</span></div>
      <div class="folder-row"><span class="file-ico"></span><span class="file-name">Wq0b7LrT5nYe.presto</span><span class="file-meta">${L("어제", "Yesterday")}</span></div>
      <div class="peek"><span>${L("클라우드에 보이는 것", "What the cloud sees")}</span><code>{"items":{"Xb2Lq…":{"data":"q8Fz0TnV1kEw9sPaJ3xRm7YcUo2Hd5LgBv6NiQe4ZtWpKy8CfMa1Sr0DjXn"…</code></div>
    </div>
    <ul class="pair">
      <li>${icon("cloud", "pair-ico")}<strong>${L("내 클라우드 폴더", "Your cloud folder")}</strong><span>${L("iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV.", "iCloud Drive, Dropbox, Google Drive, OneDrive or WebDAV.")}</span></li>
      <li>${icon("sync", "pair-ico")}<strong>${L("오프라인과 자동 병합", "Offline, and merged")}</strong><span>${L("인터넷 없이도 다 되고, 두 기기에서 고쳐도 항목별로 합쳐요.", "Everything works offline. Edits from two devices merge item by item.")}</span></li>
    </ul>
  </div>
</section>

<section class="bento" id="agents">
  <div class="panel dark agents">
    <div class="agents-text">
      <h2>${L("AI 에이전트는<br>비밀번호를 보지 않고 로그인해요.", "AI agents sign in<br>without seeing your password.")}</h2>
      <ul class="steps">
        <li class="open"><span class="chev" aria-hidden="true"></span><div><strong>${L("에이전트가 Presto에 로그인을 요청해요.", "An agent asks Presto to sign in.")}</strong><code><span class="c-dim">$</span> presto fill github <span class="c-flag">--why</span> <span class="c-str">"${L("배포 상태 확인", "check the deploy")}"</span></code></div></li>
        <li><span class="chev" aria-hidden="true"></span><div><strong>${L("Touch ID로 매번 승인해요.", "You approve each use with Touch ID.")}</strong></div></li>
        <li><span class="chev" aria-hidden="true"></span><div><strong>${L("주소가 맞을 때만 Presto가 직접 채워요.", "Presto fills only on a matching address.")}</strong></div></li>
        <li><span class="chev" aria-hidden="true"></span><div><strong>${L("누가 언제 무엇을 왜 썼는지 남아요.", "Who used what, when and why is logged.")}</strong></div></li>
      </ul>
      <p class="agents-note">${L(
        "에이전트는 항목 이름과 사이트만 봐요. 신분증·계좌·카드는 기본으로 쓸 수 없어요.",
        "Agents see item names and sites, never values. ID cards, bank accounts and cards are off-limits by default."
      )}</p>
      <div class="cta"><a class="pill pill-ghost" href="${sec}#agents">${L("에이전트가 볼 수 있는 것", "What agents can see")} →</a><a class="pill pill-ghost" href="${GITHUB}">CLI →</a></div>
    </div>
    <div class="term-wrap" aria-hidden="true">
      <div class="term">
        <div class="term-bar"><i></i><i></i><i></i><span>~/code/storefront</span></div>
        <pre><span class="c-dim">›</span> ${L("배포 상태 확인해줘", "check the deploy")}

<span class="c-ok">●</span> Bash(presto fill github --why "${L("배포 상태 확인", "check the deploy")}")
  <span class="c-dim">⎿  ${L("Presto에서 승인을 기다리는 중…", "Waiting for approval in Presto…")}</span>
  <span class="c-dim">⎿</span>  {"filled": true, "title": "GitHub"}

<span class="c-ok">●</span> ${L("마지막 배포가 성공했어요.", "The last deploy succeeded.")}</pre>
      </div>
      <div class="ask">
        <strong>${L("Claude Code의 로그인 요청", "Claude Code wants to sign in")}</strong>
        <span class="ask-item"><span class="tile tile-dark">${brand("github", "tile-logo")}</span><span><b>GitHub</b><i>${L("배포 상태 확인", "check the deploy")}</i></span></span>
        <span class="ask-note">${L("Claude Code에게 비밀번호는 표시되지 않아요.", "Claude Code never sees the password.")}</span>
        <span class="ask-btns"><span class="b">${L("거부", "Deny")}</span><span class="b b-dark">${L("허용", "Allow")}</span></span>
      </div>
    </div>
  </div>
</section>

<section class="bento two" id="download">
  <div class="panel card devices">
    <div class="device-shot" aria-hidden="true">${shot(IMG, "app", L, "", 1080, 700, "mini")}<div class="phone phone-sm">${shot(IMG, "phone", L, "", 400, 780, "screen")}</div></div>
    <p class="card-text">${say(
      L("가진 모든 기기에서.", "Made for every screen you own."),
      L(
        "컴퓨터와 휴대폰 앱, 브라우저 확장, 명령줄 도구까지 같은 금고를 써요. 컴퓨터 앱과 브라우저 확장부터 출시해요.",
        "Computer and phone apps, browser extensions and a command line tool, all on one vault. Computer apps and extensions ship first."
      )
    )}</p>
    <div class="chips">
      <span class="chips-label">${L("앱", "Apps")}</span>
      <ul>${platform("apple", "Mac", true)}${platform("windows", "Windows")}${platform("linux", "Linux")}${platform("apple", "iPhone")}${platform("android", "Android")}</ul>
      <span class="chips-label">${L("브라우저", "Browser")}</span>
      <ul>${platform("chrome", "Chrome")}${platform("safari", "Safari")}${platform("firefox", "Firefox")}${platform(null, "Edge")}</ul>
      <span class="chips-label">${L("상태", "Status")}</span>
      <ul><li class="chip chip-soon"><span class="dot"></span>${L("개발 중 · 출시 예정", "In development · coming soon")}</li></ul>
    </div>
  </div>
  <div class="panel card free" id="free">
    <div class="free-art" aria-hidden="true">${appIcon("big")}</div>
    <p class="card-text">${say(
      L("무료예요. 앞으로도.", "Free. For good."),
      L(
        "유료 플랜, 체험 기간, 잠긴 기능이 없어요. 운영할 서버가 없어서 구독도 없어요. 코드는 MIT 라이선스로 공개돼 있어 누구나 읽고 빌드할 수 있어요.",
        "No paid plan, no trial, no locked features. With no server to run there is nothing to subscribe to. The code is MIT licensed: anyone can read it and build it."
      )
    )} <a class="inline" href="${GITHUB}">${L("GitHub에서 보기", "See it on GitHub")}</a></p>
  </div>
</section>

<section class="bento">
  <div class="panel grid-panel">
    <ul class="feats">
      ${feature("fingerprint", "Touch ID · Face ID", L("금고 비밀번호는 가끔만 입력해요.", "Type your vault password only now and then."))}
      ${feature("clock", L("일회용 코드", "One-time codes"), L("2단계 인증 코드도 같이 채워요.", "Two-factor codes fill in with the password."))}
      ${feature("passkey", L("패스키", "Passkeys"), L("만들고, 모든 기기에서 써요.", "Create them, use them on every device."))}
      ${feature("command", L("빠른 찾기", "Quick access"), L("어디서든 단축키 하나로 찾고 채워요.", "Find and fill from anywhere with one shortcut."))}
      ${feature("shieldCheck", L("보안 점검", "Watchtower"), L("유출, 약함, 중복을 알려줘요.", "Flags leaked, weak and reused passwords."))}
      ${feature("users", L("공유", "Sharing"), L("가족·팀과 항목을 나눠요.", "Share items with family and teammates."))}
      ${feature("download", L("가져오기", "Import"), L("쓰던 앱에서 내보낸 파일 그대로.", "Bring the export from your old app."))}
      ${feature("terminal", "CLI", L("사람도 에이전트도 같은 명령으로.", "One command line for people and agents."))}
    </ul>
  </div>
</section>

<section class="bento" id="faq">
  <div class="panel faq">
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

<section class="closing" aria-label="${L("다운로드", "Download")}">
  ${appIcon("closing-icon")}
  <h2>${L("이제 비밀번호는 Presto에게.", "Leave the passwords to Presto.")}</h2>
  <div class="cta">
    <a class="pill" href="${sec}">${L("보안 설계", "Security")}</a>
    <a class="pill pill-dark" href="#download">${arrowDown}${L("다운로드", "Download")}</a>
  </div>
</section>
`;
}
