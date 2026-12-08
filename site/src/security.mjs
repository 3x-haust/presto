import { GITHUB } from "./layout.mjs";

export default function security({ L }) {
  const state = (kind) => {
    const label = {
      done: L("적용됨", "Built"),
      now: L("개발 중", "In progress"),
      plan: L("계획", "Planned"),
    }[kind];
    return `<span class="state"><span class="dot dot-${kind}"></span>${label}</span>`;
  };
  const algo = (name, what, kind) =>
    `<div class="algo"><dt>${name}</dt><dd><p>${what}</p>${state(kind)}</dd></div>`;

  return `
<section class="page-head">
  <div class="wrap narrow">
    <h1>${L("보안 설계", "Security design")}</h1>
    <p class="hero-lede">${L(
      "Presto에는 서버가 없어요. 보호할 대상은 기기와, 내 클라우드 폴더에 있는 암호화된 금고 파일이에요. 이 페이지는 그 파일을 어떻게 암호화하는지 설명해요.",
      "Presto has no server. What needs protecting is your device and the encrypted vault file in your cloud folder. This page explains how that file is encrypted."
    )}</p>
  </div>
</section>

<section class="sec sec-tight" id="keys">
  <div class="wrap narrow">
    <h2>${L("두 개의 키로 잠금", "Two keys lock the vault")}</h2>
    <p>${L(
      "금고를 열려면 금고 비밀번호와 기기에만 있는 비밀 키가 모두 필요해요. 두 값으로 금고 키를 열고, 금고 키로 항목마다 있는 키를 열어요.",
      "Opening the vault takes both your vault password and a secret key that exists only on your devices. Together they open the vault key, which opens a separate key for each item."
    )}</p>
  </div>

  <div class="wrap">
    <figure class="diagram" aria-label="${L(
      "금고 비밀번호와 기기 비밀 키가 금고 키를 열고, 금고 키가 항목별 키를 열어요. 12개 단어로 된 복구 키로도 금고 키를 열 수 있어요.",
      "The vault password and the device secret key open the vault key, which opens one key per item. The 12-word recovery key can also open the vault key."
    )}">
      <div class="d-row d-two">
        <div class="d-box"><strong>${L("금고 비밀번호", "Vault password")}</strong><span>${L("나만 알고 있음", "Only you know it")}</span></div>
        <div class="d-box"><strong>${L("기기 비밀 키", "Device secret key")}</strong><span>${L("내 기기에만 · P1-…", "Only on your devices · P1-…")}</span></div>
      </div>
      <svg class="d-join" viewBox="0 0 400 48" preserveAspectRatio="none" aria-hidden="true"><path d="M100 0v14q0 10 10 10h80q10 0 10 10v14M300 0v14q0 10-10 10h-80q-10 0-10 10" vector-effect="non-scaling-stroke"/></svg>
      <p class="d-step">Argon2id + HKDF</p>
      <div class="d-row d-mid">
        <span></span>
        <div class="d-box d-key"><strong>${L("금고 키", "Vault key")}</strong><span>${L("금고 하나에 하나", "One per vault")}</span></div>
        <div class="d-box d-alt"><strong>${L("복구 키", "Recovery key")}</strong><span>${L("12개 단어 · 종이에 보관", "12 words · kept on paper")}</span></div>
      </div>
      <svg class="d-fan" viewBox="0 0 600 48" preserveAspectRatio="none" aria-hidden="true"><path d="M300 0v48M300 14q0 10-10 10H110q-10 0-10 10v14M300 14q0 10 10 10h180q10 0 10 10v14" vector-effect="non-scaling-stroke"/></svg>
      <p class="d-step">XChaCha20-Poly1305</p>
      <div class="d-row d-three">
        <div class="d-box"><strong>${L("항목 키", "Item key")}</strong><span>${L("메일 로그인", "Mail login")}</span></div>
        <div class="d-box"><strong>${L("항목 키", "Item key")}</strong><span>${L("카드", "Card")}</span></div>
        <div class="d-box"><strong>${L("항목 키", "Item key")}</strong><span>${L("와이파이", "Wi-Fi")}</span></div>
      </div>
    </figure>
  </div>

  <div class="wrap narrow">
    <ul class="points">
      <li><strong>${L("파일이 유출되면", "If the file leaks")}</strong>${L(
        "비밀 키 없이는 비밀번호 대입 공격을 시작할 수도 없어요. 비밀 키는 클라우드에 올라가지 않아요.",
        "Without the secret key, nobody can even start guessing passwords against it. The secret key never goes to the cloud."
      )}</li>
      <li><strong>${L("항목별 키", "Per-item keys")}</strong>${L(
        "항목마다 키가 다르고 금고에 묶여 있어서, 바꿔치기하거나 다른 금고로 옮긴 항목은 열리지 않아요.",
        "Every item has its own key and is bound to its vault, so swapped or moved items won't open."
      )}</li>
      <li><strong>${L("복구 키", "Recovery key")}</strong>${L(
        "설정할 때 12개 단어를 받아요. 비밀번호를 잊으면 이 단어로 금고를 열고 새 비밀번호를 설정해요. 새 복구 키를 만들면 이전 키는 사용할 수 없어요.",
        "You get 12 words at setup. If you forget your password, they open the vault so you can set a new one. A new recovery key retires the old one."
      )}</li>
    </ul>
  </div>
</section>

<section class="sec sec-tight sec-line" id="algorithms">
  <div class="wrap narrow">
    <h2>${L("암호 알고리즘", "Algorithms")}</h2>
    <p>${L(
      "암호를 직접 만들지 않아요. 널리 검증된 오픈소스 라이브러리만 사용해요.",
      "Presto doesn't invent cryptography. It uses only widely reviewed open source libraries."
    )}</p>
    <dl class="algos">
      ${algo("Argon2id", L(
        "비밀번호를 키로 바꿔요. 일부러 느리고 메모리를 많이 써서(3회, 64MiB, 병렬 4) 대입 공격 비용을 높여요.",
        "Turns your password into a key. It is slow and memory-hungry on purpose (3 passes, 64 MiB, 4 lanes) so guessing is expensive."
      ), "done")}
      ${algo("HKDF-SHA256", L(
        "비밀번호에서 나온 키와 기기 비밀 키를 하나의 키로 합쳐요.",
        "Mixes the password-derived key with the device secret key into one key."
      ), "done")}
      ${algo("XChaCha20-Poly1305", L(
        "모든 항목과 키를 암호화해요. 한 바이트라도 바뀌면 열리지 않아요.",
        "Encrypts every item and every key. If a single byte changes, it won't open."
      ), "done")}
      ${algo("X25519 + ML-KEM-768", L(
        "공유 금고와 새 기기 추가에 쓸 키 교환 방식이에요. 기존 암호와 양자 내성 암호를 함께 써서 둘 다 깨져야 열려요. ML-KEM은 정형 검증된 libcrux 구현을 사용해요. 암호 코드는 적용됐고, 공유와 기기 추가 화면은 계획 중이에요.",
        "Key exchange for shared vaults and new devices. A classic and a quantum-resistant algorithm work together, so both would have to break. ML-KEM comes from libcrux, a formally verified implementation. The code is in; sharing and adding devices are planned."
      ), "done")}
      ${algo("Ed25519 + ML-DSA", L(
        "공유한 사람을 확인하는 서명이에요. 마찬가지로 두 방식을 함께 써요.",
        "Signatures that prove who sent a share, again pairing a classic and a quantum-resistant algorithm."
      ), "plan")}
      ${algo(L("BIP39 12단어", "BIP39, 12 words"), L(
        "복구 키를 적기 쉬운 단어로 표시해요.",
        "Shows the recovery key as words that are easy to write down."
      ), "done")}
    </dl>
  </div>
</section>

<section class="sec sec-tight sec-line" id="cloud">
  <div class="wrap narrow">
    <h2>${L("클라우드 폴더가 보는 것", "What your cloud folder sees")}</h2>
    <p>${L(
      "iCloud Drive나 Dropbox에는 암호화된 파일만 올라가요. 그래도 아래 왼쪽 항목은 보여요.",
      "Only encrypted files go to iCloud Drive, Dropbox and the like. The left column is still visible."
    )}</p>
    <div class="cmp">
      <div class="cmp-col">
        <h3><span class="dot dot-seen"></span>${L("볼 수 있어요", "Can see")}</h3>
        <ul>
          <li>${L("Presto 금고 파일이 있다는 것과 그 크기", "That there is a Presto vault file, and its size")}</li>
          <li>${L("항목이 몇 개인지", "How many items there are")}</li>
          <li>${L("항목을 언제, 어느 기기가 고쳤는지 (기기 이름이 아닌 무작위 id)", "When an item changed and which device changed it (a random id, not a device name)")}</li>
          <li>${L("어떤 항목이 지워졌다는 표시", "That an item was deleted")}</li>
        </ul>
      </div>
      <div class="cmp-col">
        <h3><span class="dot dot-hidden"></span>${L("볼 수 없어요", "Cannot see")}</h3>
        <ul>
          <li>${L("항목 이름, 종류, 사이트 주소", "Item names, types and websites")}</li>
          <li>${L("아이디, 비밀번호, 인증 코드, 패스키", "Usernames, passwords, one-time codes, passkeys")}</li>
          <li>${L("카드·계좌·신분증 번호, 메모, 첨부 파일", "Card, account and ID numbers, notes, attachments")}</li>
          <li>${L("금고 비밀번호와 기기 비밀 키", "Your vault password and device secret key")}</li>
        </ul>
      </div>
    </div>
    <p class="aside-note">${L(
      "클라우드가 파일을 수정할 수는 있어요. 하지만 항목 바꿔치기, 삭제 위조, 이전 버전으로 되돌리기는 Presto가 감지하고 거부해요.",
      "The cloud could still change the file. But if it swaps items, fakes a deletion or rolls the vault back to an older version, Presto detects it and refuses it."
    )}</p>
  </div>
</section>

<section class="sec sec-tight sec-line" id="agents">
  <div class="wrap narrow">
    <h2>${L("AI 에이전트가 보는 것", "What AI agents see")}</h2>
    <p>${L(
      "에이전트는 Presto의 명령줄 도구를 사용해요. Presto는 요청한 쪽을 확인하고, 에이전트에게는 훨씬 좁은 범위만 보여 줘요.",
      "Agents use Presto's command line tool. Presto checks who is asking and gives agents a much narrower view."
    )}</p>
    <div class="cmp">
      <div class="cmp-col">
        <h3><span class="dot dot-seen"></span>${L("볼 수 있어요", "Can see")}</h3>
        <ul>
          <li>${L("항목 이름, 사이트, 칸 이름(아이디·비밀번호 같은)", "Item names, websites and field labels (like username, password)")}</li>
          <li>${L("비밀이 아닌 값 (신분증 종류는 빼고)", "Values that are not secret (never for ID documents)")}</li>
          <li>${L("승인 후 채우기 결과(「채움」)만", "After an approved fill, only “filled”")}</li>
        </ul>
      </div>
      <div class="cmp-col">
        <h3><span class="dot dot-hidden"></span>${L("볼 수 없어요", "Cannot see")}</h3>
        <ul>
          <li>${L("비밀번호, 인증 코드, 카드 번호 같은 비밀 값", "Passwords, one-time codes, card numbers or any secret value")}</li>
          <li>${L("‘사용 안 함’ 항목 (목록에도 표시되지 않음)", "Items set to Never (not even in the list)")}</li>
          <li>${L("값 표시, 복사, 내보내기 (사람만 가능)", "Revealing, copying and exporting (people only)")}</li>
          <li>${L("액세스 규칙 (변경 불가)", "The access rules (can't change them)")}</li>
        </ul>
      </div>
    </div>
    <ul class="points">
      <li><strong>${L("승인이 필요한 작업", "Needs your approval")}</strong>${L(
        "브라우저에 채우기, 삭제, 가져오기, 프로그램에 API 키 전달(값은 프로그램에만 전달되고 에이전트에게는 표시되지 않음).",
        "Filling a browser, deleting, importing, and handing an API key to a program (the program gets it, the agent never sees it)."
      )}</li>
      <li><strong>${L("주소 확인", "Site check")}</strong>${L(
        "채우기 직전에 에이전트 브라우저의 주소를 다시 확인하고, 항목의 사이트와 정확히 일치할 때만 채워요.",
        "Right before filling, Presto reads the agent browser's address again and fills only on an exact match."
      )}</li>
      <li><strong>${L("기본값", "Defaults")}</strong>${L(
        "에이전트는 기본으로 금고가 잠금 해제된 동안만 사용할 수 있어요. 신분증·카드·은행 계좌는 기본값이 ‘사용 안 함’이에요.",
        "By default, agents can only use the vault while it's unlocked. ID documents, cards and bank accounts default to Never."
      )}</li>
      <li><strong>${L("활동 기록", "Activity log")}</strong>${L(
        "무엇을, 언제, 어떤 에이전트가, 왜 썼는지 기기마다 암호화해 기록해요.",
        "What was used, when, by which agent and why, kept on each device and encrypted."
      )}</li>
    </ul>
    <p class="aside-note">${state("now")} ${L(
      "지금은 명령줄에서 Mac 확인 창으로 승인해요. Touch ID 승인과 에이전트 브라우저에 채우기는 앱과 함께 개발 중이에요.",
      "Today the command line asks through a Mac confirmation window. Touch ID approval and filling the agent's browser are being built with the app."
    )}</p>
  </div>
</section>

<section class="sec sec-tight sec-line" id="device">
  <div class="wrap narrow">
    <h2>${L("기기 안에서", "On your device")}</h2>
    <ul class="points">
      <li><strong>${L("피싱 방지", "Phishing")}</strong>${L(
        "사이트 주소가 정확히 일치할 때만 채워요. 비슷한 가짜 주소에는 채우지 않아요.",
        "Presto fills only when the address truly matches. Look-alike addresses get nothing."
      )}</li>
      <li><strong>${L("자동 잠금", "Auto-lock")}</strong>${L(
        "15분부터 1주까지 설정할 수 있어요. 잠금 해제된 동안 키는 Mac 키체인에 보관해요.",
        "Pick anything from 15 minutes to a week. While unlocked, the key is held in the Mac keychain."
      )}</li>
      <li><strong>${L("클립보드", "Clipboard")}</strong>${L(
        "복사한 비밀번호는 30초 후 지워져요.",
        "A copied password is cleared after 30 seconds."
      )}</li>
      <li><strong>${L("메모리", "Memory")}</strong>${L(
        "사용한 비밀 값은 메모리에서 지워요.",
        "Secret values are wiped from memory once used."
      )}</li>
    </ul>
  </div>
</section>

<section class="sec sec-tight sec-line" id="open">
  <div class="wrap narrow">
    <h2>${L("오픈소스", "Open source")}</h2>
    <p>${L(
      "앱, 확장 프로그램, 명령줄 도구, 이 사이트 모두 MIT 라이선스예요.",
      "The apps, extensions, command line tool and this site are all MIT licensed."
    )}</p>
    <dl class="algos">
      ${algo(L("공개 코드", "Open code"), L("모든 코드를 GitHub에 공개해요. 공개 날짜는 아직 정하지 않았어요.", "Everything goes on GitHub. The public date isn't set yet."), "now")}
      ${algo(L("재현 가능한 빌드", "Reproducible builds"), L("누가 빌드해도 배포된 앱과 같은 파일이 나와서, 받은 앱이 공개 코드와 같은지 확인할 수 있어요.", "Anyone who builds the code gets the exact files that ship, so you can check the app matches the source."), "plan")}
      ${algo(L("서명된 업데이트", "Signed updates"), L("컴퓨터 앱은 서명된 업데이트만 받아요. 휴대폰은 앱스토어로만 업데이트해요.", "Computer apps accept only signed updates. Phones update through their app stores."), "plan")}
      ${algo(L("위협 모델 공개", "Published threat model"), L("무엇을 막고 무엇을 막지 못하는지 문서로 공개해요.", "A written account of what Presto defends against and what it doesn't."), "plan")}
    </dl>
  </div>
</section>

<section class="sec sec-tight sec-line" id="not-yet">
  <div class="wrap narrow">
    <h2>${L("아직 안 된 것", "Not yet")}</h2>
    <ul class="plain">
      <li>${L("외부 보안 감사를 아직 받지 않았어요. 4단계에 계획돼 있어요.", "No outside security audit yet. It's planned for stage 4.")}</li>
      <li>${L("재현 가능한 빌드, 서명된 업데이트, 위협 모델 문서는 계획 중이에요.", "Reproducible builds, signed updates and the threat model document are planned.")}</li>
      <li>${L("앱과 명령줄 도구 사이의 통신은 아직 상대 프로그램의 코드 서명을 확인하지 않아요. 같은 사용자로 실행되는 프로그램은 접근할 수 있어요(대부분의 로컬 앱 통신과 같은 수준). 고칠 계획이에요.", "The channel between the app and the command line tool doesn't yet check the other program's code signature, so any program running as you can talk to it, like most local app channels. A fix is planned.")}</li>
      <li>${L("승인은 Touch ID로 받아요. Touch ID가 없는 Mac에서는 시스템 창으로 묻는데, 손쉬운 사용 권한이 있는 다른 프로그램이 이 창을 누를 수 있어요.", "Approvals use Touch ID. On a Mac without Touch ID they fall back to a system dialog, which another program with Accessibility permission could click.")}</li>
      <li>${L("유출된 비밀번호 확인은 준비만 되어 있어요. 켜도 비밀번호 자체는 보내지 않아요.", "The breached-password check is prepared but not switched on. Even then, your password is never sent.")}</li>
      <li>${L("공유 금고, QR로 기기 추가, 패스키, 휴대폰 앱은 계획 중이에요.", "Shared vaults, adding a device by QR, passkeys and the phone apps are planned.")}</li>
    </ul>
  </div>
</section>

<section class="sec sec-tight sec-line" id="report">
  <div class="wrap narrow">
    <h2>${L("문제를 찾았나요?", "Found a problem?")}</h2>
    <p>${L(
      "보안 문제는 공개 이슈가 아닌 GitHub 비공개 보고로 알려 주세요.",
      "Please report security issues privately through GitHub, not in a public issue."
    )} <a href="${GITHUB}">${L("비공개로 보고하기", "Report privately")}</a></p>
  </div>
</section>
`;
}
