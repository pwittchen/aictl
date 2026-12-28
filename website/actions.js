// Copying, shared by the landing page and the docs.

// Copies `text()` on click.
export function onCopy(button, text) {
  let timer;
  button.addEventListener("click", async () => {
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
