import type { Component } from "solid-js";
import {
  For,
  Show,
  createEffect,
  createResource,
  createSignal,
  onCleanup,
  onMount,
} from "solid-js";

import { ipc, type ActiveSession, type SessionRow } from "../lib/ipc";
import ConfirmDelete from "./ConfirmDelete";
import Icon from "./Icon";

interface Props {
  activeSession: ActiveSession;
  /// Bumped by App.tsx whenever the transcript changes (turn ended,
  /// session deleted, etc.) so the resource refetches.
  refreshKey: number;
  onSelectSession: (id: string) => void | Promise<void>;
  onNewSession: () => void | Promise<void>;
  onNewIncognito: () => void | Promise<void>;
  onDeleteSession: (id: string) => void | Promise<void>;
  onClearAll: () => void | Promise<void>;
  onRenameSession: (id: string, name: string) => void | Promise<void>;
}

const fmtRelative = (secs: number): string => {
  if (!secs) return "";
  const ageSec = Math.max(0, Math.floor(Date.now() / 1000) - secs);
  if (ageSec < 60) return "just now";
  if (ageSec < 3600) return `${Math.floor(ageSec / 60)}m ago`;
  if (ageSec < 86400) return `${Math.floor(ageSec / 3600)}h ago`;
  if (ageSec < 86400 * 30) return `${Math.floor(ageSec / 86400)}d ago`;
  const dt = new Date(secs * 1000);
  return dt.toLocaleDateString();
};

const shortId = (id: string): string => id.slice(0, 8);

const Sidebar: Component<Props> = (props) => {
  const [sessions, { refetch }] = createResource(
    () => props.refreshKey,
    () => ipc.listSessions(),
  );
  const [filter, setFilter] = createSignal("");
  const [renamingId, setRenamingId] = createSignal<string | null>(null);
  const [renameValue, setRenameValue] = createSignal("");
  const [pendingDelete, setPendingDelete] = createSignal<string | null>(null);
  const [showClearAll, setShowClearAll] = createSignal(false);

  // The resource is keyed on `refreshKey`, but Solid only schedules a
  // fetch when the key actually changes. App.tsx may bump it to the same
  // value the resource already saw (e.g. after a turn that didn't
  // mutate the on-disk size yet) — refetch defensively after every prop
  // change to keep mtimes fresh.
  createEffect(() => {
    void props.refreshKey;
    refetch();
  });

  const filtered = (): SessionRow[] => {
    const q = filter().toLowerCase().trim();
    const all = sessions() ?? [];
    if (!q) return all;
    return all.filter(
      (s) =>
        s.id.toLowerCase().includes(q) ||
        (s.name?.toLowerCase().includes(q) ?? false),
    );
  };

  // Tracks whether the rename was cancelled via Esc, so the input's
  // blur handler doesn't race-submit the half-typed name right after
  // we've already set `renamingId` to null. Cleared every time a fresh
  // rename begins.
  let renameCancelled = false;

  const beginRename = (row: SessionRow) => {
    renameCancelled = false;
    setRenamingId(row.id);
    setRenameValue(row.name ?? "");
  };

  const cancelRename = () => {
    renameCancelled = true;
    setRenamingId(null);
  };

  const submitRename = async () => {
    if (renameCancelled) {
      renameCancelled = false;
      return;
    }
    const id = renamingId();
    const name = renameValue().trim();
    if (!id || !name) {
      setRenamingId(null);
      return;
    }
    await props.onRenameSession(id, name);
    setRenamingId(null);
  };

  // Window-level Esc handler so the user can cancel an in-flight rename
  // even after clicking somewhere outside the input — without this they
  // would be stranded with no obvious exit when the input lost focus
  // and the submit was a no-op (empty name).
  onMount(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      if (renamingId() === null) return;
      e.preventDefault();
      cancelRename();
    };
    window.addEventListener("keydown", onKey);
    onCleanup(() => window.removeEventListener("keydown", onKey));
  });

  return (
    <aside class="sidebar">
      <div class="sidebar-section sessions-section">
        <div class="sidebar-actions">
          <button
            type="button"
            class="sidebar-action"
            onClick={() => void props.onNewSession()}
          >
            <Icon name="plus" />
            New session
          </button>
          <button
            type="button"
            class="sidebar-action"
            data-active={String(props.activeSession.incognito)}
            title="Start an incognito session (not persisted)"
            onClick={() => void props.onNewIncognito()}
          >
            <Icon name="incognito" />
            Incognito
          </button>
        </div>

        <input
          class="sidebar-filter"
          type="text"
          placeholder="Filter sessions"
          aria-label="Filter sessions"
          value={filter()}
          onInput={(e) => setFilter(e.currentTarget.value)}
        />

        <Show when={props.activeSession.incognito}>
          <div class="sidebar-banner">
            This session is not saved.
          </div>
        </Show>

        <div class="sidebar-label">Sessions</div>
        <ul class="session-list">
          <For each={filtered()}>
            {(row) => {
              const isActive = () =>
                row.id === props.activeSession.id || row.active;
              return (
                <li
                  class="session-row"
                  data-active={String(isActive())}
                  onClick={() => {
                    if (renamingId() === row.id) return;
                    void props.onSelectSession(row.id);
                  }}
                >
                  <div class="session-meta">
                    <Show
                      when={renamingId() === row.id}
                      fallback={
                        <span class="session-name">
                          {row.name ?? `(${shortId(row.id)})`}
                        </span>
                      }
                    >
                      <input
                        class="session-rename"
                        type="text"
                        value={renameValue()}
                        autofocus
                        onClick={(e) => e.stopPropagation()}
                        onInput={(e) => setRenameValue(e.currentTarget.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") {
                            e.preventDefault();
                            void submitRename();
                          } else if (e.key === "Escape") {
                            e.preventDefault();
                            cancelRename();
                            // Drop focus so the trailing blur fires
                            // immediately, sees the cancelled flag, and
                            // exits without committing the half-typed
                            // name.
                            (e.currentTarget as HTMLInputElement).blur();
                          }
                        }}
                        onBlur={() => void submitRename()}
                      />
                    </Show>
                    <span class="session-when">
                      {fmtRelative(row.modified_secs)}
                    </span>
                  </div>
                  <Show when={renamingId() !== row.id}>
                    <div class="session-row-actions">
                      <button
                        type="button"
                        class="session-row-action"
                        aria-label="Rename session"
                        title="Rename"
                        onClick={(e) => {
                          e.stopPropagation();
                          beginRename(row);
                        }}
                      >
                        <Icon name="pencil" size={14} />
                      </button>
                      <button
                        type="button"
                        class="session-row-action danger"
                        aria-label="Delete session"
                        title="Delete session"
                        onClick={(e) => {
                          e.stopPropagation();
                          setPendingDelete(row.id);
                        }}
                      >
                        <Icon name="trash" size={14} />
                      </button>
                    </div>
                  </Show>
                </li>
              );
            }}
          </For>
          <Show when={(sessions() ?? []).length === 0}>
            <li class="session-empty">No sessions yet — start chatting.</li>
          </Show>
        </ul>

        <Show when={(sessions() ?? []).length > 0}>
          <button
            type="button"
            class="sidebar-clear"
            onClick={() => setShowClearAll(true)}
          >
            Clear all sessions…
          </button>
        </Show>
      </div>

      <Show when={showClearAll()}>
        {(() => {
          const count = (sessions() ?? []).length;
          return (
            <ConfirmDelete
              title="Clear all sessions"
              detail={`${count} session${count === 1 ? "" : "s"}`}
              note="Every session and its transcript will be removed."
              onCancel={() => setShowClearAll(false)}
              onConfirm={() => {
                setShowClearAll(false);
                void props.onClearAll();
              }}
            />
          );
        })()}
      </Show>

      <Show when={pendingDelete()}>
        {(id) => {
          const row = () =>
            (sessions() ?? []).find((s) => s.id === id());
          const label = () => {
            const r = row();
            if (!r) return id();
            return r.name ?? `(${shortId(r.id)})`;
          };
          return (
            <ConfirmDelete
              title="Delete session"
              detail={label()}
              note="The session and its transcript will be removed."
              onCancel={() => setPendingDelete(null)}
              onConfirm={() => {
                const target = id();
                setPendingDelete(null);
                void props.onDeleteSession(target);
              }}
            />
          );
        }}
      </Show>
    </aside>
  );
};

export default Sidebar;
