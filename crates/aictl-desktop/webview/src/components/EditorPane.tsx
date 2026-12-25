import type { Component } from "solid-js";
import {
  Match,
  Show,
  Switch,
  createEffect,
  createMemo,
  createSignal,
  onCleanup,
} from "solid-js";

import { ipc, type FileContents } from "../lib/ipc";
import { highlightCode, languageForPath } from "../lib/highlight";
import Icon from "./Icon";

interface Props {
  /// Workspace-relative file path the user picked from the tree. The
  /// pane re-loads whenever this changes.
  path: string;
  /// Filesystem-watcher pulse from App. Each bump prompts the editor to
  /// re-read its file: external edits propagate in, deletions close the
  /// pane.
  fsTick: number;
  onClose: () => void;
}

interface OpenFile {
  path: string;
  /// Last-saved contents — used to detect dirty state without storing
  /// the buffer on every keystroke.
  saved: string;
  size_bytes: number;
}

const EditorPane: Component<Props> = (props) => {
  const [open, setOpen] = createSignal<OpenFile | null>(null);
  const [buffer, setBuffer] = createSignal<string>("");
  const [openError, setOpenError] = createSignal<string | null>(null);
  const [saving, setSaving] = createSignal(false);
  const [saveStatus, setSaveStatus] = createSignal<string | null>(null);

  const dirty = () => {
    const cur = open();
    return cur !== null && buffer() !== cur.saved;
  };

  const load = async (rel: string) => {
    setOpenError(null);
    setSaveStatus(null);
    try {
      const result: FileContents = await ipc.workspaceReadFile(rel);
      setOpen({
        path: result.path,
        saved: result.contents,
        size_bytes: result.size_bytes,
      });
      setBuffer(result.contents);
    } catch (err) {
      setOpen(null);
      setBuffer("");
      setOpenError(`${err}`);
    }
  };

  /// Re-read the file in response to a fs-watcher pulse. Three outcomes:
  ///   * file is gone — close the pane (the user's tree row will vanish
  ///     too on the next FilePane refresh; keeping the editor open on a
  ///     dead path would be misleading)
  ///   * buffer was clean — silently sync to the new contents so an
  ///     external edit propagates in
  ///   * buffer was dirty — only update `saved` so the dirty dot remains
  ///     accurate; the user keeps their unsaved edits and can decide
  ///     whether to save over the new on-disk version
  const refresh = async () => {
    const cur = open();
    if (!cur) return;
    try {
      const result: FileContents = await ipc.workspaceReadFile(cur.path);
      const wasDirty = buffer() !== cur.saved;
      setOpen({
        path: result.path,
        saved: result.contents,
        size_bytes: result.size_bytes,
      });
      if (!wasDirty) {
        setBuffer(result.contents);
      }
    } catch {
      // The file is gone (or no longer readable as text). Close the
      // editor so the user isn't stranded on a stale buffer.
      props.onClose();
    }
  };

  const save = async () => {
    const cur = open();
    if (!cur || saving()) return;
    setSaving(true);
    setSaveStatus(null);
    try {
      const result = await ipc.workspaceWriteFile(cur.path, buffer());
      setOpen({
        path: result.path,
        saved: result.contents,
        size_bytes: result.size_bytes,
      });
      setSaveStatus("Saved");
      window.setTimeout(() => setSaveStatus(null), 1600);
    } catch (err) {
      setSaveStatus(`${err}`);
    } finally {
      setSaving(false);
    }
  };

  const revert = () => {
    const cur = open();
    if (!cur) return;
    setBuffer(cur.saved);
    setSaveStatus(null);
  };

  // Load whenever the path prop changes.
  createEffect(() => {
    const p = props.path;
    if (!p) return;
    void load(p);
  });

  // Refresh on every fs-watcher pulse after the initial load. We track
  // both the initial path tick and a separate fs tick so opening a new
  // file doesn't double-fire (the load above already covers that case).
  let lastFsTick = -1;
  createEffect(() => {
    const tick = props.fsTick;
    if (lastFsTick === -1) {
      lastFsTick = tick;
      return;
    }
    if (tick === lastFsTick) return;
    lastFsTick = tick;
    void refresh();
  });

  // Recompute the highlighted underlay only when the buffer or path
  // changes — both cheap-to-track signals — so a non-mutating render
  // (selection change, focus shift) doesn't burn CPU re-tokenizing the
  // entire file. The trailing newline keeps the pre at the same height
  // as the textarea when the file ends without one.
  const language = createMemo(() => languageForPath(props.path));
  const highlightedHtml = createMemo(() =>
    highlightCode(`${buffer()}\n`, language()),
  );

  let textareaRef: HTMLTextAreaElement | undefined;
  let preRef: HTMLPreElement | undefined;
  /// Mirror the textarea's scroll position onto the underlay. The two
  /// elements occupy the same rect; without this the highlighted layer
  /// would drift behind every time the user scrolls.
  const syncScroll = () => {
    if (!textareaRef || !preRef) return;
    preRef.scrollTop = textareaRef.scrollTop;
    preRef.scrollLeft = textareaRef.scrollLeft;
  };

  // ⌘S / Ctrl-S saves the active file. The textarea swallows keydown,
  // so we listen on the window for the shortcut.
  const onKey = (e: KeyboardEvent) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "s") {
      if (!open()) return;
      e.preventDefault();
      void save();
    }
  };
  window.addEventListener("keydown", onKey);
  onCleanup(() => window.removeEventListener("keydown", onKey));

  return (
    <aside class="editor-pane" aria-label="File editor">
      <header class="editor-pane-header">
        <span class="editor-pane-title" title={props.path}>
          {props.path}
          <Show when={dirty()}>
            <span class="file-pane-dot" aria-label="Unsaved changes">
              •
            </span>
          </Show>
        </span>
        <span class="editor-pane-meta">
          {saveStatus() ?? <Show when={open()}>{(f) => `${f().size_bytes} B`}</Show>}
        </span>
        <button
          type="button"
          class="editor-pane-icon"
          aria-label="Revert changes"
          title="Revert"
          onClick={revert}
          disabled={!dirty() || saving()}
        >
          <Icon name="revert" />
        </button>
        <button
          type="button"
          class="editor-pane-icon"
          aria-label={saving() ? "Saving" : "Save (⌘S)"}
          title={saving() ? "Saving…" : "Save (⌘S)"}
          onClick={save}
          disabled={!dirty() || saving()}
        >
          <Icon name="save" />
        </button>
        <button
          type="button"
          class="file-pane-close"
          aria-label="Close editor"
          title="Close editor"
          onClick={props.onClose}
        ><Icon name="close" /></button>
      </header>
      <Switch>
        <Match when={openError()}>
          <div class="file-pane-empty file-pane-empty-error">
            {openError()}
          </div>
        </Match>
        <Match when={open()}>
          <div class="file-pane-editor-wrap">
            <pre
              ref={preRef}
              class={`file-pane-editor-highlight hljs${
                language() ? ` language-${language()}` : ""
              }`}
              aria-hidden="true"
              innerHTML={highlightedHtml()}
            />
            <textarea
              ref={textareaRef}
              class="file-pane-editor-area"
              spellcheck={false}
              value={buffer()}
              onInput={(e) =>
                setBuffer((e.currentTarget as HTMLTextAreaElement).value)
              }
              onScroll={syncScroll}
            />
          </div>
        </Match>
        <Match when={true}>
          <div class="file-pane-empty">Loading…</div>
        </Match>
      </Switch>
    </aside>
  );
};

export default EditorPane;
