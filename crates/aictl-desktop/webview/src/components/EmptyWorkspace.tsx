import type { Component } from "solid-js";
import { Show, createSignal, onMount } from "solid-js";

import { ipc, type WorkspaceState } from "../lib/ipc";

interface Props {
  workspace: WorkspaceState;
  onPick: () => void;
  onUseDefault: () => void;
  onOpenSettings?: () => void;
}

const EmptyWorkspace: Component<Props> = (props) => {
  const [defaultPath, setDefaultPath] = createSignal<string | null>(null);

  onMount(() => {
    void ipc
      .defaultWorkspacePath()
      .then((p) => setDefaultPath(p))
      .catch(() => setDefaultPath(null));
  });

  return (
    <section class="empty-state">
      <h1>Pick a workspace</h1>
      <p>
        The agent reads and writes files only inside the folder you choose. New
        here? The default one is{" "}
        <code>{defaultPath() ?? "~/.aictl/workspace"}</code>.
      </p>
      <Show when={props.workspace.error}>
        <p style={{ color: "var(--danger)" }}>{props.workspace.error}</p>
      </Show>
      <div class="empty-state__actions">
        <button type="button" onClick={props.onUseDefault}>
          Use default workspace
        </button>
        <button
          type="button"
          class="empty-state__secondary"
          onClick={props.onPick}
        >
          Choose folder…
        </button>
      </div>
      <p class="empty-state__hint">
        To talk to a model you also need a provider API key: add it in{" "}
        <Show
          when={props.onOpenSettings}
          fallback={<strong>Settings</strong>}
        >
          <a
            href="#"
            onClick={(e) => {
              e.preventDefault();
              props.onOpenSettings?.();
            }}
          >
            Settings
          </a>
        </Show>
        {" "}→ API keys.
      </p>
    </section>
  );
};

export default EmptyWorkspace;
