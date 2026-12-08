import { siteIcon } from "./site-icons";

export function brandTile(sites: string[] | undefined, small: boolean | "big" = false): string | null {
  const b = (sites ?? []).map((s) => siteIcon(s)).find((x) => x);
  if (!b) return null;
  return `<span class="tile brand${small === "big" ? " big" : small ? " small" : ""}${b.light ? " light" : ""}" style="--b:${b.hex}"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${b.path}"/></svg></span>`;
}
