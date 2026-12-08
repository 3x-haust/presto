import { isExcluded, isSecure, page } from "./site";

export interface Settings {
  autofill: boolean;
  inlineMenu: "focus" | "off";
  savePrompt: boolean;
  passkeys: boolean;
  allowInsecure: boolean;
  excluded: string[];
}

export const defaults: Settings = {
  autofill: true,
  inlineMenu: "focus",
  savePrompt: true,
  passkeys: true,
  allowInsecure: false,
  excluded: [],
};

export async function loadSettings(): Promise<Settings> {
  const got = await chrome.storage.local.get("settings");
  return { ...defaults, ...((got.settings as Partial<Settings>) ?? {}) };
}

export async function saveSettings(s: Settings): Promise<void> {
  await chrome.storage.local.set({ settings: s });
}

export function onSettings(cb: (s: Settings) => void): void {
  chrome.storage.onChanged.addListener((changes, area) => {
    if (area === "local" && changes.settings) {
      cb({ ...defaults, ...((changes.settings.newValue as Partial<Settings>) ?? {}) });
    }
  });
}

export type PageBlock = "not-a-page" | "excluded" | "insecure" | null;

export function pageBlock(url: string | undefined, s: Settings): PageBlock {
  if (!page(url)) return "not-a-page";
  if (isExcluded(url, s.excluded)) return "excluded";
  if (!s.allowInsecure && !isSecure(url)) return "insecure";
  return null;
}
