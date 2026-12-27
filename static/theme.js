// The light or dark theme. The page loads this before it is drawn, so that it
// does not flash in the other theme. A reader's choice is kept for the next
// visit, unless it is the system's own theme: then the page follows the system.
"use strict";

{
  const root = document.documentElement;
  const system = matchMedia("(prefers-color-scheme: dark)");
  const ofSystem = () => (system.matches ? "dark" : "light");

  const show = () => {
    let kept = null;
    try {
      kept = localStorage.getItem("theme");
    } catch {}
    use(kept === "dark" || kept === "light" ? kept : ofSystem());
  };
  const use = (theme) => {
    root.dataset.theme = theme;
    document.getElementById("theme")?.setAttribute("aria-pressed", String(theme === "dark"));
  };

  show();
  system.addEventListener("change", show);
  // A choice made in another tab, or on a later page before "back".
  addEventListener("storage", show);
  addEventListener("pageshow", (e) => {
    if (e.persisted) show();
  });

  addEventListener("DOMContentLoaded", () => {
    use(root.dataset.theme);
    document.getElementById("theme").addEventListener("click", () => {
      const theme = root.dataset.theme === "dark" ? "light" : "dark";
      use(theme);
      // Without storage the choice lasts until the next page.
      try {
        if (theme === ofSystem()) localStorage.removeItem("theme");
        else localStorage.setItem("theme", theme);
      } catch {}
    });
  });
}
