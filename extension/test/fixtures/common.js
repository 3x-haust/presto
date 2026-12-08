window.state = {};
window.events = [];
function track(el) {
  const proto = Object.getPrototypeOf(el);
  const desc = Object.getOwnPropertyDescriptor(proto, "value");
  let tracked = el.value;
  Object.defineProperty(el, "value", {
    configurable: true,
    get() { return desc.get.call(this); },
    set(v) { tracked = String(v); desc.set.call(this, v); },
  });
  el.addEventListener("input", () => {
    const now = desc.get.call(el);
    if (now === tracked) return;
    tracked = now;
    window.state[el.name || el.id] = now;
  });
  el.addEventListener("change", () => window.events.push("change:" + (el.name || el.id)));
}
document.querySelectorAll("input, select").forEach(track);
new MutationObserver(() => document.querySelectorAll("input:not([data-tracked]), select:not([data-tracked])").forEach((el) => { el.dataset.tracked = "1"; track(el); }))
  .observe(document.documentElement, { childList: true, subtree: true });
document.querySelectorAll("input, select").forEach((el) => (el.dataset.tracked = "1"));
