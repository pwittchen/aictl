import "./theme.js";
import { onCopy, trackDownloads } from "./actions.js";

const side = document.querySelector(".docs-side");
const menu = document.querySelector(".docs-menu");
const menuCurrent = document.querySelector(".docs-menu-current");
const filter = document.querySelector(".docs-filter input");
const links = [...document.querySelectorAll(".docs-toc a")];
const byId = new Map(links.map((a) => [a.hash.slice(1), a]));

// ---------------------------------------------------------------------------------------------
// Syntax colors for the code blocks, in the page's ANSI tokens. data-lang: "sh" is one command,
// "script" a shell file or a longer snippet, "json" and "toml" are what they say.
const esc = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const span = (cls, s) => `<span class="${cls}">${esc(s)}</span>`;

// Strings ("…", '…') and a trailing # comment; `commentAt` says where a # starts a comment.
function tokenize(line, commentAt, plain) {
  let out = "";
  let i = 0;
  let buf = "";
  const flush = () => {
    out += plain(buf);
    buf = "";
  };
  while (i < line.length) {
    const ch = line[i];
    if (ch === '"' || ch === "'") {
      let j = i + 1;
      while (j < line.length && line[j] !== ch) j += line[j] === "\\" && ch === '"' ? 2 : 1;
      flush();
      out += span("c-str", line.slice(i, j + 1));
      i = j + 1;
    } else if (ch === "#" && commentAt(line, i)) {
      flush();
      out += span("c-com", line.slice(i));
      return out;
    } else {
      buf += ch;
      i++;
    }
  }
  flush();
  return out;
}

function toml(line) {
  if (/^\s*\[/.test(line) && !line.includes("=")) {
    const m = line.match(/^(\s*\[\[?[^\]]*\]\]?)(.*)$/);
    if (m) return span("c-sec", m[1]) + tokenize(m[2], () => true, esc);
  }
  return tokenize(line, () => true, (s) =>
    esc(s).replace(/(=\s*|\[|,\s*)(-?\d[\d_.]*|true|false)\b/g, '$1<span class="c-num">$2</span>'),
  );
}

const shComment = (s, i) => i === 0 || /\s/.test(s[i - 1]);
const sh = (line) => `<span class="c-prompt">$</span> ${tokenize(line, shComment, esc)}`;
const script = (line) => tokenize(line, shComment, esc);

function json(line) {
  if (/^\s*#/.test(line)) return span("c-com", line);
  return line.replace(/("(?:[^"\\]|\\.)*")(\s*:)?|\b(-?\d[\d.]*|true|false|null)\b|[&<>]/g, (m, str, colon, num) => {
    if (str) return span(colon ? "c-key" : "c-str", str) + (colon ?? "");
    return num ? span("c-num", num) : esc(m);
  });
}

const LANGS = { sh, script, json, toml };
document.querySelectorAll("pre[data-lang]").forEach((pre) => {
  const code = pre.querySelector("code");
  code.innerHTML = code.textContent.split("\n").map(LANGS[pre.dataset.lang]).join("\n");
});

// ---------------------------------------------------------------------------------------------
// Copy buttons on code blocks; the install commands count as a goal.
const COPY_ICONS =
  '<svg class="icon-copy" viewBox="0 0 16 16" aria-hidden="true"><rect x="5.5" y="5.5" width="8" height="8" rx="1.5"/><path d="M10.5 3.5v-.5a1 1 0 0 0-1-1h-6a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h.5"/></svg>' +
  '<svg class="icon-check" viewBox="0 0 16 16" aria-hidden="true"><path d="m3 8.5 3.5 3.5L13 4.5"/></svg>';

document.querySelectorAll("pre.code").forEach((pre) => {
  const text = pre.querySelector("code").textContent;
  const button = document.createElement("button");
  button.type = "button";
  button.className = "copy-btn";
  button.ariaLabel = button.title = "Copy";
  button.innerHTML = COPY_ICONS;
  onCopy(button, () => (pre.dataset.lang === "sh" ? text.replace(/^\$ /, "") : text), pre);
  pre.append(button);
});

// ---------------------------------------------------------------------------------------------
// The three parts (desktop, terminal, server): one is shown at a time, picked by the hash. The
// license section belongs to none of them and is always there.
const parts = [...document.querySelectorAll(".docs-part")];
let part = null;

function partOf(hash) {
  const el = hash.length > 1 && document.getElementById(hash.slice(1));
  return el ? (el.closest(".docs-part")?.id ?? null) : null;
}

function showPart(id) {
  if (!id || id === part) return;
  part = id;
  parts.forEach((p) => (p.hidden = p.id !== id));
  document.querySelectorAll(".docs-switch a").forEach((a) => {
    if (a.hash === `#${id}`) a.setAttribute("aria-current", "true");
    else a.removeAttribute("aria-current");
  });
  applyFilter();
}

// Before the browser follows a link its target has to be on the page.
document.addEventListener("click", (e) => {
  const a = e.target.closest('a[href^="#"]');
  if (a) showPart(partOf(a.hash));
});
addEventListener("hashchange", () => {
  const id = partOf(location.hash);
  if (id === part || !id) return;
  showPart(id);
  document.getElementById(location.hash.slice(1)).scrollIntoView({ behavior: "instant" });
});

// ---------------------------------------------------------------------------------------------
// Scroll spy: the section at the top of the reading column is marked in the contents.
const allSections = [...document.querySelectorAll("section.doc")];
let current = null;

function setCurrent(id) {
  if (id === current) return;
  current = id;
  links.forEach((a) => a.classList.toggle("active", a.hash === `#${id}`));
  const link = byId.get(id);
  menuCurrent.textContent = link ? link.textContent : "";
  // Keep the active entry in view inside the sidebar (wide screens only).
  if (link && getComputedStyle(menu).display === "none") {
    const s = side.getBoundingClientRect();
    const l = link.getBoundingClientRect();
    if (l.top < s.top + 60 || l.bottom > s.bottom - 20) {
      side.scrollTo({ top: side.scrollTop + l.top - s.top - s.height / 3 });
    }
  }
}

function spy() {
  const line = Math.min(innerHeight * 0.3, 220);
  const sections = allSections.filter((s) => !s.closest("[hidden]"));
  let id = sections[0].id;
  for (const s of sections) {
    if (s.getBoundingClientRect().top - line <= 0) id = s.id;
    else break;
  }
  // At the very bottom, the last section wins even if it is short.
  if (innerHeight + scrollY >= document.documentElement.scrollHeight - 4) id = sections.at(-1).id;
  setCurrent(id);
}

let ticking = false;
addEventListener(
  "scroll",
  () => {
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(() => {
      ticking = false;
      spy();
    });
  },
  { passive: true },
);
addEventListener("resize", spy);

// ---------------------------------------------------------------------------------------------
// Narrow screens: the contents open from the sticky bar and close on a pick.
function setMenu(open) {
  side.classList.toggle("open", open);
  menu.setAttribute("aria-expanded", String(open));
  document.body.style.overflow = open ? "hidden" : "";
}
menu.addEventListener("click", () => setMenu(!side.classList.contains("open")));
links.forEach((a) => a.addEventListener("click", () => setMenu(false)));
addEventListener("keydown", (e) => {
  if (e.key === "Escape" && side.classList.contains("open")) setMenu(false);
});

// ---------------------------------------------------------------------------------------------
// Filter the contents: by entry title and by the words of its section, across all three parts. "/" focuses it; Enter
// jumps to the first match.
const sectionText = new Map(allSections.map((s) => [s.id, s.textContent.toLowerCase()]));
const empty = document.createElement("p");
empty.className = "docs-toc-empty";
empty.textContent = "no matches";
empty.hidden = true;
document.querySelector(".docs-toc").append(empty);

function applyFilter() {
  const q = filter.value.trim().toLowerCase();
  let any = false;
  document.querySelectorAll(".docs-toc-part").forEach((group) => {
    const own = !group.dataset.part || group.dataset.part === part;
    let shownInPart = 0;
    group.querySelectorAll("ul").forEach((ul) => {
      let shown = 0;
      ul.querySelectorAll("li").forEach((li) => {
        const a = li.querySelector("a");
        const id = a.hash.slice(1);
        const hit = !q || a.textContent.toLowerCase().includes(q) || sectionText.get(id)?.includes(q);
        li.classList.toggle("filtered-out", !hit);
        if (hit) shown++;
      });
      ul.classList.toggle("filtered-out", shown === 0);
      ul.previousElementSibling.classList.toggle("filtered-out", shown === 0);
      shownInPart += shown;
    });
    group.hidden = q ? shownInPart === 0 : !own;
    // The part's name is only needed while results from all of them are listed.
    group.querySelector(".docs-toc-title")?.toggleAttribute("hidden", !q);
    if (shownInPart) any = true;
  });
  empty.hidden = any;
}

filter.addEventListener("input", applyFilter);
filter.addEventListener("keydown", (e) => {
  if (e.key === "Enter") {
    const first = links.find((a) => !a.closest("li").classList.contains("filtered-out"));
    if (first) {
      first.click();
      filter.blur();
    }
  } else if (e.key === "Escape") {
    filter.value = "";
    applyFilter();
    filter.blur();
  }
});
addEventListener("keydown", (e) => {
  if (e.key !== "/" || e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.target.closest("input, textarea, [contenteditable]")) return;
  e.preventDefault();
  if (getComputedStyle(menu).display !== "none") setMenu(true);
  filter.focus();
});

// ---------------------------------------------------------------------------------------------
trackDownloads();
showPart(partOf(location.hash) ?? "desktop");
if (location.hash.length > 1) document.getElementById(location.hash.slice(1))?.scrollIntoView({ behavior: "instant" });
spy();
