import { useId } from "react";
import { useTheme } from "styled-components";

import appDarkEn from "./assets/app-dark-en.webp";
import appDarkKo from "./assets/app-dark-ko.webp";
import appLightEn from "./assets/app-light-en.webp";
import appLightKo from "./assets/app-light-ko.webp";
import phoneDarkEn from "./assets/phone-dark-en.webp";
import phoneDarkKo from "./assets/phone-dark-ko.webp";
import phoneLightEn from "./assets/phone-light-en.webp";
import phoneLightKo from "./assets/phone-light-ko.webp";
import { usePrefs, type Lang } from "@axolotl/kit";
import { brands, type BrandName } from "./brands";
import { glyphs, type GlyphName } from "./glyphs";
import { symbolGradient, symbolPath, wordmarkGradient, wordmarkLetters, wordmarkSymbolPath } from "./marks";

export const GITHUB = "https://github.com/3x-haust/presto";
export const REPORT = `${GITHUB}/security/advisories/new`;

export function useLang(): Lang {
  return usePrefs((s) => s.lang);
}

export function useL() {
  const lang = useLang();
  return <T,>(ko: T, en: T) => (lang === "ko" ? ko : en);
}

const useGradientId = (prefix: string) => prefix + useId().replace(/[^a-zA-Z0-9_-]/g, "");

function Stops() {
  return (
    <>
      <stop stopColor="#11998E" />
      <stop offset="0.5" stopColor="#38EF7D" />
      <stop offset="1" stopColor="#B8F1CC" />
    </>
  );
}

export function Mark({ className = "mark" }: { className?: string }) {
  const id = useGradientId("sym");
  return (
    <svg className={className} viewBox="0 0 695 799" aria-hidden="true">
      <path d={symbolPath} fill={`url(#${id})`} />
      <defs>
        <linearGradient id={id} {...symbolGradient} gradientUnits="userSpaceOnUse">
          <Stops />
        </linearGradient>
      </defs>
    </svg>
  );
}

const WORD_GAP = 18;

export function Wordmark({ className = "wordmark" }: { className?: string }) {
  const id = useGradientId("wm");
  return (
    <svg className={className} viewBox={`0 0 ${338 + WORD_GAP} 104`} role="img" aria-label="Presto">
      <path d={wordmarkSymbolPath} fill={`url(#${id})`} />
      <g transform={`translate(${WORD_GAP} 0)`}>
        {wordmarkLetters.map((d) => (
          <path key={d.slice(0, 24)} d={d} fill="currentColor" />
        ))}
      </g>
      <defs>
        <linearGradient id={id} {...wordmarkGradient} gradientUnits="userSpaceOnUse">
          <Stops />
        </linearGradient>
      </defs>
    </svg>
  );
}

export function AppIcon({ className = "" }: { className?: string }) {
  return (
    <span className={`appicon ${className}`.trim()}>
      <Mark />
    </span>
  );
}

export function Icon({ name, className = "ico" }: { name: GlyphName; className?: string }) {
  return <svg className={className} viewBox="0 0 24 24" aria-hidden="true" dangerouslySetInnerHTML={{ __html: glyphs[name] }} />;
}

export function Brand({ name, className = "logo" }: { name: BrandName; className?: string }) {
  return (
    <svg className={className} viewBox="0 0 24 24" aria-hidden="true">
      <path d={brands[name]} />
    </svg>
  );
}

const shots = {
  app: { light: { ko: appLightKo, en: appLightEn }, dark: { ko: appDarkKo, en: appDarkEn }, width: 1080, height: 700 },
  phone: { light: { ko: phoneLightKo, en: phoneLightEn }, dark: { ko: phoneDarkKo, en: phoneDarkEn }, width: 393, height: 852 },
};

export function Shot({ name, alt, className }: { name: keyof typeof shots; alt: string; className: string }) {
  const scheme = useTheme().scheme;
  const lang = useLang();
  const s = shots[name];
  return (
    <picture className={className}>
      <img src={s[scheme][lang]} width={s.width} height={s.height} alt={alt} decoding="async" />
    </picture>
  );
}
