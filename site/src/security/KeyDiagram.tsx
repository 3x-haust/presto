import { motion, useReducedMotion, type Variants } from "motion/react";
import styled from "styled-components";

import { brands } from "../brands";
import { useL } from "../graphics";
import { glyphs } from "../glyphs";
import { ease } from "./parts";

type Kind = "input" | "alt" | "chip" | "key" | "item";
type Icon = "github" | "wifi" | "card";
type Node = { kind: Kind; x: number; y: number; w: number; h: number; title: string; sub?: string; icon?: Icon; step: number };
type Edge = { d: string; step: number; dashed?: boolean };
type Label = { x: number; y: number; text: string; step: number; mono?: boolean };
type Layout = { w: number; h: number; nodes: Node[]; edges: Edge[]; labels: Label[] };

const nodeV: Variants = {
  hidden: { opacity: 0, y: 10 },
  show: (i: number) => ({ opacity: 1, y: 0, transition: { duration: 0.55, delay: 0.14 * i, ease } }),
};

const lineV: Variants = {
  hidden: { pathLength: 0, opacity: 0 },
  show: (i: number) => ({ pathLength: 1, opacity: 1, transition: { duration: 0.6, delay: 0.14 * i, ease } }),
};

const fadeV: Variants = {
  hidden: { opacity: 0 },
  show: (i: number) => ({ opacity: 1, transition: { duration: 0.6, delay: 0.14 * i, ease } }),
};

function useText() {
  const L = useL();
  return {
    pw: L("금고 비밀번호", "Vault password"),
    pwSub: L("내가 외우는 것", "Only you know it"),
    sk: L("비밀 키", "Secret key"),
    skSub: L("P1-… · 내 기기에만", "P1-… · only on your devices"),
    skSubShort: L("P1-… · 내 기기에만", "Only on your devices"),
    rk: L("복구 키", "Recovery key"),
    rkSub: L("12개 단어 · 종이에 적어 둠", "12 words · kept on paper"),
    rkSubShort: L("12개 단어 · Argon2id", "12 words · Argon2id"),
    vk: L("금고 키", "Vault key"),
    vkSub: L("금고마다 1개", "One per vault"),
    itemSub: L("항목 키", "Item key"),
    i1: "GitHub",
    i2: L("집 와이파이", "Home Wi-Fi"),
    i3: L("생활비 카드", "Everyday card"),
    forgot: L("비밀번호를 잊었을 때", "If you forget the password"),
  };
}

function wide(t: ReturnType<typeof useText>): Layout {
  return {
    w: 1000,
    h: 372,
    nodes: [
      { kind: "input", x: 0, y: 50, w: 220, h: 64, title: t.pw, sub: t.pwSub, step: 0 },
      { kind: "input", x: 0, y: 170, w: 220, h: 64, title: t.sk, sub: t.skSub, step: 0 },
      { kind: "alt", x: 0, y: 300, w: 220, h: 64, title: t.rk, sub: t.rkSub, step: 0 },
      { kind: "chip", x: 262, y: 66, w: 112, h: 32, title: "Argon2id", step: 2 },
      { kind: "chip", x: 420, y: 126, w: 100, h: 32, title: "HKDF", step: 4 },
      { kind: "chip", x: 262, y: 316, w: 112, h: 32, title: "Argon2id", step: 2 },
      { kind: "key", x: 560, y: 110, w: 150, h: 64, title: t.vk, sub: t.vkSub, step: 5 },
      { kind: "item", x: 800, y: 46, w: 200, h: 56, title: t.i1, sub: t.itemSub, icon: "github", step: 7 },
      { kind: "item", x: 800, y: 114, w: 200, h: 56, title: t.i2, sub: t.itemSub, icon: "wifi", step: 7.4 },
      { kind: "item", x: 800, y: 182, w: 200, h: 56, title: t.i3, sub: t.itemSub, icon: "card", step: 7.8 },
    ],
    edges: [
      { d: "M220 82H262", step: 1 },
      { d: "M220 202H450Q470 202 470 182V158", step: 2 },
      { d: "M374 82H450Q470 82 470 102V126", step: 3 },
      { d: "M520 142H560", step: 4.5 },
      { d: "M220 332H262", step: 1 },
      { d: "M374 332H615Q635 332 635 312V174", step: 3, dashed: true },
      { d: "M710 142H735Q750 142 750 127V89Q750 74 765 74H800", step: 6 },
      { d: "M710 142H800", step: 6 },
      { d: "M710 142H735Q750 142 750 157V195Q750 210 765 210H800", step: 6 },
    ],
    labels: [
      { x: 800, y: 32, text: "XChaCha20-Poly1305", step: 6, mono: true },
      { x: 398, y: 322, text: t.forgot, step: 3.5 },
    ],
  };
}

function tall(t: ReturnType<typeof useText>): Layout {
  return {
    w: 340,
    h: 488,
    nodes: [
      { kind: "input", x: 0, y: 0, w: 160, h: 60, title: t.pw, sub: t.pwSub, step: 0 },
      { kind: "input", x: 180, y: 0, w: 160, h: 60, title: t.sk, sub: t.skSubShort, step: 0 },
      { kind: "chip", x: 24, y: 88, w: 112, h: 30, title: "Argon2id", step: 2 },
      { kind: "chip", x: 30, y: 150, w: 100, h: 30, title: "HKDF", step: 4 },
      { kind: "key", x: 0, y: 214, w: 160, h: 60, title: t.vk, sub: t.vkSub, step: 5 },
      { kind: "alt", x: 186, y: 214, w: 154, h: 60, title: t.rk, sub: t.rkSubShort, step: 5.5 },
      { kind: "item", x: 40, y: 324, w: 300, h: 50, title: t.i1, sub: t.itemSub, icon: "github", step: 7 },
      { kind: "item", x: 40, y: 381, w: 300, h: 50, title: t.i2, sub: t.itemSub, icon: "wifi", step: 7.4 },
      { kind: "item", x: 40, y: 438, w: 300, h: 50, title: t.i3, sub: t.itemSub, icon: "card", step: 7.8 },
    ],
    edges: [
      { d: "M80 60V88", step: 1 },
      { d: "M80 118V150", step: 3 },
      { d: "M260 60V150Q260 165 245 165H130", step: 2 },
      { d: "M80 180V214", step: 4.5 },
      { d: "M186 244H160", step: 6, dashed: true },
      { d: "M80 274V294Q80 304 70 304H30Q20 304 20 314V451Q20 463 32 463H40", step: 6 },
      { d: "M20 349H40", step: 6.5 },
      { d: "M20 406H40", step: 6.5 },
    ],
    labels: [{ x: 92, y: 293, text: "XChaCha20-Poly1305", step: 6, mono: true }],
  };
}

function ItemIcon({ icon, x, y }: { icon: Icon; x: number; y: number }) {
  if (icon === "github")
    return (
      <svg x={x} y={y} width="16" height="16" viewBox="0 0 24 24" className="kd-logo" aria-hidden="true">
        <path d={brands.github} />
      </svg>
    );
  return <svg x={x} y={y} width="17" height="17" viewBox="0 0 24 24" className="kd-glyph" aria-hidden="true" dangerouslySetInnerHTML={{ __html: glyphs[icon] }} />;
}

function NodeView({ n }: { n: Node }) {
  const cx = n.x + n.w / 2;
  const cy = n.y + n.h / 2;
  if (n.kind === "chip")
    return (
      <motion.g variants={nodeV} custom={n.step}>
        <rect className="kd-chip" x={n.x} y={n.y} width={n.w} height={n.h} rx={n.h / 2} />
        <text className="kd-mono" x={cx} y={cy + 4} textAnchor="middle">
          {n.title}
        </text>
      </motion.g>
    );
  if (n.kind === "item") {
    const tile = (n.h - 30) / 2;
    return (
      <motion.g variants={nodeV} custom={n.step}>
        <rect className="kd-item" x={n.x} y={n.y} width={n.w} height={n.h} rx={13} />
        <rect className="kd-tile" x={n.x + tile} y={n.y + tile} width={30} height={30} rx={8} />
        <ItemIcon icon={n.icon ?? "card"} x={n.x + tile + (n.icon === "github" ? 7 : 6.5)} y={n.y + tile + (n.icon === "github" ? 7 : 6.5)} />
        <text className="kd-title" x={n.x + tile + 42} y={cy - 2}>
          {n.title}
        </text>
        <text className="kd-sub" x={n.x + tile + 42} y={cy + 14}>
          {n.sub}
        </text>
      </motion.g>
    );
  }
  return (
    <motion.g variants={nodeV} custom={n.step}>
      <rect className={`kd-${n.kind}`} x={n.x} y={n.y} width={n.w} height={n.h} rx={14} />
      <text className={n.kind === "key" ? "kd-title kd-on-key" : "kd-title"} x={cx} y={cy - 3} textAnchor="middle">
        {n.title}
      </text>
      <text className={n.kind === "key" ? "kd-sub kd-on-key-sub" : "kd-sub"} x={cx} y={cy + 15} textAnchor="middle">
        {n.sub}
      </text>
    </motion.g>
  );
}

function Diagram({ layout, className }: { layout: Layout; className: string }) {
  const reduce = useReducedMotion();
  return (
    <motion.svg
      className={className}
      viewBox={`-2 -2 ${layout.w + 4} ${layout.h + 4}`}
      aria-hidden="true"
      initial={reduce ? false : "hidden"}
      whileInView="show"
      viewport={{ once: true, amount: 0.35 }}
    >
      {layout.edges.map((e) =>
        e.dashed ? (
          <motion.path key={e.d} className="kd-edge kd-dash" d={e.d} variants={fadeV} custom={e.step} />
        ) : (
          <motion.path key={e.d} className="kd-edge" d={e.d} variants={lineV} custom={e.step} />
        ),
      )}
      {layout.nodes.map((n) => (
        <NodeView key={`${n.kind}-${n.x}-${n.y}`} n={n} />
      ))}
      {layout.labels.map((l) => (
        <motion.text key={l.text} className={l.mono ? "kd-label kd-label-mono" : "kd-label"} x={l.x} y={l.y} variants={fadeV} custom={l.step}>
          {l.text}
        </motion.text>
      ))}
    </motion.svg>
  );
}

export function KeyDiagram() {
  const L = useL();
  const t = useText();
  return (
    <Figure
      role="img"
      aria-label={L(
        "금고 비밀번호는 Argon2id를 거친 뒤 HKDF로 비밀 키와 합쳐져 금고 키를 열어요. 12개 단어로 된 복구 키도 Argon2id를 거쳐 금고 키를 열 수 있어요. 금고 키는 항목마다 하나씩 있는 항목 키를 열고, 항목과 키는 XChaCha20-Poly1305로 암호화돼요.",
        "The vault password goes through Argon2id, then HKDF mixes it with the secret key to open the vault key. The 12-word recovery key can also open the vault key through Argon2id. The vault key opens one item key per item, and items and keys are encrypted with XChaCha20-Poly1305.",
      )}
    >
      <Diagram layout={wide(t)} className="kd kd-wide" />
      <Diagram layout={tall(t)} className="kd kd-tall" />
    </Figure>
  );
}

const Figure = styled.figure`
  margin: 56px 0 0;
  .kd { display: block; width: 100%; height: auto; overflow: visible; }
  .kd-tall { display: none; max-width: 400px; margin: 0 auto; }
  .kd-edge { fill: none; stroke: var(--ink-3); stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .kd-dash { stroke-dasharray: 4 5; }
  .kd-input { fill: var(--panel); stroke: var(--line); stroke-width: 1; }
  .kd-alt { fill: var(--page); stroke: var(--ink-3); stroke-width: 1.25; stroke-dasharray: 4 4; }
  .kd-key { fill: var(--ink); }
  .kd-chip { fill: var(--page); stroke: var(--ink-3); stroke-width: 1.25; }
  .kd-item { fill: var(--surface); stroke: var(--line); stroke-width: 1; }
  .kd-tile { fill: var(--panel); }
  .kd-logo { fill: var(--ink); }
  .kd-glyph { color: var(--ink); stroke-width: 1.5; }
  .kd-title { font: 600 15px var(--font); fill: var(--ink); }
  .kd-sub { font: 12.5px var(--font); fill: var(--ink-3); }
  .kd-on-key { fill: var(--page); }
  .kd-on-key-sub { fill: color-mix(in srgb, var(--page) 68%, transparent); }
  .kd-mono { font: 12.5px var(--mono); fill: var(--ink-2); }
  .kd-label { font: 12.5px var(--font); fill: var(--ink-3); }
  .kd-label-mono { font: 12px var(--mono); fill: var(--ink-2); }
  @media (max-width: 760px) {
    margin-top: 40px;
    .kd-wide { display: none; }
    .kd-tall { display: block; }
    .kd-title { font-size: 14.5px; }
    .kd-sub { font-size: 12px; }
  }
  @media (max-width: 399px) {
    .kd-sub, .kd-mono, .kd-label, .kd-label-mono { font-size: 13.6px; }
  }
`;
