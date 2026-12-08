import { getDomain } from "tldts";

export interface Page {
  host: string;
  https: boolean;
}

export function page(url: string | undefined): Page | null {
  if (!url) return null;
  let u: URL;
  try {
    u = new URL(url);
  } catch {
    return null;
  }
  if (u.protocol !== "https:" && u.protocol !== "http:") return null;
  const host = u.hostname.replace(/\.$/, "").toLowerCase();
  if (!host) return null;
  return { host, https: u.protocol === "https:" };
}

function isIp(host: string): boolean {
  return /^\d{1,3}(\.\d{1,3}){3}$/.test(host) || host.startsWith("[");
}

export function isLocal(host: string): boolean {
  return (
    host === "localhost" ||
    host.endsWith(".localhost") ||
    /^127\./.test(host) ||
    host === "[::1]"
  );
}

export function siteOfHost(host: string): string {
  if (isIp(host) || isLocal(host)) return host;
  return getDomain(host, { allowPrivateDomains: true }) ?? host;
}

export function siteOf(url: string | undefined): string | null {
  const p = page(url);
  return p ? siteOfHost(p.host) : null;
}

export function sameSite(a: string | undefined, b: string | undefined): boolean {
  const x = siteOf(a);
  return x !== null && x === siteOf(b);
}

export function isSecure(url: string | undefined): boolean {
  const p = page(url);
  return !!p && (p.https || isLocal(p.host));
}

export function hostOf(url: string | undefined): string {
  return page(url)?.host ?? "";
}

export function normalizeDomain(text: string): string | null {
  let t = text.trim().toLowerCase();
  if (!t) return null;
  if (!t.includes("://")) t = `https://${t}`;
  const p = page(t);
  if (!p) return null;
  const host = p.host.replace(/^www\./, "");
  if (!(host.includes(".") || host === "localhost")) return null;
  if (!/^[a-z0-9.-]+$/.test(host) && !/^xn--/.test(host)) return null;
  return host;
}

export function isExcluded(url: string | undefined, excluded: string[]): boolean {
  const host = hostOf(url);
  if (!host) return false;
  return excluded.some((d) => host === d || host.endsWith(`.${d}`));
}
