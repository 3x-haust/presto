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
  const soon = L("곧 나와요", "Coming soon");
  const dl = (name, sub, primary = false) =>
    `<a class="dl${primary ? " dl-primary" : ""}" href="#" aria-disabled="true"><span class="dl-name">${name}</span><span class="dl-sub">${sub}</span></a>`;

  return `
<section class="hero">
  <div class="wrap hero-in">
    <h1>${L("비밀번호,<br>이제 안 쳐도 돼요.", "Stop typing<br>passwords.")}</h1>
    <div class="hero-text">
      <p class="hero-lede">${L(
        "Presto가 대신 채워 줘요. 짠! 하고요.<br>무료이고, 코드는 모두 공개돼 있고, 서버도 계정도 없어요.",
        "Presto fills them in for you. Presto!<br>Free, open source, with no server and no account."
      )}</p>
      <div class="dl-row" role="list">
        ${dl("Mac", soon, true)}
        ${dl("Windows", soon)}
        ${dl("iPhone", soon)}
        ${dl("Android", soon)}
        ${dl(L("브라우저 확장", "Extensions"), soon)}
      </div>
      <p class="hero-note">${L(
        "지금 만들고 있어요. 컴퓨터 앱과 브라우저 확장이 먼저 나와요.",
        "We are building it now. The computer apps and browser extensions come first."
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
    <h2>${L("치지 않고, 그냥 들어가요.", "No typing. You're just in.")}</h2>
    <p class="lede">${L(
      "사이트에서도, 앱에서도, 휴대폰에서도 같아요.",
      "On websites, in apps and on your phone alike."
    )}</p>

    <div class="feats">
      <article class="feat">
        ${icon(icons.fill)}
        <h3>${L("어디서나 자동 입력", "Autofill everywhere")}</h3>
        <p>${L(
          "브라우저에서도, 휴대폰 키보드 위에서도 바로 채워요. 새 비밀번호는 알아서 저장하고, 바꾸면 알아서 고쳐요. 주소·카드·주민번호 칸도 채워요.",
          "In the browser and right above your phone's keyboard. New passwords are saved and changed ones updated on their own. Address, card and ID forms too."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.code)}
        <h3>${L("인증 코드도 같이", "One-time codes, too")}</h3>
        <p>${L(
          "2단계 인증 코드를 휴대폰에서 찾지 않아도 돼요. 비밀번호와 함께 채워요.",
          "No reaching for your phone. The two-factor code goes in with the password."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.passkey)}
        <h3>${L("패스키", "Passkeys")}</h3>
        <p>${L(
          "비밀번호 없는 로그인도 Presto에 만들고 써요. 모든 기기에서 같이 써요.",
          "Make and use passkeys in Presto, on all your devices."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.touch)}
        <h3>Touch ID · Face ID</h3>
        <p>${L(
          "평소엔 손가락이나 얼굴로 열어요. 마스터 비밀번호는 가끔만 쳐요. Windows Hello도 돼요.",
          "Unlock with your finger or face. The master password is only for now and then. Windows Hello works too."
        )}</p>
      </article>
      <article class="feat">
        ${icon(icons.search)}
        <h3>${L("단축키 하나로 검색", "One shortcut to search")}</h3>
        <p>${L(
          "컴퓨터 어디서든 단축키를 누르면 검색창이 떠요. 찾고, 복사하고, 채워요.",
          "Press a shortcut anywhere on your computer. Find, copy, fill."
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
        "금고는 내가 이미 쓰는 클라우드 폴더에 파일로 있어요. 기기에서 잠근 다음에 올라가서, 클라우드 회사도 우리도 열 수 없어요.",
        "Your vault is a file in the cloud folder you already use. It is locked on your device before it leaves, so neither the cloud company nor we can open it."
      )}</p>
      <ul class="points">
        <li><strong>${L("내 폴더에", "Your folder")}</strong>${L(
          "iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV 중 아무 데나.",
          "iCloud Drive, Dropbox, Google Drive, OneDrive or WebDAV."
        )}</li>
        <li><strong>${L("가입 없이", "No sign-up")}</strong>${L(
          "이메일도, 계정도 필요 없어요. 설치하고 비밀번호만 정하면 돼요.",
          "No email, no account. Install it and pick a password."
        )}</li>
        <li><strong>${L("인터넷 없이도", "Works offline")}</strong>${L(
          "금고는 기기에도 있어서 비행기 안에서도 다 돼요.",
          "The vault is on your device too, so everything works on a plane."
        )}</li>
        <li><strong>${L("알아서 합쳐요", "Merges on its own")}</strong>${L(
          "두 기기에서 동시에 고쳐도 항목마다 맞춰 합쳐요.",
          "Edit on two devices at once and Presto merges item by item."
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
      <h2>${L("AI 에이전트가 대신 로그인해도, 비밀번호는 못 봐요.", "AI agents can sign in for you without seeing a password.")}</h2>
      <p class="lede">${L(
        "Claude 같은 에이전트가 로그인이 필요하면 Presto에 부탁해요. 내가 허락하면 Presto가 에이전트의 브라우저에 직접 채워요.",
        "When an agent like Claude needs to sign in, it asks Presto. If you say yes, Presto fills the agent's browser itself."
      )}</p>
      <ul class="points">
        <li><strong>${L("값은 안 넘겨요", "Values never leave")}</strong>${L(
          "에이전트는 이름과 사이트만 알아요. 비밀번호도 코드도 받지 못해요.",
          "Agents see names and sites. They never get a password or a code."
        )}</li>
        <li><strong>${L("내가 허락해요", "You approve")}</strong>${L(
          "쓸 때마다 Touch ID로 확인해요. 주소가 맞을 때만 채워요.",
          "Each use asks for Touch ID. Presto fills only on the right site."
        )}</li>
        <li><strong>${L("다 남아요", "Everything is logged")}</strong>${L(
          "어떤 에이전트가 언제, 무엇을, 왜 썼는지 기록해요.",
          "Which agent used what, when, and why."
        )}</li>
        <li><strong>${L("민감한 건 금지", "Sensitive items stay off")}</strong>${L(
          "신분증·계좌·카드는 기본으로 에이전트가 못 써요.",
          "ID cards, bank accounts and cards are off-limits to agents by default."
        )}</li>
      </ul>
      <p class="more"><a href="${sec}#agents">${L("에이전트가 볼 수 있는 것과 없는 것", "What agents can and cannot see")}</a></p>
    </div>
    <figure class="shot-agent">
      ${shot(IMG, "agent", L, L("Presto가 에이전트의 로그인 요청을 묻는 창", "Presto asking whether an agent may sign in"), 420, 352, "crop")}
    </figure>
  </div>
</section>

<section class="sec sec-ivory" id="free">
  <div class="wrap free">
    <h2>${L("무료예요. 앞으로도.", "Free. For good.")}</h2>
    <p class="lede">${L("유료 플랜도, 체험 기간도, 나중에 잠기는 기능도 없어요.", "No paid plan, no trial, no features locked away later.")}</p>
    <div class="free-cols">
      <p><strong>${L("낼 돈이 없어요", "Nothing to pay for")}</strong>${L(
        "우리 서버가 없으니 구독도 없어요. 모든 기능이 무료예요.",
        "No server means no subscription. Every feature is free."
      )}</p>
      <p><strong>${L("코드는 모두 공개", "All the code is open")}</strong>${L(
        "MIT 라이선스예요. 누구나 읽고, 고치고, 직접 빌드할 수 있어요.",
        "MIT licensed. Anyone can read it, change it and build it."
      )}</p>
      <p><strong>${L("광고도 추적도 없어요", "No ads, no tracking")}</strong>${L(
        "앱도, 이 사이트도 아무것도 모으지 않아요.",
        "Neither the apps nor this site collect anything."
      )}</p>
    </div>
  </div>
</section>

<section class="sec sec-line" id="progress">
  <div class="wrap">
    <h2>${L("지금 어디까지 왔나요", "Where we are")}</h2>
    <ol class="steps">
      <li class="now"><span class="step-n">1</span><div><strong>${L("컴퓨터 앱 · 브라우저 확장 · CLI", "Computer apps · browser extensions · CLI")}</strong><p>${L(
        "금고와 암호, 명령줄 도구는 만들었어요. 앱과 확장을 만드는 중이에요.",
        "The vault, the encryption and the command line tool are done. The apps and extensions are underway."
      )}</p><span class="state"><span class="dot dot-now"></span>${L("만드는 중", "In progress")}</span></div></li>
      <li><span class="step-n">2</span><div><strong>${L("클라우드 폴더로 동기화", "Sync through your cloud folder")}</strong><p>${L("iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV.", "iCloud Drive, Dropbox, Google Drive, OneDrive, WebDAV.")}</p><span class="state"><span class="dot"></span>${L("다음", "Next")}</span></div></li>
      <li><span class="step-n">3</span><div><strong>${L("iPhone · Android 앱과 자동 입력", "iPhone and Android apps with autofill")}</strong><p>${L("키보드 위에서 바로 채워요.", "Fill right above the keyboard.")}</p><span class="state"><span class="dot"></span>${L("계획", "Planned")}</span></div></li>
      <li><span class="step-n">4</span><div><strong>${L("패스키 · 공유 · 외부 보안 감사", "Passkeys · sharing · outside security audit")}</strong><p>${L("가족·팀과 금고를 나눠 쓰고, 밖의 전문가에게 검사를 받아요.", "Share vaults with family or a team, and get checked by outside experts.")}</p><span class="state"><span class="dot"></span>${L("계획", "Planned")}</span></div></li>
    </ol>
  </div>
</section>

<section class="sec sec-lime" id="download">
  <div class="wrap get">
    <div class="get-head">
      ${mark("get-mark")}
      <h2>${L("짠, 하고 들어가 보세요.", "Ready when you are.")}</h2>
      <p class="lede">${L("나오면 여기서 받을 수 있어요.", "Downloads will be right here.")}</p>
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
    <h2>${L("자주 묻는 질문", "Questions")}</h2>
    <div class="faq-list">
      <details>
        <summary>${L("마스터 비밀번호를 잊어버렸어요.", "I forgot my master password.")}</summary>
        <p>${L(
          "처음 만들 때 받은 복구 키 12단어로 금고를 열고 새 비밀번호를 정하면 돼요. 서버가 없어서 우리가 대신 찾아 줄 수는 없어요. 그래서 복구 키는 꼭 종이에 적거나 인쇄해 두세요.",
          "Open the vault with the 12-word recovery key you got at the start, then set a new password. There is no server, so we cannot reset it for you. Write the recovery key down or print it."
        )}</p>
      </details>
      <details>
        <summary>${L("기기를 잃어버렸어요.", "I lost my device.")}</summary>
        <p>${L(
          "금고는 클라우드 폴더와 다른 기기에도 있어요. 새 기기에서 마스터 비밀번호와 비밀 키(복구 키트에 적혀 있어요)를 넣거나, 복구 키 12단어로 열면 돼요. 잃어버린 기기는 잠겨 있어서, 주운 사람은 열 수 없어요.",
          "Your vault is also in your cloud folder and on your other devices. On a new device, enter your master password and secret key (it is in your recovery kit), or use the 12-word recovery key. The lost device is locked, so whoever finds it cannot open it."
        )}</p>
      </details>
      <details>
        <summary>${L("1Password, Bitwarden, Chrome에서 옮길 수 있나요?", "Can I switch from 1Password, Bitwarden or Chrome?")}</summary>
        <p>${L(
          "네. 쓰던 곳에서 내보낸 파일을 넣으면 돼요. 1Password, Bitwarden, Chrome, Apple 암호 같은 파일은 Presto가 알아서 알아보고, 이미 있는 항목은 건너뛰어요. 떠날 때도 똑같이 CSV나 JSON으로 내보낼 수 있어요.",
          "Yes. Export from your old app and import the file. Presto recognizes files from 1Password, Bitwarden, Chrome, Apple Passwords and more, and skips items you already have. Leaving works the same way: export to CSV or JSON."
        )}</p>
      </details>
      <details>
        <summary>${L("인터넷이 없어도 되나요?", "Does it work offline?")}</summary>
        <p>${L(
          "네. 금고는 기기 안에도 있어서 열기, 채우기, 고치기가 다 돼요. 인터넷이 다시 연결되면 다른 기기와 맞춰요.",
          "Yes. The vault is on your device, so unlocking, filling and editing all work. Your devices catch up when you are back online."
        )}</p>
      </details>
      <details>
        <summary>${L("Presto가 없어지면 어떻게 돼요?", "What if Presto goes away?")}</summary>
        <p>${L(
          "우리 서버가 없으니 꺼질 것도 없어요. 앱은 계속 돌아가고, 금고 파일은 내 폴더에 그대로 있어요. 코드가 공개돼 있어서 누구든 이어서 빌드할 수 있어요.",
          "There is no server to shut down. The apps keep working and the vault file stays in your folder. The code is open, so anyone can keep building it."
        )}</p>
      </details>
      <details>
        <summary>${L("이름이 왜 Presto예요?", "Why “Presto”?")}</summary>
        <p>${L(
          "마술사가 「짠!」 할 때 외치는 말이에요. 비밀번호를 안 쳐도 짠 하고 들어가니까요.",
          "It is what a magician says at the big reveal. You don't type the password, and presto, you're in."
        )}</p>
      </details>
    </div>
  </div>
</section>
`;
}
