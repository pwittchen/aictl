// Page theme, shared by every page: System (default) → Light → Dark, persisted in localStorage.
// The inline script in each page's <head> applies the saved choice before first paint.
const root = document.documentElement;
const toggle = document.querySelector(".theme-toggle");
const MODES = ["system", "light", "dark"];
const LABELS = { system: "System", light: "Light", dark: "Dark" };

function currentMode() {
  const t = root.dataset.theme;
  return t === "light" || t === "dark" ? t : "system";
}

function applyMode(mode) {
  if (mode === "system") delete root.dataset.theme;
  else root.dataset.theme = mode;
  try {
    if (mode === "system") localStorage.removeItem("aictl-theme");
    else localStorage.setItem("aictl-theme", mode);
  } catch {}
  toggle.dataset.mode = mode;
  toggle.title = toggle.ariaLabel = `Theme: ${LABELS[mode]}`;
}

toggle.addEventListener("click", () => {
  applyMode(MODES[(MODES.indexOf(currentMode()) + 1) % MODES.length]);
});

applyMode(currentMode());
