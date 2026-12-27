// The menu on small screens, and the search. The pages work without it.
"use strict";

{
  const root = document.body.dataset.root;
  document.documentElement.classList.add("js");

  const menu = document.getElementById("menu");
  const openMenu = document.getElementById("open-menu");
  if (menu) {
    const show = (open) => {
      menu.classList.toggle("open", open);
      openMenu.setAttribute("aria-expanded", String(open));
    };
    openMenu.hidden = false;
    openMenu.addEventListener("click", () => show(!menu.classList.contains("open")));
    addEventListener("keydown", (e) => {
      if (e.key === "Escape") show(false);
    });
    // The current page's place in the menu, without moving the page.
    const now = menu.querySelector("[aria-current]");
    if (now) menu.scrollTop = now.offsetTop - menu.offsetTop - menu.clientHeight / 2;
  }

  const dialog = document.getElementById("search");
  const query = document.getElementById("query");
  const state = document.getElementById("search-state");
  const found = document.getElementById("found");
  // Of each part: the page's title, the heading, the address and the text.
  let parts = null;

  async function load() {
    try {
      const reply = await fetch(`${root}search.json`);
      if (!reply.ok) throw new Error(String(reply.status));
      parts = (await reply.json()).map(([page, heading, url, text]) => ({ page, heading, url, text, low: text.toLowerCase(), name: `${heading || page}`.toLowerCase(), whole: `${page} ${heading}`.toLowerCase() }));
      search();
    } catch {
      state.textContent = "The search could not be loaded. Close it and try again.";
    }
  }

  function search() {
    const words = query.value.toLowerCase().split(/\s+/).filter(Boolean);
    found.replaceChildren();
    if (!parts) {
      state.textContent = "Loading…";
      return;
    }
    if (words.length === 0) {
      state.textContent = "";
      return;
    }
    const hits = [];
    for (const part of parts) {
      let points = part.name === words.join(" ") ? 100 : 0;
      for (const word of words) {
        const at = part.whole.indexOf(word);
        // A word in a heading counts more, the most at a word's start.
        if (at >= 0) points += /\w/.test(part.whole[at - 1] ?? "") ? 10 : 30;
        else if (!part.low.includes(word)) {
          points = 0;
          break;
        }
        if (part.name.includes(word)) points += 10;
        points += Math.min(part.low.split(word).length - 1, 8);
      }
      if (points > 0) hits.push([points, part]);
    }
    hits.sort((a, b) => b[0] - a[0]);
    state.textContent = hits.length === 0 ? "Nothing found." : "";
    found.append(...hits.slice(0, 20).map(([, part]) => result(part, words)));
  }

  function result(part, words) {
    const item = document.createElement("li");
    const link = document.createElement("a");
    link.href = `${root}docs/${part.url}`;
    link.append(part.heading ? `${part.page}: ${part.heading}` : part.page);
    const small = document.createElement("small");
    const at = Math.max(0, part.low.indexOf(words[0]));
    const from = Math.max(0, at - 30);
    const size = part.low.includes(words[0]) ? words[0].length : 0;
    const mark = document.createElement("mark");
    mark.textContent = part.text.slice(at, at + size);
    small.append((from > 0 ? "…" : "") + part.text.slice(from, at), mark, part.text.slice(at + size, at + 120));
    link.append(small);
    item.append(link);
    return item;
  }

  function open() {
    if (dialog.open) return;
    dialog.showModal();
    query.select();
    search();
    if (!parts) load();
  }

  const openSearch = document.getElementById("open-search");
  openSearch.hidden = false;
  openSearch.title = "Search (/)";
  openSearch.addEventListener("click", open);
  query.addEventListener("input", search);
  addEventListener("keydown", (e) => {
    const typing = e.target.closest?.("input, textarea, select, [contenteditable]");
    if ((e.key === "/" && !typing && !e.ctrlKey && !e.metaKey && !e.altKey) || (e.key === "k" && (e.ctrlKey || e.metaKey))) {
      e.preventDefault();
      open();
    }
  });
  // A click beside the dialog, or on a result of the page that is open.
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog || e.target.closest("a")) dialog.close();
  });
  dialog.addEventListener("keydown", (e) => {
    const links = [...found.querySelectorAll("a")];
    const at = links.indexOf(document.activeElement);
    if (e.key === "ArrowDown") links[Math.min(at + 1, links.length - 1)]?.focus();
    else if (e.key === "ArrowUp") (at > 0 ? links[at - 1] : query).focus();
    else if (e.key === "Enter" && at < 0) links[0]?.click();
    else return;
    e.preventDefault();
  });
}
