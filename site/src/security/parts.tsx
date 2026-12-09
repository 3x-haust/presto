import { motion } from "motion/react";
import type { ReactNode } from "react";

import { useL } from "../graphics";

export const ease = [0.22, 1, 0.36, 1] as const;

export const rise = (delay = 0) => ({
  initial: { opacity: 0, y: 20 },
  whileInView: { opacity: 1, y: 0 },
  viewport: { once: true, margin: "0px 0px -80px 0px" },
  transition: { duration: 0.7, delay, ease },
});

export function Reveal({ children, className, delay = 0 }: { children: ReactNode; className?: string; delay?: number }) {
  return (
    <motion.div className={className} {...rise(delay)}>
      {children}
    </motion.div>
  );
}

export type StateKind = "done" | "now" | "plan" | "limit" | "off";

export function State({ kind }: { kind: StateKind }) {
  const L = useL();
  const label = {
    done: L("적용됨", "Built"),
    now: L("진행 중", "In progress"),
    plan: L("계획", "Planned"),
    limit: L("알려진 한계", "Known limit"),
    off: L("꺼 둠", "Off for now"),
  }[kind];
  return (
    <span className="state">
      <span className={`dot dot-${kind}`} aria-hidden="true" />
      {label}
    </span>
  );
}

export function LockGlyph({ className = "lock-g" }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 16 16" aria-hidden="true">
      <rect x="3" y="7" width="10" height="7" rx="2" />
      <path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2" />
    </svg>
  );
}
