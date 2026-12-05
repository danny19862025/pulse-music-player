// Scroll reveal and motion for the Pulse Music Player website.
// Everything stays fully visible without JavaScript, and for people who ask their
// system for reduced motion (the "motion" class below is never added for them).
(() => {
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const root = document.documentElement;
  if (reduce || !("IntersectionObserver" in window)) return;
  root.classList.add("motion");

  // ── what reveals, and how ──
  // [selector, effect, stagger the matches inside the same parent]
  const RULES = [
    [".section-head", "up", false],
    [".studio-shell", "rise", false],
    [".shot-hero", "zoom", false],
    [".shot-grid .shot", "up", true],
    [".feature-grid .card", "up", true],
    [".install-wrap > *", "up", true],
    ["#install .download-banner", "up", true],
    [".more-grid .more-card", "up", true],
  ];
  const targets = [];
  for (const [sel, effect, stagger] of RULES) {
    const groups = new Map();
    document.querySelectorAll(sel).forEach((el) => {
      if (el.dataset.reveal) return;
      el.dataset.reveal = effect;
      const key = stagger ? el.parentElement : el;
      const i = groups.get(key) ?? 0;
      groups.set(key, i + 1);
      el.style.setProperty("--reveal-delay", `${Math.min(i, 8) * 90}ms`);
      targets.push(el);
    });
  }

  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        const el = e.target;
        el.classList.add("is-visible");
        io.unobserve(el);
        // once it has appeared, hover effects should respond at once
        setTimeout(() => el.style.setProperty("--reveal-delay", "0ms"), 1700);
      }
    },
    { rootMargin: "0px 0px -8% 0px", threshold: 0.12 },
  );
  targets.forEach((el) => io.observe(el));

  // ── hero: play the intro once the page is ready ──
  // (a timer too, so it never waits on a tab that opened in the background)
  const heroIn = () => root.classList.add("hero-in");
  requestAnimationFrame(() => requestAnimationFrame(heroIn));
  setTimeout(heroIn, 120);

  // ── scroll progress bar, header state and gentle parallax on the glow ──
  const bar = document.createElement("div");
  bar.className = "scroll-progress";
  bar.setAttribute("aria-hidden", "true");
  document.body.prepend(bar);
  const header = document.querySelector(".site-header");
  let ticking = false;
  function onScroll() {
    ticking = false;
    const y = window.scrollY;
    const max = document.documentElement.scrollHeight - window.innerHeight;
    bar.style.transform = `scaleX(${max > 0 ? Math.min(1, y / max) : 0})`;
    header?.classList.toggle("scrolled", y > 12);
    root.style.setProperty("--scroll-y", String(y));
  }
  window.addEventListener(
    "scroll",
    () => {
      if (!ticking) {
        ticking = true;
        requestAnimationFrame(onScroll);
      }
    },
    { passive: true },
  );
  onScroll();

  // ── screenshots tilt toward the pointer (mouse only) ──
  if (window.matchMedia("(hover: hover) and (pointer: fine)").matches) {
    document.querySelectorAll(".shot img").forEach((img) => {
      img.addEventListener("pointermove", (ev) => {
        const r = img.getBoundingClientRect();
        const x = (ev.clientX - r.left) / r.width - 0.5;
        const y = (ev.clientY - r.top) / r.height - 0.5;
        img.style.transform = `perspective(1200px) rotateY(${x * 5}deg) rotateX(${-y * 5}deg) translateY(-4px)`;
      });
      img.addEventListener("pointerleave", () => (img.style.transform = ""));
    });
  }
})();
