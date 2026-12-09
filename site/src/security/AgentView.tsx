import { motion } from "motion/react";
import styled from "styled-components";

import { Brand, Icon, useL } from "../graphics";
import { ease } from "./parts";

const step = (delay: number) => ({
  initial: { opacity: 0, y: 16 },
  whileInView: { opacity: 1, y: 0 },
  viewport: { once: true, margin: "0px 0px -60px 0px" },
  transition: { duration: 0.6, delay, ease },
});

function Mask() {
  const L = useL();
  return (
    <span className="av-mask">
      <span className="av-hatch" />
      {L("안 보여요", "Hidden")}
    </span>
  );
}

export function AgentView() {
  const L = useL();
  return (
    <Wrap
      role="img"
      aria-label={L(
        "에이전트가 GitHub 항목을 열면 이름, 사이트, 아이디는 보이고 비밀번호와 일회용 코드는 가려져요. 목록에서는 '사용 안 함'으로 둔 카드 항목이 아예 빠져요.",
        "When an agent opens the GitHub item it sees the name, website and username, while the password and one-time code are hidden. In the list, a card item set to Never is left out completely.",
      )}
    >
      <motion.div className="av-block" aria-hidden="true" {...step(0)}>
        <span className="av-cap">{L("에이전트가 GitHub 항목을 열면", "An agent opens the GitHub item")}</span>
        <div className="av-card">
          <div className="av-head">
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
              <dd>
                <Mask />
              </dd>
            </div>
            <div>
              <dt>{L("일회용 코드", "One-time code")}</dt>
              <dd>
                <Mask />
              </dd>
            </div>
          </dl>
        </div>
      </motion.div>

      <motion.div className="av-block" aria-hidden="true" {...step(0.15)}>
        <span className="av-cap">{L("에이전트가 받는 항목 목록", "The item list an agent gets")}</span>
        <ul className="av-list">
          <li>
            <span className="tile">
              <Brand name="github" className="tile-logo" />
            </span>
            <span>
              <b>GitHub</b>
              <i>github.com</i>
            </span>
          </li>
          <li>
            <span className="tile">
              <Icon name="wifi" className="tile-ico" />
            </span>
            <span>
              <b>{L("집 와이파이", "Home Wi-Fi")}</b>
              <i>mina-home-5G</i>
            </span>
          </li>
          <li className="gone">
            <span className="tile">
              <Icon name="card" className="tile-ico" />
            </span>
            <span>
              <b>{L("생활비 카드", "Everyday card")}</b>
              <i>{L("‘사용 안 함’이라 목록에서 빠져요", "Set to Never, so it is left out")}</i>
            </span>
          </li>
        </ul>
      </motion.div>
    </Wrap>
  );
}

const Wrap = styled.figure`
  display: grid;
  gap: 28px;
  margin: 0;
  .av-block { display: grid; gap: 10px; }
  .av-cap { font-size: 13px; color: var(--b-ink-3); }
  .av-card, .av-list { border-radius: 16px; background: var(--b-card); box-shadow: 0 0 0 1px var(--b-line), 0 40px 80px -40px rgb(0 0 0 / 0.8); }
  .av-card { padding: 18px 18px 8px; }
  .av-head { display: flex; align-items: center; gap: 12px; padding-bottom: 14px; }
  .av-head > span:last-child, .av-list li > span:last-child { display: grid; }
  b { font-weight: 600; }
  i { font-style: normal; font-size: 13px; color: var(--b-ink-2); }
  .tile { background: rgb(255 255 255 / 0.08); box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.06); color: var(--b-ink); }
  dl { margin: 0; display: grid; }
  dl div { display: grid; grid-template-columns: 7.5em 1fr; align-items: center; gap: 12px; padding: 10px 0; border-top: 1px solid var(--b-line); font-size: 14px; }
  dt { color: var(--b-ink-3); }
  dd { margin: 0; }
  .av-mask { display: inline-flex; align-items: center; gap: 10px; font-size: 12.5px; color: var(--b-ink-2); }
  .av-hatch { width: 96px; height: 14px; border-radius: 4px; background: repeating-linear-gradient(135deg, rgb(255 255 255 / 0.16) 0 4px, rgb(255 255 255 / 0.04) 4px 8px); }
  .av-list { display: grid; padding: 6px; }
  .av-list li { display: flex; align-items: center; gap: 12px; padding: 9px 10px; border-radius: 10px; font-size: 14px; }
  .av-list li + li { box-shadow: 0 -1px 0 var(--b-line); }
  .av-list .gone { opacity: 0.5; }
  .av-list .gone b { text-decoration: line-through; text-decoration-color: var(--b-ink-3); }
  @media (max-width: 640px) {
    dl div { grid-template-columns: 7.2em 1fr; gap: 8px; }
    .av-hatch { width: 64px; }
  }
`;
