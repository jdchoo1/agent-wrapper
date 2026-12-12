(() => {
  const root = document.documentElement;
  const supported = ["en", "zh"];
  const copy = {
    en: { copy: "Copy", copied: "Copied", menu: "Menu", close: "Close" },
    zh: { copy: "复制", copied: "已复制", menu: "菜单", close: "关闭" },
  };

  const current = () => (supported.includes(root.dataset.lang) ? root.dataset.lang : "en");
  const text = (key) => copy[current()][key];

  function updateDemo() {
    const image = document.querySelector("[data-demo-gif]");
    if (!image) return;
    const suffix = current() === "zh" ? "Zh" : "En";
    const playing = image.dataset.playing === "true";
    const source = image.dataset[`${playing ? "gif" : "poster"}${suffix}`];
    if (source && image.getAttribute("src") !== source) image.src = source;
    const alt = image.dataset[`alt${suffix}`];
    if (alt) image.alt = alt;
    const button = document.querySelector("[data-demo-play]");
    if (button) button.hidden = playing;
  }

  function setupDemoPlay() {
    const button = document.querySelector("[data-demo-play]");
    const image = document.querySelector("[data-demo-gif]");
    if (!button || !image) return;
    button.addEventListener("click", () => {
      const suffix = current() === "zh" ? "Zh" : "En";
      image.dataset.playing = "true";
      image.src = image.dataset[`gif${suffix}`];
      button.hidden = true;
    });
  }

  function applyLanguage(language) {
    const next = supported.includes(language) ? language : "en";
    root.dataset.lang = next;
    root.lang = next === "zh" ? "zh-CN" : "en";
    try {
      localStorage.setItem("aw-lang", next);
    } catch {
      /* storage may be unavailable */
    }
    document.querySelectorAll("[data-lang-button]").forEach((button) => {
      button.setAttribute("aria-pressed", String(button.dataset.langButton === next));
    });
    const body = document.body;
    if (body) {
      const title = body.dataset[`title${next === "zh" ? "Zh" : "En"}`];
      if (title) document.title = title;
      const description = body.dataset[`desc${next === "zh" ? "Zh" : "En"}`];
      const meta = document.querySelector('meta[name="description"]');
      if (description && meta) meta.setAttribute("content", description);
    }
    const menuButton = document.querySelector("[data-menu-toggle]");
    if (menuButton) menuButton.textContent = menuButton.getAttribute("aria-expanded") === "true" ? text("close") : text("menu");
    document.querySelectorAll(".copy").forEach((button) => {
      if (!button.classList.contains("copied")) button.textContent = text("copy");
    });
    updateDemo();
  }

  function setupLanguage() {
    document.querySelectorAll("[data-lang-button]").forEach((button) => {
      button.addEventListener("click", () => applyLanguage(button.dataset.langButton));
    });
    applyLanguage(current());
  }


  function setupAnnouncement() {
    const bar = document.querySelector("[data-announcement]");
    const button = document.querySelector("[data-announcement-close]");
    if (!bar || !button) return;
    button.addEventListener("click", () => {
      bar.hidden = true;
    });
  }

  function setupMenu() {
    const button = document.querySelector("[data-menu-toggle]");
    const links = document.querySelector(".nav-links");
    if (!button || !links) return;

    const setOpen = (open) => {
      button.setAttribute("aria-expanded", String(open));
      button.textContent = open ? text("close") : text("menu");
      links.classList.toggle("open", open);
    };

    button.addEventListener("click", () => {
      setOpen(button.getAttribute("aria-expanded") !== "true");
    });
    links.addEventListener("click", (event) => {
      if (event.target.closest("a")) setOpen(false);
    });
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape") setOpen(false);
    });
    document.addEventListener("click", (event) => {
      if (!links.classList.contains("open")) return;
      if (!event.target.closest(".nav")) setOpen(false);
    });
  }

  function setupCopy() {
    const status = document.createElement("div");
    status.id = "copy-status";
    status.className = "sr-only";
    status.setAttribute("aria-live", "polite");
    status.style.cssText =
      "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;";
    document.body.appendChild(status);

    document.querySelectorAll(".code-block").forEach((block) => {
      if (block.querySelector(".copy")) return;
      const button = document.createElement("button");
      button.type = "button";
      button.className = "copy";
      button.textContent = text("copy");
      button.setAttribute("aria-label", current() === "zh" ? "复制代码" : "Copy code");
      button.addEventListener("click", async () => {
        const code = block.querySelector("code")?.innerText ?? block.innerText;
        try {
          await navigator.clipboard.writeText(code);
        } catch {
          const area = document.createElement("textarea");
          area.value = code;
          area.style.position = "fixed";
          area.style.opacity = "0";
          document.body.appendChild(area);
          area.select();
          document.execCommand("copy");
          area.remove();
        }
        button.textContent = text("copied");
        button.classList.add("copied");
        status.textContent = text("copied");
        window.setTimeout(() => {
          button.textContent = text("copy");
          button.classList.remove("copied");
        }, 1600);
      });
      block.appendChild(button);
    });
  }

  function setupReveal() {
    const items = document.querySelectorAll(".reveal");
    if (!items.length) return;
    if (!("IntersectionObserver" in window) || window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      items.forEach((item) => item.classList.add("visible"));
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("visible");
            observer.unobserve(entry.target);
          }
        });
      },
      { rootMargin: "0px 0px -8% 0px", threshold: 0.08 },
    );
    items.forEach((item) => observer.observe(item));
  }

  function setupMotionPreference() {
    updateDemo();
  }

  function setupYear() {
    document.querySelectorAll("[data-year]").forEach((node) => {
      node.textContent = String(new Date().getFullYear());
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", () => {
      setupLanguage();
      setupAnnouncement();
      setupMenu();
      setupCopy();
      setupReveal();
      setupMotionPreference();
      setupDemoPlay();
      setupYear();
    });
  } else {
    setupLanguage();
    setupAnnouncement();
    setupMenu();
    setupCopy();
    setupReveal();
    setupMotionPreference();
    setupDemoPlay();
    setupYear();
  }
})();
