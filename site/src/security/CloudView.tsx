import { motion } from "motion/react";
import styled from "styled-components";

import { Brand, Icon, useL } from "../graphics";
import { LockGlyph, ease } from "./parts";

const rows: { k: string; v: string; sealed: boolean }[] = [
  { k: "id", v: '"q3Lk9wZp2T"', sealed: false },
  { k: "at", v: "1796802732", sealed: false },
  { k: "by", v: '"d7Hc2Rx0aK"', sealed: false },
  { k: "key", v: '"Xq0bN4tVf8Lm1sPq…"', sealed: true },
  { k: "data", v: '"mV3t9KcYb2RzQ0wHj5LxNu8AePg1Tf6SdKo4Wy7Ci2BvMn9ZqE3hUr0XaJs5…"', sealed: true },
];

const side = (delay: number) => ({
  initial: { opacity: 0, y: 20 },
  whileInView: { opacity: 1, y: 0 },
  viewport: { once: true, margin: "0px 0px -80px 0px" },
  transition: { duration: 0.7, delay, ease },
});

export function CloudView() {
  const L = useL();
  return (
    <Wrap
      role="img"
      aria-label={L(
        "같은 GitHub 항목이 내 기기에서는 이름, 아이디, 비밀번호까지 그대로 보이고, 클라우드 파일에서는 id, 시각, 기기 id만 보이고 나머지는 암호문이에요.",
        "The same GitHub item shows its name, username and password on your device. In the cloud file only an id, a time and a device id are readable, and the rest is ciphertext.",
      )}
    >
      <motion.div className="cv-side" {...side(0)}>
        <span className="cv-label">{L("내 기기", "Your device")}</span>
        <div className="cv-card" aria-hidden="true">
          <div className="cv-head">
            <span className="tile">
              <Brand name="github" className="tile-logo" />
            </span>
            <span>
              <b>GitHub</b>
              <i>github.com</i>
            </span>
          </div>
          <dl>
            <div>
              <dt>{L("아이디", "Username")}</dt>
              <dd>mina.park</dd>
            </div>
            <div>
              <dt>{L("비밀번호", "Password")}</dt>
              <dd className="mono">plum-Rocket-82!</dd>
            </div>
            <div>
              <dt>{L("일회용 코드", "One-time code")}</dt>
              <dd className="mono">481 220</dd>
            </div>
          </dl>
        </div>
      </motion.div>

      <motion.div className="cv-wire" aria-hidden="true" {...side(0.15)}>
        <span className="cv-lock">
          <Icon name="key" className="cv-lock-ico" />
        </span>
        <span className="cv-wire-text">{L("기기에서 암호화", "Encrypted on device")}</span>
      </motion.div>

      <motion.div className="cv-side" {...side(0.3)}>
        <span className="cv-label">iCloud Drive › Presto</span>
        <div className="cv-file" aria-hidden="true">
          <span className="cv-brace">{"{"}</span>
          {rows.map((r) => (
            <div key={r.k} className={r.sealed ? "cv-row sealed" : "cv-row"}>
              <span className="cv-mark">{r.sealed ? <LockGlyph /> : <span className="cv-dot" />}</span>
              <span className="cv-k">"{r.k}":</span>
              <span className="cv-v">{r.v}</span>
            </div>
          ))}
          <span className="cv-brace">{"}"}</span>
        </div>
        <div className="cv-legend" aria-hidden="true">
          <span>
            <span className="cv-dot" />
            {L("클라우드가 읽을 수 있음", "Readable by the cloud")}
          </span>
          <span>
            <LockGlyph />
            {L("암호화됨", "Encrypted")}
          </span>
        </div>
      </motion.div>
    </Wrap>
  );
}

const Wrap = styled.figure`
  display: grid;
  grid-template-columns: minmax(0, 1fr) 150px minmax(0, 1fr);
  align-items: start;
  gap: 20px;
  margin: 56px 0 0;
  .cv-side { display: grid; gap: 10px; align-content: start; }
  .cv-label { font-size: 13px; color: var(--ink-3); }
  .cv-card { padding: 18px 18px 8px; border-radius: 16px; background: var(--surface); box-shadow: 0 0 0 1px var(--line), 0 24px 48px -30px rgb(0 0 0 / 0.35); }
  .cv-head { display: flex; align-items: center; gap: 12px; padding-bottom: 14px; }
  .cv-head > span:last-child { display: grid; }
  .cv-head b { font-weight: 600; }
  .cv-head i { font-style: normal; font-size: 13px; color: var(--ink-2); }
  dl { margin: 0; display: grid; }
  dl div { display: grid; grid-template-columns: 7.5em 1fr; gap: 12px; padding: 10px 0; border-top: 1px solid var(--line); font-size: 14px; }
  dt { color: var(--ink-3); }
  dd { margin: 0; color: var(--ink); overflow-wrap: anywhere; }
  .mono { font-family: var(--mono); font-size: 13.5px; }
  .cv-wire { position: relative; align-self: center; display: grid; justify-items: center; gap: 10px; font-size: 12.5px; color: var(--ink-3); text-align: center; }
  .cv-wire::before { content: ""; position: absolute; left: -12px; right: -12px; top: 22px; border-top: 1.5px dashed color-mix(in srgb, var(--ok) 60%, transparent); }
  .cv-lock { position: relative; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; background: var(--page); box-shadow: 0 0 0 1.5px var(--ok); color: var(--ok); }
  .cv-lock-ico { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.5; }
  .cv-file { padding: 16px 18px; border-radius: 16px; background: var(--panel); font: 12.5px/1.7 var(--mono); color: var(--ink-2); }
  .cv-brace { display: block; color: var(--ink-3); }
  .cv-row { display: grid; grid-template-columns: 18px auto minmax(0, 1fr); gap: 0 8px; align-items: baseline; padding-left: 4px; }
  .cv-k { color: var(--ink-2); }
  .cv-v { color: var(--ink); word-break: break-all; }
  .sealed .cv-v { color: var(--ink-3); }
  .cv-mark { display: grid; place-items: center; align-self: start; height: 1.7em; }
  .cv-dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: var(--ink-2); }
  .lock-g { width: 12px; height: 12px; fill: none; stroke: var(--ok); stroke-width: 1.5; }
  .cv-legend { display: flex; flex-wrap: wrap; gap: 6px 18px; font-size: 12.5px; color: var(--ink-3); }
  .cv-legend > span { display: inline-flex; align-items: center; gap: 7px; }
  @media (max-width: 860px) {
    grid-template-columns: 1fr;
    gap: 16px;
    .cv-wire { padding: 14px 0; grid-template-columns: auto auto; align-items: center; justify-content: center; gap: 12px; }
    .cv-wire::before { display: none; }
  }
`;
