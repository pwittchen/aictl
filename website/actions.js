// Copying and download goals, shared by the landing page and the docs.
const page = () => location.pathname.replace(/^\/|\.html$|\/$/g, "") || "home";

// DataFast goal. Does nothing when the tracker is blocked or not loaded yet.
export function track(goal, params) {
  try {
    window.datafast?.(goal, { ...params, page: page() });
  } catch {}
}

// Copies `text()` on click. When `source` carries data-install, it is an install command.
export function onCopy(button, text, source = button) {
  let timer;
  button.addEventListener("click", async () => {
    const { install, installMethod } = source.dataset;
    if (install) track(`copy_install_${install}`, { method: installMethod || "script" });
    try {
      await navigator.clipboard.writeText(text());
    } catch {
      return;
    }
    button.classList.add("copied");
    clearTimeout(timer);
    timer = setTimeout(() => button.classList.remove("copied"), 1500);
  });
}

export function trackDownloads() {
  document.querySelectorAll("a[data-arch]").forEach((a) => {
    a.addEventListener("click", () => track("download_desktop_macos", { arch: a.dataset.arch }));
  });
}
