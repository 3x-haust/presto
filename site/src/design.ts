import { cssVars, fonts } from "@axolotl/kit";

export const prestoLight = {
  "page": "#ffffff",
  "panel": "#f2f3f1",
  "sunk": "#ffffff",
  "surface": "#ffffff",
  "ink": "#15171c",
  "ink-2": "#61656d",
  "ink-3": "#9a9da4",
  "line": "rgb(20 24 40 / 0.09)",
  "btn": "#e4e6e3",
  "btn-hover": "#d9dcd8",
  "ok": "#1f9d5c",
  "green": "#2fc976",
  "brand": "linear-gradient(135deg, #11998e, #38ef7d 60%, #b8f1cc)",
  "hero": "radial-gradient(60% 90% at 100% 0%, #dcd5f7 0%, transparent 60%), radial-gradient(70% 100% at 75% 100%, #c8eedb 0%, transparent 62%), radial-gradient(60% 80% at 45% 20%, #d3eef1 0%, transparent 60%), #f2f3f1",
  "stage": "radial-gradient(120% 90% at 0% 0%, #cfe9f0 0%, transparent 60%), radial-gradient(110% 90% at 100% 100%, #d9d3f6 0%, transparent 62%), linear-gradient(160deg, #d3f1de, #c6e6e9 50%, #d7d2f4)",
  "stage-2": "radial-gradient(100% 80% at 100% 0%, #e7defa 0%, transparent 60%), linear-gradient(200deg, #d9f3e3, #cfe8ea 55%, #f0e6d6)",
  "tile": "linear-gradient(180deg, #ffffff, #eef2ef)",
  "tile-edge": "inset 0 1px 0 rgb(255 255 255 / 0.9), inset 0 0 0 1px rgb(16 21 19 / 0.06)",
  "win-edge": "rgb(0 0 0 / 0.12)",
  "r": "28px",
  "gap": "12px",
};

export const prestoDark: Partial<typeof prestoLight> = {
  "page": "#0b0c0e",
  "panel": "#151618",
  "sunk": "#1b1c1f",
  "surface": "#1c1d20",
  "ink": "#ececef",
  "ink-2": "#94969d",
  "ink-3": "#6a6c73",
  "line": "rgb(255 255 255 / 0.08)",
  "btn": "#24262a",
  "btn-hover": "#2c2e33",
  "ok": "#6fe398",
  "hero": "radial-gradient(60% 90% at 100% 0%, rgb(126 110 214 / 0.28) 0%, transparent 60%), radial-gradient(70% 100% at 75% 100%, rgb(47 201 118 / 0.2) 0%, transparent 62%), radial-gradient(60% 80% at 45% 20%, rgb(84 170 186 / 0.2) 0%, transparent 60%), #151618",
  "stage": "radial-gradient(120% 90% at 0% 0%, rgb(84 170 186 / 0.35) 0%, transparent 60%), radial-gradient(110% 90% at 100% 100%, rgb(126 110 214 / 0.32) 0%, transparent 62%), linear-gradient(160deg, #11261c, #0f2226 50%, #1b1730)",
  "stage-2": "radial-gradient(100% 80% at 100% 0%, rgb(126 110 214 / 0.3) 0%, transparent 60%), linear-gradient(200deg, #12271c, #10222a 55%, #241d14)",
  "tile": "linear-gradient(180deg, #19201d, #0f1412)",
  "tile-edge": "inset 0 1px 0 rgb(255 255 255 / 0.08), inset 0 0 0 1px rgb(255 255 255 / 0.06)",
  "win-edge": "rgb(255 255 255 / 0.1)",
};

export const presto = { light: prestoLight, dark: { ...prestoLight, ...prestoDark } };

export const prestoCss = `
${cssVars({ ...prestoLight, font: fonts.text, display: fonts.display, mono: fonts.mono })}
&[data-scheme="dark"] {
${cssVars(prestoDark)}
}
`;
