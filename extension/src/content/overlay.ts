import { mark } from "../shared/icons";
import { t } from "../shared/i18n";

const CSS = `
:host { all: initial; }
.icon { position: fixed; z-index: 2147483646; width: 22px; height: 22px; padding: 0; margin: 0; border: 0; border-radius: 7px;
  background: transparent; cursor: pointer; display: none; align-items: center; justify-content: center; opacity: .9;
  transition: opacity .12s ease; }
.icon:hover { opacity: 1; }
.icon.on { display: flex; }
iframe { position: fixed; z-index: 2147483647; border: 0; margin: 0; padding: 0; border-radius: 10px; display: none;
  color-scheme: light dark; background: transparent;
  box-shadow: 0 0 0 0.5px rgba(0, 0, 0, .2), 0 8px 24px rgba(0, 0, 0, .16);
  opacity: 0; transform: translateY(-2px); transition: opacity .14s ease, transform .14s ease; }
iframe.on { display: block; }
iframe.shown { opacity: 1; transform: none; }
@media (prefers-reduced-motion: reduce) { .icon, iframe { transition: none; } iframe { transform: none; } }
`;

export type Placement = "field" | "card";

export class Panel {
  frame: HTMLIFrameElement;
  token = "";
  height = 0;
  constructor(
    private root: ShadowRoot,
    public placement: Placement,
  ) {
    this.frame = document.createElement("iframe");
    this.frame.setAttribute("allowtransparency", "true");
    this.frame.setAttribute("tabindex", "-1");
    this.frame.setAttribute("title", "Presto");
    root.appendChild(this.frame);
  }

  open(): string {
    this.token = [...crypto.getRandomValues(new Uint8Array(16))].map((b) => b.toString(16).padStart(2, "0")).join("");
    this.height = this.placement === "card" ? 172 : 64;
    this.frame.src = `${chrome.runtime.getURL("menu.html")}#${this.token}`;
    this.frame.classList.add("on");
    this.frame.classList.remove("shown");
    return this.token;
  }

  isOpen(): boolean {
    return this.frame.classList.contains("on");
  }

  close(): void {
    this.token = "";
    this.frame.classList.remove("on", "shown");
    this.frame.src = "about:blank";
  }

  resize(height: number): void {
    this.height = Math.min(Math.max(height, 40), 440);
    this.frame.classList.add("shown");
  }

  place(anchor: DOMRect | null): void {
    const vw = innerWidth;
    const vh = innerHeight;
    const s = this.frame.style;
    if (this.placement === "card" || !anchor) {
      const w = Math.min(340, vw - 24);
      s.width = `${w}px`;
      s.height = `${this.height}px`;
      s.left = `${vw - w - 16}px`;
      s.top = "16px";
      return;
    }
    const w = Math.min(Math.max(anchor.width, 300), 380, vw - 16);
    let left = Math.min(Math.max(8, anchor.left), vw - w - 8);
    let top = anchor.bottom + 6;
    if (top + this.height > vh - 8 && anchor.top - this.height - 6 > 8) top = anchor.top - this.height - 6;
    s.width = `${w}px`;
    s.height = `${this.height}px`;
    s.left = `${left}px`;
    s.top = `${top}px`;
  }
}

export class Overlay {
  host: HTMLElement;
  root: ShadowRoot;
  icon: HTMLButtonElement;
  menu: Panel;
  card: Panel;
  field: HTMLInputElement | HTMLSelectElement | null = null;
  private raf = 0;

  constructor(onIcon: () => void) {
    this.host = document.createElement("presto-overlay");
    this.root = this.host.attachShadow({ mode: "closed" });
    const style = document.createElement("style");
    style.textContent = CSS;
    this.root.appendChild(style);
    this.icon = document.createElement("button");
    this.icon.className = "icon";
    this.icon.type = "button";
    this.icon.tabIndex = -1;
    this.icon.setAttribute("aria-label", t("menuButton"));
    this.icon.innerHTML = mark(16);
    this.icon.addEventListener("mousedown", (e) => e.preventDefault());
    this.icon.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      onIcon();
    });
    this.root.appendChild(this.icon);
    this.menu = new Panel(this.root, "field");
    this.card = new Panel(this.root, "card");
    const relayout = () => this.schedule();
    addEventListener("scroll", relayout, true);
    addEventListener("resize", relayout);
  }

  mount(): void {
    if (!this.host.isConnected) document.documentElement.appendChild(this.host);
  }

  owns(node: EventTarget | null): boolean {
    return node === this.host;
  }

  attach(field: HTMLInputElement | HTMLSelectElement): void {
    this.mount();
    this.field = field;
    this.icon.classList.toggle("on", field.getBoundingClientRect().width >= 80 && !(field instanceof HTMLSelectElement));
    this.layout();
  }

  detach(): void {
    this.field = null;
    this.icon.classList.remove("on");
    this.menu.close();
  }

  schedule(): void {
    if (this.raf) return;
    this.raf = requestAnimationFrame(() => {
      this.raf = 0;
      this.layout();
    });
  }

  layout(): void {
    if (this.field && !this.field.isConnected) {
      this.detach();
    }
    const r = this.field?.getBoundingClientRect() ?? null;
    if (r && this.icon.classList.contains("on")) {
      this.icon.style.left = `${r.right - 22 - Math.min(10, Math.max(4, (r.height - 22) / 2))}px`;
      this.icon.style.top = `${r.top + (r.height - 22) / 2}px`;
    }
    if (this.menu.isOpen()) this.menu.place(r);
    if (this.card.isOpen()) this.card.place(null);
  }
}
