import "./theme.js";
import { onCopy, trackDownloads } from "./actions.js";

document.querySelectorAll(".install-cmd").forEach((button) => {
  onCopy(button, () => button.querySelector("code").textContent);
});
trackDownloads();

// The preview window: desktop, terminal or server.
const chips = [...document.querySelectorAll(".view-chip")];

function show(chip) {
  chips.forEach((c) => {
    const on = c === chip;
    c.setAttribute("aria-selected", String(on));
    c.tabIndex = on ? 0 : -1;
    document.getElementById(c.getAttribute("aria-controls")).hidden = !on;
  });
}

chips.forEach((chip, i) => {
  chip.addEventListener("click", () => show(chip));
  chip.addEventListener("keydown", (e) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!step) return;
    const next = chips[(i + step + chips.length) % chips.length];
    show(next);
    next.focus();
  });
});

// The engine diagram draws itself once, the first time it scrolls into view.
const flow = document.querySelector(".flow");
flow.classList.add("draw", "wait");
new IntersectionObserver((entries, observer) => {
  if (!entries.some((e) => e.isIntersecting)) return;
  observer.disconnect();
  flow.classList.remove("wait");
}, { rootMargin: "0px 0px -30% 0px" }).observe(flow);
