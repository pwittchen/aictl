import { render } from "solid-js/web";
import App from "./App";
import { ipc } from "./lib/ipc";
import { applyAppearance } from "./components/Settings";

const root = document.getElementById("root");
if (!root) {
  throw new Error("missing #root mount node");
}

if (import.meta.env.PROD) {
  window.addEventListener("contextmenu", (event) => event.preventDefault());
}

// Hydrate theme, density and transparency before first paint so the dark/light flash is
// limited to the time the IPC call takes — much shorter than the agent
// loop, but still worth hiding behind a quick fetch on boot.
void Promise.all([
  ipc.configValue("AICTL_DESKTOP_THEME"),
  ipc.configValue("AICTL_DESKTOP_DENSITY"),
  ipc.configValue("AICTL_DESKTOP_TRANSPARENCY"),
])
  .then(([theme, density, transparency]) =>
    applyAppearance({
      theme: theme ?? "",
      density: density ?? "",
      transparency: transparency ?? "",
    }),
  )
  .catch(() => {
    // Boot failures fall back to the CSS defaults — better than blocking
    // render on a config read.
  });

render(() => <App />, root);
