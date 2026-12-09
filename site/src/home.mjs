import { GITHUB, appIcon, brand, icon, mark, wordmark } from "./layout.mjs";

const shot = (img, name, L, alt, w, h, cls) =>
  `<picture class="${cls}"><source srcset="${img}/${name}-dark-${L("ko", "en")}.webp" media="(prefers-color-scheme: dark)"><img src="${img}/${name}-light-${L("ko", "en")}.webp" width="${w}" height="${h}" alt="${alt}" decoding="async"></picture>`;

export default function home({ L, base }) {
  const IMG = `${base}assets/img`;
  const sec = `${base}${L("", "en/")}security.html`;
  const down = `<svg class="btn-ico" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2.5v10M3.5 8 8 12.5 12.5 8"/></svg>`;

  const feature = (name, title, body) =>
    `<li>${icon(name, "feat-ico")}<div><strong>${title}</strong><span>${body}</span></div></li>`;

  const plat = (logo, name, kind, first) =>
    `<li>${brand(logo, "plat-logo")}<strong>${name}</strong><span class="plat-kind">${kind}</span><span class="plat-when${first ? " first" : ""}">${first ? L("먼저 출시", "First") : L("다음", "Next")}</span></li>`;

  return `
<section class="hero" aria-labelledby="hero-title">
  <div class="panel hero-intro">
    ${appIcon("hero-icon")}
    <h1 id="hero-title">${L("비밀번호,<br>이제 안 쳐도 돼요.", "Stop typing<br>passwords.")}<span class="sub">${L("Presto가 대신 채워요.", "Presto fills them in.")}</span></h1>
    <div class="cta">
      <a class="btn btn-dark btn-lg" href="#download">${down}${L("다운로드", "Download")}</a>
      <a class="btn btn-lg" href="${GITHUB}">GitHub</a>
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
    <div class="dock" aria-hidden="true">
      <span class="dock-app d-folder">${icon("folder", "dock-ico")}</span>
      <span class="dock-app d-globe">${icon("globe", "dock-ico")}</span>
      <span class="dock-app d-presto">${mark()}</span>
      <span class="dock-app d-term">${icon("terminal", "dock-ico")}</span>
      <span class="dock-app d-gear">${icon("gear", "dock-ico")}</span>
      <span class="dock-sep"></span>
      <span class="dock-app d-trash">${icon("trash", "dock-ico")}</span>
    </div>
  </figure>
  <figure class="panel hero-phone">
    <div class="phone"><div class="phone-screen">${shot(IMG, "phone", L, L("iPhone의 Presto: 항목 목록", "Presto on iPhone: the item list"), 393, 852, "screen")}<span class="status" aria-hidden="true"><b>9:41</b><i class="island"></i><span class="sb"><svg viewBox="0 0 18 12"><rect x="0" y="8" width="3" height="4" rx="1"/><rect x="5" y="5.5" width="3" height="6.5" rx="1"/><rect x="10" y="3" width="3" height="9" rx="1"/><rect x="15" y="0" width="3" height="12" rx="1"/></svg><svg viewBox="0 0 27 13"><rect x="0.5" y="0.5" width="23" height="12" rx="3.5" fill="none" stroke="currentColor" opacity="0.4"/><rect x="2" y="2" width="18" height="9" rx="2"/><rect x="24.5" y="4.5" width="2" height="4" rx="1" opacity="0.4"/></svg></span></span><span class="home-bar" aria-hidden="true"></span></div></div>
  </figure>
</section>

<section class="story">
  <p><span class="lead">${L("Presto는 무료 오픈소스 비밀번호 관리자예요.", "Presto is a free, open source password manager.")}</span> ${L(
    "웹사이트와 앱, 휴대폰에서 비밀번호와 일회용 코드, 패스키를 대신 채워요. 금고는 이미 쓰는 클라우드 폴더에 암호화된 파일로 있어요.",
    "It fills passwords, one-time codes and passkeys on websites, in apps and on your phone. Your vault is an encrypted file in the cloud folder you already use."
  )}</p>
  <p>${L("서버도, 계정도, 구독도 없어요.", "No server, no account, no subscription.")}</p>
  <div class="tilt" aria-hidden="true">
    <div class="tilt-plane">
      ${shot(IMG, "app", L, "", 1080, 700, "tilt-soft")}
      ${shot(IMG, "app", L, "", 1080, 700, "tilt-sharp")}
    </div>
  </div>
</section>

<section class="block facts" aria-label="${L("한눈에", "At a glance")}">
  <div><b>${L("0원", "$0")}</b><span>${L("유료 플랜도, 체험 기간도 없어요.", "No paid plan, no trial, no locked features.")}</span></div>
  <div><b>${L("0대", "0")}</b><span>${L("운영하는 서버가 없어요. 계정도 없어요.", "Servers we run. No account to make either.")}</span></div>
  <div><b>${L("1개", "1")}</b><span>${L("암호화된 금고 파일이 내 클라우드 폴더에 있어요.", "Encrypted vault file, in your own cloud folder.")}</span></div>
</section>

<section class="block feature" id="feel">
  <div class="feature-copy">
    <p class="eyebrow">${L("자동 입력", "Autofill")}</p>
    <h2>${L("누르면,<br>채워져 있어요.", "Tap.<br>It's filled.")}</h2>
    <p>${L(
      "로그인 칸을 누르면 그 사이트에 맞는 항목만 보여요. 새 비밀번호는 저장하고, 바뀐 비밀번호는 업데이트해요. 주소, 카드, 주민등록번호도 채워요.",
      "Tap a sign-in field and only the items for that site show up. New passwords get saved and changed ones updated. Addresses, cards and ID numbers too."
    )}</p>
  </div>
  <div class="demo-fill" aria-hidden="true">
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
</section>

<section class="block vault" id="no-server">
  <p class="eyebrow">${L("서버 없음", "No server")}</p>
  <h2>${L("금고는 내 폴더에.<br>열쇠는 내 기기에.", "The vault lives in your folder.<br>The key stays on your device.")}</h2>
  <p class="vault-lede">${L(
    "기기에서 암호화한 다음 이미 쓰는 클라우드 폴더에 올려요. 클라우드 회사도 Presto도 열 수 없어요. 인터넷 없이도 다 되고, 두 기기에서 고쳐도 항목별로 합쳐요.",
    "Encrypted on your device, then saved to the cloud folder you already use. Neither the cloud provider nor Presto can open it. Everything works offline, and edits from two devices merge item by item."
  )}</p>
  <div class="vault-art" aria-hidden="true">
    <div class="v-side">
      <span class="v-label">${L("내 기기", "Your device")}</span>
      <div class="v-card"><span class="tile">${brand("github", "tile-logo")}</span><span><b>GitHub</b><i>mina.park</i></span></div>
      <div class="v-card"><span class="tile">${icon("wifi", "tile-ico")}</span><span><b>${L("집 와이파이", "Home Wi-Fi")}</b><i>mina-home-5G</i></span></div>
      <div class="v-card"><span class="tile">${icon("card", "tile-ico")}</span><span><b>${L("생활비 카드", "Everyday card")}</b><i>•••• 4242</i></span></div>
    </div>
    <div class="v-wire"><span class="v-lock">${icon("key", "v-lock-ico")}</span><span>XChaCha20-Poly1305</span></div>
    <div class="v-side">
      <span class="v-label">iCloud Drive › Presto</span>
      <div class="v-cipher">q8Fz0TnV1kEw9sPaJ3xRm7YcUo2Hd5LgBv6NiQe4ZtWpKy8CfMa1Sr0DjXnL3uGh7RbTq2VwYe9IoPs5AzKx4MdNc1Fj6HlUg8BiOr0Ty3EwQa7Sv2Zm5Xk9Lp4Cn1Rd6Ju8Gh0Fb3Ye7Wt2Mq5Ks9Vx4Nz1Pa6Lc8Jd0Hf3Rg7Tb2</div>
      <span class="v-file">k3Jx9aQw2Lm0.presto</span>
    </div>
  </div>
  <p class="clouds">iCloud Drive · Dropbox · Google Drive · OneDrive · WebDAV</p>
</section>

<section class="band" id="agents">
  <div class="band-in">
    <div class="agents-copy">
      <p class="eyebrow">${L("AI 에이전트", "AI agents")}</p>
      <h2>${L("에이전트는 로그인만 해요.<br>비밀번호는 못 봐요.", "Agents sign in.<br>They never see the password.")}</h2>
      <p>${L(
        "에이전트는 항목 이름과 사이트만 알아요. 값은 Presto가 직접 넣어요. 신분증·계좌·카드는 기본으로 쓸 수 없어요.",
        "Agents only know item names and sites. Presto types the values itself. ID cards, bank accounts and cards are off-limits by default."
      )}</p>
      <ol class="flow">
        <li><span>1</span>${L("에이전트가 로그인을 요청해요.", "An agent asks to sign in.")}</li>
        <li><span>2</span>${L("Touch ID로 매번 승인해요.", "You approve each use with Touch ID.")}</li>
        <li><span>3</span>${L("주소가 맞을 때만 Presto가 채워요.", "Presto fills only on a matching address.")}</li>
        <li><span>4</span>${L("누가, 언제, 왜 썼는지 남아요.", "Who, when and why is logged.")}</li>
      </ol>
      <a class="more-link" href="${sec}#agents">${L("에이전트가 볼 수 있는 것과 없는 것", "What agents can and cannot see")}</a>
    </div>
    <div class="agents-art" aria-hidden="true">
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

<section class="block more">
  <h2>${L("필요한 건 다 있어요.", "Everything you'd expect.")}</h2>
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
</section>

<section class="block get" id="download">
  <div class="get-copy">
    <p class="eyebrow">${L("출시", "Availability")}</p>
    <h2>${L("지금은 만드는 중이에요.", "In development.")}</h2>
    <p>${L("컴퓨터 앱과 브라우저 확장부터 출시하고, 휴대폰 앱이 뒤따라요. 모두 같은 금고를 써요.", "Computer apps and browser extensions ship first, phone apps follow. All of them open the same vault.")}</p>
    <div class="free">
      ${appIcon("free-icon")}
      <p><strong>${L("무료예요. 앞으로도.", "Free. For good.")}</strong> ${L(
        "운영할 서버가 없어서 구독도 없어요. 코드는 MIT 라이선스로 공개돼 있어요.",
        "With no server to run there is nothing to subscribe to. The code is MIT licensed."
      )} <a href="${GITHUB}">GitHub</a></p>
    </div>
  </div>
  <ul class="plats">
    ${plat("apple", "Mac", L("앱", "App"), true)}
    ${plat("windows", "Windows", L("앱", "App"), true)}
    ${plat("linux", "Linux", L("앱", "App"), true)}
    ${plat("chrome", "Chrome · Edge", L("확장", "Extension"), true)}
    ${plat("safari", "Safari", L("확장", "Extension"), true)}
    ${plat("firefox", "Firefox", L("확장", "Extension"), true)}
    ${plat("apple", "iPhone · iPad", L("앱", "App"), false)}
    ${plat("android", "Android", L("앱", "App"), false)}
  </ul>
</section>

<section class="block faq" id="faq">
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
</section>

<section class="ending" aria-label="${L("다운로드", "Download")}">
  ${wordmark("ending-mark")}
  <p>${L("이제 비밀번호는 Presto에게.", "Leave the passwords to Presto.")}</p>
  <div class="cta">
    <a class="btn btn-dark btn-lg" href="#download">${down}${L("다운로드", "Download")}</a>
    <a class="btn btn-lg" href="${sec}">${L("보안 설계", "Security")}</a>
  </div>
</section>
`;
}
