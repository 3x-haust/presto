(() => {
  const demo = document.querySelector("[data-demo]");
  if (!demo) return;
  const still = window.matchMedia("(prefers-reduced-motion: reduce)");
  const replay = demo.querySelector("[data-replay]");
  const pop = demo.querySelector(".pop");
  const user = demo.querySelector('[data-f="user"]');
  const fields = [...demo.querySelectorAll(".field")];
  const states = ["is-armed", "is-pop", "is-press", "is-press-btn", "is-stamp", "is-done"];
  let timers = [];

  const at = (ms, fn) => timers.push(setTimeout(fn, ms));
  const place = () => {
    pop.style.top = `${user.offsetTop + user.offsetHeight + 6}px`;
  };

  function reset() {
    timers.forEach(clearTimeout);
    timers = [];
    demo.classList.remove(...states);
    fields.forEach((f) => f.classList.remove("filled", "settled"));
  }

  function play() {
    reset();
    if (still.matches) {
      demo.classList.add("is-done");
      replay.hidden = true;
      return;
    }
    replay.hidden = true;
    place();
    demo.classList.add("is-armed");
    at(700, () => demo.classList.add("is-pop"));
    at(1500, () => demo.classList.add("is-press"));
    at(1750, () => demo.classList.remove("is-pop", "is-press"));
    fields.forEach((f, i) => {
      at(1850 + i * 140, () => f.classList.add("filled"));
      at(2900 + i * 140, () => f.classList.add("settled"));
    });
    at(2350, () => demo.classList.add("is-stamp"));
    at(3300, () => demo.classList.add("is-press-btn"));
    at(3450, () => demo.classList.remove("is-press-btn"));
    at(3500, () => demo.classList.add("is-done"));
    at(4200, () => (replay.hidden = false));
  }

  replay.addEventListener("click", play);
  window.addEventListener("resize", place);

  if (still.matches) {
    play();
  } else if ("IntersectionObserver" in window) {
    const io = new IntersectionObserver((entries) => {
      if (entries.some((e) => e.isIntersecting)) {
        io.disconnect();
        play();
      }
    }, { threshold: 0.4 });
    io.observe(demo);
  } else {
    play();
  }
})();
