import type { Component } from "solid-js";
import { Show } from "solid-js";

import type { WorkspaceState } from "../lib/ipc";
import Icon from "./Icon";

interface Props {
  workspace: WorkspaceState;
  onPickWorkspace: () => void;
  turnInFlight: boolean;
  onStop: () => void;
  sidebarVisible: boolean;
  onToggleSidebar: () => void;
  /// Most recent context-window usage as a 0..100 percentage. `null`
  /// before the first turn finishes — the meter is hidden in that
  /// state to avoid showing a 0% bar that doesn't reflect anything
  /// real.
  contextPct: number | null;
  contextTokens: { input: number; limit: number } | null;
  onShowContextDetails: () => void;
  /// Newest upstream version when an update is available, or `null`
  /// when the running build is already current / the user dismissed
  /// the badge / the probe failed.
  updateAvailable: string | null;
  onShowUpdate: () => void;
  onDismissUpdate: () => void;
  /// File-pane toggle. Hidden until a workspace is picked because the
  /// pane has nothing to show without one.
  filesVisible: boolean;
  onToggleFiles: () => void;
  onOpenSettings: () => void;
  onOpenStats: () => void;
  onOpenAbout: () => void;
}

const Titlebar: Component<Props> = (props) => {
  const label = () => {
    const path = props.workspace.path;
    if (!path) return "No workspace";
    const home = path.replace(/^\/Users\/[^/]+/, "~");
    if (home.length <= 36) return home;
    return `…${home.slice(-34)}`;
  };

  return (
    <header class="titlebar">
      <div class="titlebar-drag" data-tauri-drag-region />
      <div class="titlebar-content">
        <Show when={props.workspace.path}>
        <button
          type="button"
          class="sidebar-toggle"
          aria-label={props.sidebarVisible ? "Hide sidebar" : "Show sidebar"}
          aria-pressed={String(props.sidebarVisible)}
          title={props.sidebarVisible ? "Hide sidebar (⌘\\)" : "Show sidebar (⌘\\)"}
          onClick={props.onToggleSidebar}
        >
          <Icon name="sidebar" />
        </button>
        </Show>
        <button
          type="button"
          class="workspace-pill"
          data-empty={String(!props.workspace.path)}
          title={props.workspace.path ?? "Pick a workspace folder"}
          onClick={props.onPickWorkspace}
        >
          <Icon name="folder" />
          <span>{label()}</span>
        </button>
        <div class="titlebar-spacer">
          <Show when={props.workspace.stale}>
            <span class="titlebar-stale">
              Workspace folder not found
            </span>
          </Show>
        </div>
        <Show when={props.updateAvailable}>
          {(version) => (
            <span class="titlebar-update" role="group" aria-label="Update available">
              <button
                type="button"
                class="titlebar-update-btn"
                title={`aictl ${version()} is available — click to view in About`}
                onClick={props.onShowUpdate}
              >
                <span class="titlebar-update-dot" aria-hidden="true" />
                <span>Update {version()}</span>
              </button>
              <button
                type="button"
                class="titlebar-update-dismiss"
                aria-label="Dismiss update notice"
                title="Dismiss until next release"
                onClick={props.onDismissUpdate}
              >
                <Icon name="close" size={12} />
              </button>
            </span>
          )}
        </Show>
        <Show when={props.contextPct !== null}>
          <ContextMeter
            pct={props.contextPct ?? 0}
            tokens={props.contextTokens}
            onClick={props.onShowContextDetails}
          />
        </Show>
        <Show when={props.turnInFlight}>
          <button type="button" class="stop-button" onClick={props.onStop}>
            <Icon name="stop" />
            Stop
          </button>
        </Show>
        <button
          type="button"
          class="info-toggle"
          aria-label="About aictl"
          title="About aictl"
          onClick={props.onOpenAbout}
        >
          <Icon name="about" />
        </button>
        <button
          type="button"
          class="stats-toggle"
          aria-label="Open stats"
          title="Open stats"
          onClick={props.onOpenStats}
        >
          <Icon name="chart" />
        </button>
        <button
          type="button"
          class="settings-toggle"
          aria-label="Open settings"
          title="Open settings (⌘,)"
          onClick={props.onOpenSettings}
        >
          <Icon name="settings" />
        </button>
        <Show when={props.workspace.path}>
          <button
            type="button"
            class="files-toggle"
            aria-label={props.filesVisible ? "Hide files pane" : "Show files pane"}
            aria-pressed={String(props.filesVisible)}
            title={props.filesVisible ? "Hide files (⌘.)" : "Show files (⌘.)"}
            onClick={props.onToggleFiles}
          >
            <Icon name="files" />
          </button>
        </Show>
      </div>
    </header>
  );
};

const ContextMeter: Component<{
  pct: number;
  tokens: { input: number; limit: number } | null;
  onClick: () => void;
}> = (props) => {
  const tone = (): "ok" | "warn" | "danger" => {
    if (props.pct >= 80) return "danger";
    if (props.pct >= 50) return "warn";
    return "ok";
  };
  const tooltip = () => {
    const t = props.tokens;
    const suffix = "click for details";
    if (!t) return `Context usage: ${props.pct}% — ${suffix}`;
    return `Context usage: ${props.pct}% — ${t.input.toLocaleString()} / ${t.limit.toLocaleString()} tokens — ${suffix}`;
  };
  return (
    <button
      type="button"
      class="titlebar-context"
      title={tooltip()}
      aria-label="Show context details"
      onClick={props.onClick}
    >
      <span class="titlebar-context-label">Context</span>
      <div class="titlebar-context-bar">
        <div
          class="titlebar-context-fill"
          data-tone={tone()}
          style={{ width: `${Math.min(100, props.pct)}%` }}
        />
      </div>
      <span class="titlebar-context-value">{props.pct}%</span>
    </button>
  );
};

export default Titlebar;
