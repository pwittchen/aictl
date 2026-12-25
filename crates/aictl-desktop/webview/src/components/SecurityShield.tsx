import type { Component } from "solid-js";
import { For, Show, createSignal, onCleanup, onMount } from "solid-js";
import { Portal } from "solid-js/web";
import Icon from "./Icon";

export type ShieldState = "ok" | "warn" | "error";

export interface ShieldCheck {
  label: string;
  state: ShieldState;
  hint?: string;
}

interface Props {
  state: ShieldState;
  checks: ShieldCheck[];
  disabled: boolean;
  onOpenSettings: () => void;
}

const ShieldOk: Component = () => <Icon name="shield" />;

const ShieldAlert: Component = () => <Icon name="shieldAlert" />;

const CheckIcon: Component = () => <Icon name="check" />;

const XIcon: Component = () => <Icon name="close" />;

const STATE_LABELS: Record<ShieldState, string> = {
  ok: "Protected",
  warn: "Attention",
  error: "Unprotected",
};

const STATE_DESCRIPTIONS: Record<ShieldState, string> = {
  ok: "All security and redaction features are on, and every API key lives in the system keyring.",
  warn: "Security is on, but some defenses are disabled. Review the items below to harden your setup.",
  error: "Security policy is off. The CWD jail, shell allow-list, and tool denial are all bypassed.",
};

const SecurityShield: Component<Props> = (props) => {
  const [open, setOpen] = createSignal(false);

  // Capture-phase + stopImmediatePropagation so other window-level Esc
  // handlers (Sidebar/Composer/FilePane) don't fire alongside this one
  // while the popover is open.
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape" && open()) {
      e.preventDefault();
      e.stopImmediatePropagation();
      setOpen(false);
    }
  };
  onMount(() => {
    window.addEventListener("keydown", onKey, true);
    onCleanup(() => window.removeEventListener("keydown", onKey, true));
  });

  const onBackdrop = (e: MouseEvent) => {
    if (e.target === e.currentTarget) setOpen(false);
  };

  const renderShield = () =>
    props.state === "ok" ? <ShieldOk /> : <ShieldAlert />;

  return (
    <>
      <button
        type="button"
        class="security-icon"
        data-state={props.state}
        disabled={props.disabled}
        aria-label={`Security status: ${STATE_LABELS[props.state]} — click for details`}
        title={`security: ${STATE_LABELS[props.state].toLowerCase()} — click for details`}
        onClick={() => setOpen(true)}
      >
        {renderShield()}
      </button>
      <Show when={open()}>
        <Portal mount={document.body}>
          <div
            class="security-modal-overlay"
            role="dialog"
            aria-modal="true"
            onClick={onBackdrop}
          >
            <div class="security-modal-panel">
              <header class="security-modal-header">
                <h2>Security</h2>
                <button
                  type="button"
                  class="security-modal-close"
                  aria-label="Close security details"
                  title="Close (Esc)"
                  onClick={() => setOpen(false)}
                ><Icon name="close" /></button>
              </header>
              <div class="security-modal-body">
                <div class="security-modal-banner" data-state={props.state}>
                  <div class="security-modal-shield">{renderShield()}</div>
                  <div class="security-modal-banner-text">
                    <div class="security-modal-banner-title">
                      {STATE_LABELS[props.state]}
                    </div>
                    <p>{STATE_DESCRIPTIONS[props.state]}</p>
                  </div>
                </div>
                <ul class="security-modal-checks">
                  <For each={props.checks}>
                    {(c) => (
                      <li
                        class="security-modal-check"
                        data-state={c.state}
                      >
                        <span class="security-modal-check-icon">
                          {c.state === "error" ? <XIcon /> : <CheckIcon />}
                        </span>
                        <span class="security-modal-check-label">
                          {c.label}
                          <Show when={c.hint}>
                            <span class="security-modal-check-hint">
                              {c.hint}
                            </span>
                          </Show>
                        </span>
                      </li>
                    )}
                  </For>
                </ul>
              </div>
              <footer class="security-modal-footer">
                <button type="button" onClick={() => setOpen(false)}>
                  Close
                </button>
                <button
                  type="button"
                  class="security-modal-primary"
                  onClick={() => {
                    setOpen(false);
                    props.onOpenSettings();
                  }}
                >
                  Open Settings
                </button>
              </footer>
            </div>
          </div>
        </Portal>
      </Show>
    </>
  );
};

export default SecurityShield;
