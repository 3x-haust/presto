import { motion } from "motion/react";
import type { ReactNode } from "react";
import styled from "styled-components";

import { REPORT, useL } from "./graphics";
import { PrestoLayout } from "./Layout";
import { AgentView } from "./security/AgentView";
import { CloudView } from "./security/CloudView";
import { KeyDiagram } from "./security/KeyDiagram";
import { Reveal, State, ease, rise, type StateKind } from "./security/parts";

function Head({ id, eyebrow, title, children }: { id: string; eyebrow: string; title: string; children?: ReactNode }) {
  return (
    <Reveal className="head">
      <p className="eyebrow">{eyebrow}</p>
      <h2 id={`${id}-title`}>{title}</h2>
      {children}
    </Reveal>
  );
}

function Checks({ title, kind, items }: { title: string; kind: "seen" | "hidden"; items: string[] }) {
  return (
    <div className="checks">
      <h3>
        <span className={`dot dot-${kind}`} aria-hidden="true" />
        {title}
      </h3>
      <ul>
        {items.map((s) => (
          <li key={s}>{s}</li>
        ))}
      </ul>
    </div>
  );
}

function StatusList({ rows }: { rows: [StateKind, string, string?][] }) {
  return (
    <ul className="status">
      {rows.map(([kind, title, body], i) => (
        <motion.li key={title} {...rise(0.05 * i)}>
          <State kind={kind} />
          <div>
            <strong>{title}</strong>
            {body ? <p>{body}</p> : null}
          </div>
        </motion.li>
      ))}
    </ul>
  );
}

export function PrestoSecurity() {
  const L = useL();

  const jumps: [string, string][] = [
    ["keys", L("키 구조", "Keys")],
    ["cloud", L("클라우드", "Cloud")],
    ["agents", L("AI 에이전트", "AI agents")],
    ["device", L("기기", "Device")],
    ["algorithms", L("알고리즘", "Algorithms")],
    ["open", L("오픈소스", "Open source")],
    ["not-yet", L("아직 못 한 것", "Not done yet")],
  ];

  const algos: [string, StateKind, string, string?][] = [
    [
      "Argon2id",
      "done",
      L(
        "금고 비밀번호를 키로 바꿔요. 일부러 느리고 메모리를 많이 쓰게 해서, 비밀번호를 하나씩 넣어 보는 공격에 시간과 돈이 많이 들어요.",
        "Turns your vault password into a key. It is slow and memory-hungry on purpose, so guessing passwords one by one costs a lot of time and money.",
      ),
      L("3회 · 64 MiB · 병렬 4", "3 passes · 64 MiB · 4 lanes"),
    ],
    ["HKDF-SHA256", "done", L("Argon2id에서 나온 키와 비밀 키를 섞어서 키 하나로 만들어요.", "Mixes the key from Argon2id with your secret key into one key.")],
    [
      "XChaCha20-Poly1305",
      "done",
      L("항목과 키를 모두 이걸로 암호화해요. 한 바이트만 바뀌어도 열리지 않아요.", "Encrypts every item and every key. If a single byte changes, it won't open."),
    ],
    [
      "X25519 + ML-KEM-768",
      "done",
      L(
        "항목을 다른 사람과 공유할 때 쓰는 키 교환이에요. 기존 방식과 양자 내성 방식을 같이 써서, 둘 다 깨져야 열려요. ML-KEM은 정형 검증된 libcrux 구현을 써요.",
        "Key exchange for sharing items with someone else. A classic and a quantum-resistant method work together, so both would have to break. ML-KEM comes from libcrux, a formally verified implementation.",
      ),
    ],
    [
      "Ed25519 + ML-DSA",
      "plan",
      L("공유를 보낸 사람이 맞는지 확인하는 서명이에요. 여기서도 두 방식을 같이 써요.", "Signatures that prove who sent a share. Again a classic and a quantum-resistant method together."),
    ],
    [L("BIP39 12단어", "BIP39, 12 words"), "done", L("복구 키를 종이에 받아 적기 쉬운 단어 12개로 보여 줘요.", "Shows the recovery key as 12 words that are easy to write down.")],
  ];

  return (
    <PrestoLayout page="security">
      <Page>
        <section className="intro wrap">
          <motion.p className="eyebrow" {...rise(0)}>
            {L("보안 설계", "Security design")}
          </motion.p>
          <motion.h1 {...rise(0.05)}>{L("Presto는 비밀번호를 이렇게 지켜요", "How Presto keeps your passwords safe")}</motion.h1>
          <motion.p className="lede" {...rise(0.1)}>
            {L(
              "Presto에는 서버가 없어요. 금고는 암호화된 파일 하나로 내 클라우드 폴더에 있고, 그 파일을 여는 비밀 키는 내 기기에만 있어요. 이 페이지에는 파일을 어떻게 잠그는지와 아직 못 한 일까지 적었어요.",
              "Presto has no server. Your vault is one encrypted file in your own cloud folder, and the secret key that opens it stays on your devices. This page shows how that file is locked, and what we haven't finished yet.",
            )}
          </motion.p>
          <motion.nav className="jumps" aria-label={L("이 페이지에서", "On this page")} {...rise(0.15)}>
            {jumps.map(([id, label]) => (
              <a key={id} href={`#${id}`}>
                {label}
              </a>
            ))}
          </motion.nav>
        </section>

        <section className="sec wrap" id="keys" aria-labelledby="keys-title">
          <Head id="keys" eyebrow={L("키 구조", "Keys")} title={L("금고는 어떻게 잠기나요?", "How is the vault locked?")}>
            <p className="sub">
              {L(
                "금고를 열려면 금고 비밀번호와 비밀 키가 둘 다 있어야 해요. 비밀 키는 P1-로 시작하는 긴 문자열인데, 내 기기에만 있고 클라우드에는 올라가지 않아요. 두 값을 합쳐 금고 키를 열고, 금고 키로 항목마다 따로 있는 항목 키를 열어요.",
                "To open the vault you need both your vault password and your secret key. The secret key is a long string that starts with P1-. It lives only on your devices and never goes to the cloud. Together the two open the vault key, and the vault key opens a separate item key for each item.",
              )}
            </p>
          </Head>
          <KeyDiagram />
          <div className="cases">
            <Reveal className="case">
              <h3>{L("금고 파일이 새어 나가면", "If the vault file leaks")}</h3>
              <p>
                {L(
                  "비밀 키가 없으면 비밀번호를 하나씩 넣어 보는 공격을 시작할 수도 없어요. 비밀 키는 클라우드에 없으니 파일만 가져가서는 부족해요.",
                  "Without the secret key, nobody can even start guessing passwords against it. The secret key is not in the cloud, so the file alone is not enough.",
                )}
              </p>
            </Reveal>
            <Reveal className="case" delay={0.08}>
              <h3>{L("누가 항목을 바꿔치기하면", "If someone swaps items")}</h3>
              <p>
                {L(
                  "항목 키는 항목마다 다르고 그 금고에 묶여 있어요. 바꿔치기한 항목이나 다른 금고에서 옮겨 온 항목은 열리지 않아요.",
                  "Each item has its own item key, bound to its vault. An item that was swapped or moved in from another vault won't open.",
                )}
              </p>
            </Reveal>
            <Reveal className="case" delay={0.16}>
              <h3>{L("금고 비밀번호를 잊으면", "If you forget the vault password")}</h3>
              <p>
                {L(
                  "처음 설정할 때 12개 단어로 된 복구 키를 받아요. 이 단어로 금고를 열고 새 금고 비밀번호를 정하면 돼요. 복구 키를 새로 만들면 예전 복구 키로는 더 이상 열 수 없어요.",
                  "At setup you get a recovery key of 12 words. Use them to open the vault and choose a new vault password. If you make a new recovery key, the old one stops working.",
                )}
              </p>
            </Reveal>
          </div>
          <Reveal className="tradeoff">
            <p>
              {L(
                "금고 비밀번호도 잊고 복구 키도 잃어버리면 금고는 누구도 열 수 없어요. 서버가 없어서 Presto도 대신 열어 줄 방법이 없어요. 복구 키는 종이에 적어서 집에 두세요.",
                "If you forget the vault password and also lose the recovery key, nobody can open the vault. There is no server, so Presto can't open it for you either. Write the recovery key on paper and keep it at home.",
              )}
            </p>
          </Reveal>
        </section>

        <section className="sec wrap" id="cloud" aria-labelledby="cloud-title">
          <Head id="cloud" eyebrow={L("클라우드", "Cloud")} title={L("클라우드 폴더에서는 무엇이 보이나요?", "What can your cloud folder see?")}>
            <p className="sub">
              {L(
                "iCloud Drive나 Dropbox에는 기기에서 암호화한 파일만 올라가요. 아래는 같은 GitHub 항목을 내 기기에서 볼 때와 클라우드에 저장된 모습을 나란히 놓은 거예요.",
                "Only files encrypted on your device go to iCloud Drive, Dropbox and the like. Below is the same GitHub item as your device shows it, next to what is stored in the cloud.",
              )}
            </p>
          </Head>
          <CloudView />
          <Reveal className="cv-note">
            <p>
              {L(
                "파일 속 항목 하나를 줄여서 보여 줬어요. 항목 이름, 사이트, 아이디, 비밀번호는 모두 data 안에 암호화돼 있어요.",
                "That is one item from the file, shortened. The item name, website, username and password are all encrypted inside data.",
              )}
            </p>
          </Reveal>
          <Reveal className="pair">
            <Checks
              kind="seen"
              title={L("클라우드가 알 수 있는 것", "What the cloud can tell")}
              items={[
                L("Presto 금고 파일이 있다는 것과 파일 크기", "That there is a Presto vault file, and its size"),
                L("항목이 몇 개인지", "How many items there are"),
                L("항목을 언제, 어느 기기가 고쳤는지 (기기 이름 대신 무작위 id)", "When an item changed and which device changed it (a random id, not the device name)"),
                L("어떤 항목이 지워졌다는 표시", "That an item was deleted"),
              ]}
            />
            <Checks
              kind="hidden"
              title={L("클라우드가 알 수 없는 것", "What the cloud cannot tell")}
              items={[
                L("항목 이름, 종류, 사이트 주소", "Item names, types and websites"),
                L("아이디, 비밀번호, 일회용 코드, 패스키", "Usernames, passwords, one-time codes, passkeys"),
                L("카드·계좌·신분증 번호, 메모, 첨부 파일", "Card, account and ID numbers, notes, attachments"),
                L("금고 비밀번호와 비밀 키", "Your vault password and secret key"),
              ]}
            />
          </Reveal>
          <Reveal className="tradeoff">
            <p>
              {L(
                "클라우드가 파일을 고칠 수는 있어요. 그래도 항목을 바꿔치기하거나, 지우지 않은 항목을 지운 것처럼 꾸미거나, 금고를 예전 버전으로 되돌리면 Presto가 알아채고 받아들이지 않아요.",
                "The cloud can still change the file. If it swaps items, makes it look like an item was deleted, or rolls the vault back to an older version, Presto notices and refuses the change.",
              )}
            </p>
          </Reveal>
        </section>

        <Band id="agents" aria-labelledby="agents-title">
          <div className="band-in">
            <div className="band-copy">
              <Head id="agents" eyebrow={L("AI 에이전트", "AI agents")} title={L("AI 에이전트에게는 무엇이 보이나요?", "What can AI agents see?")}>
                <p className="sub">
                  {L(
                    "에이전트는 Presto 명령줄 도구로 금고를 써요. Presto는 요청한 쪽이 에이전트인지 확인하고, 에이전트에게는 사람에게보다 훨씬 적게 보여 줘요.",
                    "Agents use the vault through Presto's command line tool. Presto checks whether a request comes from an agent, and shows an agent much less than it shows you.",
                  )}
                </p>
              </Head>
              <Reveal className="pair pair-band">
                <Checks
                  kind="seen"
                  title={L("에이전트가 볼 수 있는 것", "What agents can see")}
                  items={[
                    L("항목 이름, 사이트, 칸 이름 (아이디, 비밀번호 같은)", "Item names, websites and field labels (like username or password)"),
                    L("비밀이 아닌 값 (신분증 종류 항목은 이것도 안 보여요)", "Values that are not secret (not even these for ID documents)"),
                    L("승인받은 채우기의 결과 「채움」 한 줄", "After an approved fill, just the word “filled”"),
                  ]}
                />
                <Checks
                  kind="hidden"
                  title={L("에이전트가 볼 수 없는 것", "What agents cannot see")}
                  items={[
                    L("비밀번호, 일회용 코드, 카드 번호 같은 비밀 값", "Passwords, one-time codes, card numbers and other secret values"),
                    L("‘사용 안 함’으로 둔 항목 (목록에도 안 나와요)", "Items set to Never (they don't show up in the list)"),
                    L("값 보기, 복사, 내보내기 (사람만 할 수 있어요)", "Revealing, copying and exporting (people only)"),
                    L("접근 규칙 (에이전트는 바꿀 수 없어요)", "The access rules (agents can't change them)"),
                  ]}
                />
              </Reveal>
            </div>
            <AgentView />
          </div>
          <div className="band-in band-rules">
            <Reveal className="rule">
              <h3>{L("내 승인이 필요한 일", "Needs your approval")}</h3>
              <p>
                {L(
                  "브라우저에 채우기, 삭제, 가져오기, 프로그램에 API 키 넘기기는 매번 내가 승인해야 해요. API 키는 그 프로그램에만 가고 에이전트에게는 보이지 않아요.",
                  "Filling a browser, deleting, importing and handing an API key to a program each need your approval. The API key goes only to that program; the agent never sees it.",
                )}
              </p>
            </Reveal>
            <Reveal className="rule" delay={0.06}>
              <h3>{L("채우기 전 주소 확인", "Address check before filling")}</h3>
              <p>
                {L(
                  "채우기 직전에 에이전트 브라우저의 주소를 다시 읽어요. 항목에 저장된 사이트와 정확히 같을 때만 채워요.",
                  "Right before filling, Presto reads the agent browser's address again and fills only if it exactly matches the item's website.",
                )}
              </p>
            </Reveal>
            <Reveal className="rule" delay={0.12}>
              <h3>{L("처음 설정", "Defaults")}</h3>
              <p>
                {L(
                  "에이전트는 금고가 열려 있는 동안만 쓸 수 있어요. 신분증, 카드, 은행 계좌 항목은 처음부터 ‘사용 안 함’이에요.",
                  "By default, agents can use the vault only while it is unlocked. ID documents, cards and bank accounts start out set to Never.",
                )}
              </p>
            </Reveal>
            <Reveal className="rule" delay={0.18}>
              <h3>{L("활동 기록", "Activity log")}</h3>
              <p>
                {L(
                  "어떤 에이전트가 언제 무엇을 왜 썼는지 기기마다 암호화해서 남겨요.",
                  "Which agent used what, when and why is logged on each device, encrypted.",
                )}
              </p>
            </Reveal>
            <Reveal className="band-note">
              <State kind="done" />
              <p>
                {L(
                  "승인은 Touch ID로 받아요. 승인하면 에이전트가 연 브라우저 탭이 그 사이트일 때만 확장이 채워요. 실제 기기에서 넓게 시험하는 건 아직이에요.",
                  "Approvals use Touch ID. Once you approve, the extension fills only if the agent's open tab is on that site. Wider testing on real devices is still to come.",
                )}
              </p>
            </Reveal>
          </div>
        </Band>

        <section className="sec wrap" id="device" aria-labelledby="device-title">
          <Head id="device" eyebrow={L("기기", "Device")} title={L("내 기기에서는 무엇을 막나요?", "What does Presto do on your device?")} />
          <div className="cells">
            <Reveal className="cell">
              <div className="cell-art" aria-hidden="true">
                <span className="url ok">
                  <span className="dot dot-done" />
                  github.com
                </span>
                <span className="url no">
                  <span className="dot dot-plan" />
                  github-login.com
                </span>
              </div>
              <h3>{L("가짜 사이트", "Look-alike sites")}</h3>
              <p>{L("사이트 주소가 정확히 같을 때만 채워요. 비슷하게 꾸민 가짜 주소에는 채우지 않아요.", "Presto fills only when the address matches exactly. A look-alike address gets nothing.")}</p>
            </Reveal>
            <Reveal className="cell" delay={0.06}>
              <div className="cell-art" aria-hidden="true">
                <span className="big">{L("15분 ~ 1주", "Up to 1 week")}</span>
              </div>
              <h3>{L("자동 잠금", "Auto-lock")}</h3>
              <p>{L("이 사이에서 고를 수 있어요. 금고가 열려 있는 동안 키는 Mac 키체인에 둬요.", "Pick anything from 15 minutes to a week. While the vault is unlocked, its key is held in the Mac keychain.")}</p>
            </Reveal>
            <Reveal className="cell" delay={0.12}>
              <div className="cell-art" aria-hidden="true">
                <span className="big">{L("30초", "30 sec")}</span>
              </div>
              <h3>{L("클립보드", "Clipboard")}</h3>
              <p>{L("복사한 비밀번호는 30초 뒤에 클립보드에서 지워져요.", "A copied password is cleared from the clipboard after 30 seconds.")}</p>
            </Reveal>
            <Reveal className="cell" delay={0.18}>
              <div className="cell-art" aria-hidden="true">
                <span className="mem">
                  <span>plum-Rocket</span>
                  <span className="arrow">→</span>
                  <span>00 00 00 00</span>
                </span>
              </div>
              <h3>{L("메모리", "Memory")}</h3>
              <p>{L("쓰고 난 비밀 값은 메모리에서 지워요.", "Secret values are wiped from memory once they have been used.")}</p>
            </Reveal>
          </div>
        </section>

        <section className="sec wrap" id="algorithms" aria-labelledby="algorithms-title">
          <Head id="algorithms" eyebrow={L("알고리즘", "Algorithms")} title={L("어떤 암호 방식을 쓰나요?", "Which algorithms does Presto use?")}>
            <p className="sub">
              {L(
                "암호를 직접 만들지 않아요. 많은 사람이 검토한 오픈소스 라이브러리를 가져다 써요.",
                "Presto doesn't invent its own cryptography. It uses open source libraries that many people have reviewed.",
              )}
            </p>
          </Head>
          <Reveal>
            <table className="algos">
              <thead>
                <tr>
                  <th scope="col">{L("이름", "Name")}</th>
                  <th scope="col">{L("하는 일", "What it does")}</th>
                  <th scope="col">{L("상태", "Status")}</th>
                </tr>
              </thead>
              <tbody>
                {algos.map(([name, kind, body, params]) => (
                  <tr key={name}>
                    <th scope="row">{name}</th>
                    <td>
                      {body}
                      {params ? <span className="params">{params}</span> : null}
                    </td>
                    <td>
                      <State kind={kind} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </Reveal>
        </section>

        <section className="sec wrap" id="open" aria-labelledby="open-title">
          <div className="two">
            <Head id="open" eyebrow={L("오픈소스", "Open source")} title={L("코드를 직접 볼 수 있나요?", "Can I read the code?")}>
              <p className="sub">
                {L("앱, 확장 프로그램, 명령줄 도구, 이 사이트 모두 MIT 라이선스예요.", "The apps, browser extensions, command line tool and this site are all MIT licensed.")}
              </p>
            </Head>
            <StatusList
              rows={[
                [
                  "done",
                  L("코드 공개", "Public code"),
                  L("모든 코드가 GitHub의 3x-haust/presto에 있어요. MIT 라이선스예요.", "All the code is on GitHub at 3x-haust/presto, under the MIT license."),
                ],
                [
                  "plan",
                  L("재현 가능한 빌드", "Reproducible builds"),
                  L(
                    "누가 빌드해도 배포된 앱과 똑같은 파일이 나와요. 받은 앱이 공개된 코드로 만든 게 맞는지 직접 확인할 수 있어요.",
                    "Anyone who builds the code gets the exact files that ship, so you can check that the app you downloaded matches the source.",
                  ),
                ],
                [
                  "plan",
                  L("서명된 업데이트", "Signed updates"),
                  L("컴퓨터 앱은 서명된 업데이트만 받아요. 휴대폰 앱은 앱스토어로만 업데이트해요.", "Computer apps accept only signed updates. Phone apps update only through their app stores."),
                ],
                [
                  "plan",
                  L("위협 모델 공개", "Published threat model"),
                  L("Presto가 무엇을 막고 무엇은 못 막는지 문서로 공개해요.", "A written account of what Presto defends against and what it doesn't."),
                ],
              ]}
            />
          </div>
        </section>

        <section className="sec wrap" id="not-yet" aria-labelledby="not-yet-title">
          <div className="two">
            <Head id="not-yet" eyebrow={L("아직 못 한 것", "Not done yet")} title={L("아직 부족한 곳은 어디인가요?", "Where does Presto still fall short?")}>
              <p className="sub">{L("지금 Presto에 없거나 약한 부분이에요. 고치면 이 목록을 바꿀게요.", "These are the gaps in Presto today. This list changes as they get fixed.")}</p>
            </Head>
            <StatusList
              rows={[
                [
                  "plan",
                  L("외부 보안 감사", "Outside security audit"),
                  L("아직 받지 않았어요. 4단계에 받기로 했어요.", "Not done yet. It is planned for stage 4."),
                ],
                [
                  "limit",
                  L("앱과 명령줄 도구 사이 연결", "Link between the app and the command line tool"),
                  L(
                    "출시 빌드는 상대 프로그램의 코드 서명(팀 ID)까지 확인해요. 개발 빌드는 프로그램 경로만 봐서, 내 계정으로 도는 다른 프로그램이 흉내 낼 수 있어요.",
                    "Release builds also check the other program's code signature (team ID). Development builds only check the program's path, so another program running under your account could pose as it.",
                  ),
                ],
                [
                  "limit",
                  L("Touch ID가 없는 Mac", "Macs without Touch ID"),
                  L(
                    "승인은 Touch ID로 받아요. Touch ID가 없으면 시스템 창으로 묻는데, 손쉬운 사용 권한을 가진 다른 프로그램이 이 창의 버튼을 누를 수 있어요.",
                    "Approvals use Touch ID. Without it, Presto asks in a system dialog, and another program with Accessibility permission could click its buttons.",
                  ),
                ],
                [
                  "off",
                  L("유출된 비밀번호 확인", "Breached password check"),
                  L("만들어 두었지만 켜지 않았어요. 켜더라도 비밀번호 자체는 보내지 않아요.", "It is built but not switched on. Even when it is on, your password itself is never sent."),
                ],
                ["plan", L("실제 기기 시험(Face ID, 지문, 자동 입력, 같은 와이파이 동기화), Developer ID 서명과 공증", "Testing on real devices (Face ID, fingerprint, autofill, same Wi-Fi sync), Developer ID signing and notarization")],
              ]}
            />
          </div>
        </section>

        <section className="sec wrap report" id="report" aria-labelledby="report-title">
          <Reveal className="report-in">
            <h2 id="report-title">{L("보안 문제를 찾았나요?", "Found a security problem?")}</h2>
            <p>
              {L(
                "공개 이슈로 올리지 말고 GitHub 비공개 보고로 알려 주세요. 고치기 전에 문제가 먼저 퍼지는 걸 막을 수 있어요.",
                "Please don't open a public issue. Report it privately on GitHub, so it can be fixed before it becomes public.",
              )}
            </p>
            <a className="btn btn-dark" href={REPORT}>
              {L("비공개로 보고하기", "Report privately")}
            </a>
          </Reveal>
        </section>
      </Page>
    </PrestoLayout>
  );
}

const Page = styled.div`
  --warn: #b7791f;
  [data-scheme="dark"] & { --warn: #e3b55e; }

  .eyebrow { margin-bottom: 14px; }
  .intro { padding-top: clamp(56px, 8vw, 112px); padding-bottom: clamp(24px, 4vw, 48px); }
  .intro h1 { max-width: 15em; font-family: var(--display); font-size: clamp(38px, 5vw, 64px); font-weight: 650; letter-spacing: -0.035em; line-height: 1.06; }
  [data-lang="ko"] & .intro h1 { letter-spacing: -0.025em; line-height: 1.2; }
  .lede { margin-top: 24px; max-width: 36em; font-size: 18px; color: var(--ink-2); }
  .jumps { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 36px; }
  .jumps a { padding: 7px 14px; border-radius: 999px; background: var(--btn); color: var(--ink-2); font-size: 14px; text-decoration: none; transition: background 0.15s, color 0.15s; }
  .jumps a:hover { background: var(--btn-hover); color: var(--ink); }

  .sec { padding-top: clamp(80px, 9vw, 128px); scroll-margin-top: 64px; }
  .sec:last-child { padding-bottom: clamp(80px, 10vw, 144px); }
  .head h2, .report h2 { max-width: 18em; font-family: var(--display); font-size: clamp(30px, 3.4vw, 46px); font-weight: 650; letter-spacing: -0.035em; line-height: 1.12; }
  [data-lang="ko"] & .head h2, [data-lang="ko"] & .report h2 { letter-spacing: -0.025em; line-height: 1.28; }
  .head .sub { margin-top: 20px; max-width: 36em; font-size: 17px; color: var(--ink-2); }

  .dot { display: inline-block; flex: none; width: 9px; height: 9px; border-radius: 50%; }
  .dot-seen { background: var(--ink-3); }
  .dot-hidden, .dot-done { background: var(--ok); }
  .dot-now { background: linear-gradient(90deg, var(--ok) 50%, transparent 50%); box-shadow: inset 0 0 0 1.5px var(--ok); }
  .dot-plan { background: transparent; box-shadow: inset 0 0 0 1.5px var(--ink-3); }
  .dot-limit { background: var(--warn); }
  .dot-off { background: transparent; box-shadow: inset 0 0 0 1.5px var(--ok); }
  .state { display: inline-flex; align-items: center; gap: 8px; font-size: 13.5px; color: var(--ink-2); white-space: nowrap; }

  .cases { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 40px; margin-top: 64px; }
  .case h3, .rule h3, .cell h3 { font-size: 17px; font-weight: 600; }
  .case p, .rule p, .cell p { margin-top: 8px; color: var(--ink-2); font-size: 15.5px; }
  .tradeoff { margin-top: 40px; padding: 20px 22px; border-radius: 16px; background: var(--panel); }
  .tradeoff p { max-width: 52em; color: var(--ink); font-size: 15.5px; }
  .cv-note p { margin-top: 18px; color: var(--ink-3); font-size: 14px; }

  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 40px; margin-top: 56px; }
  .checks h3 { display: flex; align-items: center; gap: 10px; font-size: 16px; font-weight: 600; }
  .checks ul { display: grid; margin-top: 12px; }
  .checks li { padding: 11px 0; border-top: 1px solid var(--line); color: var(--ink-2); font-size: 15px; line-height: 1.5; }

  .cells { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); margin-top: 56px; }
  .cell { padding: 0 28px; border-left: 1px solid var(--line); }
  .cell:first-child { padding-left: 0; border-left: 0; }
  .cell:last-child { padding-right: 0; }
  .cell-art { display: grid; align-content: end; gap: 6px; height: 76px; margin-bottom: 18px; }
  .big { font-family: var(--display); font-size: clamp(30px, 2.8vw, 40px); font-weight: 700; letter-spacing: -0.04em; line-height: 1; }
  [data-lang="ko"] & .big { letter-spacing: -0.03em; }
  .url { display: inline-flex; align-items: center; gap: 8px; font: 13.5px var(--mono); }
  .url.no { color: var(--ink-3); text-decoration: line-through; text-decoration-color: var(--ink-3); }
  .mem { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; font: 13.5px var(--mono); color: var(--ink-2); }
  .mem .arrow { color: var(--ink-3); }
  .mem span:last-child { color: var(--ok); }

  .algos { width: 100%; margin-top: 48px; border-collapse: collapse; font-size: 15px; }
  .algos th, .algos td { padding: 16px 20px 16px 0; border-top: 1px solid var(--line); text-align: left; vertical-align: top; }
  .algos tbody tr:last-child > * { border-bottom: 1px solid var(--line); }
  .algos thead th { padding-top: 0; padding-bottom: 12px; border-top: 0; font-size: 13px; font-weight: 500; color: var(--ink-3); }
  .algos tbody th { width: 15em; font-weight: 600; white-space: nowrap; }
  .algos td { color: var(--ink-2); }
  .algos td:last-child { width: 9em; padding-right: 0; }
  .algos .state { padding-top: 2px; }
  .params { display: inline-block; margin-left: 10px; padding: 1px 8px; border-radius: 6px; background: var(--btn); font: 12.5px/1.7 var(--mono); color: var(--ink-2); white-space: nowrap; }

  .two { display: grid; grid-template-columns: minmax(0, 0.85fr) minmax(0, 1.15fr); gap: 64px; align-items: start; }
  .status { display: grid; }
  .status li { display: grid; grid-template-columns: 9.5em 1fr; gap: 16px; padding: 16px 0; border-top: 1px solid var(--line); }
  .status li:last-child { border-bottom: 1px solid var(--line); }
  .status .state { align-self: start; padding-top: 2px; }
  .status strong { font-weight: 600; }
  .status p { margin-top: 4px; color: var(--ink-2); font-size: 15px; }

  .report-in { display: grid; justify-items: start; gap: 18px; }
  .report-in p { max-width: 34em; color: var(--ink-2); font-size: 17px; }
  .report-in .btn { margin-top: 6px; }

  @media (max-width: 960px) {
    .cases { grid-template-columns: 1fr; gap: 28px; }
    .cells { grid-template-columns: 1fr 1fr; gap: 40px 0; }
    .cell:nth-child(odd) { padding-left: 0; border-left: 0; }
    .cell:nth-child(even) { padding-right: 0; }
    .two { grid-template-columns: 1fr; gap: 36px; }
    .jumps a { position: relative; }
    .jumps a::after { content: ""; position: absolute; inset: min(0px, calc(50% - 22px)); }
  }
  @media (max-width: 640px) {
    .lede { font-size: 17px; }
    .pair { grid-template-columns: 1fr; gap: 36px; }
    .cells { grid-template-columns: 1fr; gap: 0; }
    .cell, .cell:nth-child(odd), .cell:nth-child(even) { padding: 24px 0; border-left: 0; border-top: 1px solid var(--line); }
    .cell:first-child { padding-top: 0; border-top: 0; }
    .cell-art { height: auto; min-height: 44px; }
    .algos thead { display: none; }
    .algos, .algos tbody, .algos tr, .algos th, .algos td { display: block; width: auto; }
    .algos tbody tr { padding: 16px 0; border-top: 1px solid var(--line); }
    .algos tbody tr:last-child { border-bottom: 1px solid var(--line); }
    .algos th, .algos td, .algos tbody tr:last-child > * { padding: 0; border: 0; }
    .algos tbody th { white-space: normal; }
    .algos td { margin-top: 6px; }
    .algos td:last-child { width: auto; margin-top: 10px; }
    .params { display: table; margin: 8px 0 0; }
    .status li { grid-template-columns: 1fr; gap: 6px; }
  }
`;

const Band = styled.section`
  --b-ink: #ececef;
  --b-ink-2: #94969d;
  --b-ink-3: #6a6c73;
  --b-line: rgb(255 255 255 / 0.1);
  --b-card: #16171a;
  margin: clamp(80px, 10vw, 144px) calc(50% - 50vw) 0;
  background: #0b0c0e;
  color: var(--b-ink);
  scroll-margin-top: 64px;
  [data-scheme="dark"] && { --b-card: #1c1d20; background: linear-gradient(180deg, #111214, #16171a); box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.06), inset 0 -1px 0 rgb(255 255 255 / 0.06); }
  .band-in { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 0.9fr); gap: 72px; align-items: start; max-width: 1120px; margin: 0 auto; padding: clamp(88px, 10vw, 140px) 24px 0; }
  .eyebrow { color: var(--green); }
  .head .sub { color: var(--b-ink-2); }
  .pair-band { grid-template-columns: 1fr; gap: 32px; margin-top: 44px; }
  .checks li { border-top-color: var(--b-line); color: var(--b-ink-2); }
  .dot-seen { background: var(--b-ink-3); }
  .dot-hidden { background: var(--green); }
  .band-in > figure { position: sticky; top: 96px; }
  .band-rules { grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 32px; padding-top: 72px; padding-bottom: clamp(88px, 10vw, 140px); }
  .rule { padding-top: 20px; border-top: 1px solid var(--b-line); }
  .rule p { color: var(--b-ink-2); }
  .band-note { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding: 18px 20px; border-radius: 14px; background: rgb(255 255 255 / 0.05); }
  .band-note .state { color: var(--b-ink); }
  .band-note .dot-now { background: linear-gradient(90deg, var(--green) 50%, transparent 50%); box-shadow: inset 0 0 0 1.5px var(--green); }
  .band-note p { flex: 1 1 24em; color: var(--b-ink-2); font-size: 15px; }
  @media (max-width: 960px) {
    .band-in { grid-template-columns: 1fr; gap: 48px; padding-left: max(24px, env(safe-area-inset-left)); padding-right: max(24px, env(safe-area-inset-right)); }
    .band-in > figure { position: static; }
    .band-rules { grid-template-columns: 1fr 1fr; gap: 28px; }
  }
  @media (max-width: 640px) {
    .band-in { padding-left: max(28px, env(safe-area-inset-left)); padding-right: max(28px, env(safe-area-inset-right)); padding-top: 72px; }
    .band-rules { grid-template-columns: 1fr; gap: 24px; padding-top: 56px; padding-bottom: 72px; }
  }
`;
