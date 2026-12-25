import type { Component } from "solid-js";
import {
  For,
  Show,
  createEffect,
  createMemo,
  createSignal,
  onCleanup,
  onMount,
} from "solid-js";
import { Portal } from "solid-js/web";

import {
  ipc,
  type ActiveModel,
  type AgentRow,
  type ModelEntry,
  type SkillRow,
  type VoiceStatus,
} from "../lib/ipc";
import PingModal from "./PingModal";
import SecurityShield, {
  type ShieldCheck,
  type ShieldState,
} from "./SecurityShield";
import VoiceModal from "./VoiceModal";
import Icon from "./Icon";

interface Props {
  disabled: boolean;
  onSend: (text: string) => void | Promise<void>;
  autoAccept: boolean;
  onAutoAcceptChange: (next: boolean) => void;
  /// Mirror of `AICTL_TOOLS_ENABLED`. When `false` the composer hides
  /// the auto-accept dropdown — the agent runs chat-only so there are
  /// no tool calls to approve. Used as the gate for every per-subset
  /// composer icon (web, image, etc.).
  toolsEnabled: boolean;
  /// Tri-state used purely for the master tools icon's color:
  /// `"all"` = master on AND every built-in tool enabled (cyan),
  /// `"partial"` = master on AND some (but not all) tools disabled
  /// (yellow), `"none"` = master off OR every tool disabled (gray).
  toolsState: "all" | "partial" | "none";
  /// Master tools toggle. From the icon's perspective, "enabling"
  /// means turning the master switch on AND clearing the per-tool
  /// disabled list (the parent does that work). Disabling just flips
  /// the master switch off.
  onToolsEnabledChange: (next: boolean) => Promise<void>;
  /// Plugins master switch (cube icon) — mirrors
  /// `AICTL_PLUGINS_ENABLED`. Flipping it reloads the engine's plugin
  /// catalogue immediately so the change applies to the current
  /// session as well as future ones.
  pluginsEnabled: boolean;
  onPluginsEnabledChange: (next: boolean) => Promise<void>;
  /// MCP master switch (server-rack icon) — mirrors
  /// `AICTL_MCP_ENABLED`. Same real-time reload semantics as the
  /// plugins toggle, but covers external MCP servers (stdio + remote)
  /// instead of locally-installed plugin tools.
  mcpEnabled: boolean;
  onMcpEnabledChange: (next: boolean) => Promise<void>;
  /// Set by the parent when /retry surfaces the previous prompt — the
  /// composer fills its textarea with the value and immediately calls
  /// `onPrefillConsumed` so the same prefill isn't reapplied on every
  /// re-render.
  prefill: string | null;
  onPrefillConsumed: () => void;
  /// Model picker state lives in `App` so the Settings overlay and the
  /// composer dropdown stay in sync — neither side owns the value.
  models: ModelEntry[];
  activeModel: ActiveModel;
  onChangeModel: (provider: string, model: string) => Promise<void>;
  /// Name of the skill currently pinned to every turn, or `null` when
  /// none is loaded. Owned by `App` so a window reload (which re-reads
  /// `skill_loaded` from the backend) survives without the picker
  /// re-fetching from disk.
  loadedSkill: string | null;
  onLoadedSkillChange: (next: string | null) => void;
  /// Same shape for the active agent. The engine keeps the body in a
  /// process-wide static; we only mirror the name for the icon's
  /// highlight state.
  loadedAgent: string | null;
  onLoadedAgentChange: (next: string | null) => void;
  /// Globe icon — tri-state switch for the four web tools
  /// (`search_web_fc`, `search_web_ddg`, `fetch_url`, `extract_website`).
  /// `"all"` = all four enabled (cyan), `"none"` = all four disabled
  /// (gray), `"partial"` = at least one enabled and at least one
  /// disabled (yellow). Toggling writes through to
  /// `AICTL_SECURITY_DISABLED_TOOLS` via the parent so the Settings
  /// → Tools panel reflects the change without a restart.
  webState: "all" | "partial" | "none";
  onWebEnabledChange: (next: boolean) => Promise<void>;
  /// Picture icon — sibling toggle for the two image tools
  /// (`read_image`, `generate_image`). Same tri-state shape as
  /// `webState` (cyan = both enabled, yellow = exactly one disabled,
  /// gray = both disabled). Same `AICTL_SECURITY_DISABLED_TOOLS`
  /// plumbing as the web toggle.
  imageState: "all" | "partial" | "none";
  onImageEnabledChange: (next: boolean) => Promise<void>;
  /// Pin icon — sibling toggle for the two location tools
  /// (`fetch_geolocation`, `view_map`). Same tri-state shape and
  /// `AICTL_SECURITY_DISABLED_TOOLS` plumbing as web/image. Sits to
  /// the left of the globe in the toolbar.
  locationState: "all" | "partial" | "none";
  onLocationEnabledChange: (next: boolean) => Promise<void>;
  /// Memory icon — flips `AICTL_MEMORY_ENABLED`. When off the engine
  /// stops loading saved facts into the system prompt and the
  /// `save_memory` tool refuses to write. Settings → Memory exposes
  /// the same switch.
  memoryEnabled: boolean;
  onMemoryEnabledChange: (next: boolean) => Promise<void>;
  /// Coding-agent icon — flips `AICTL_CODING_AGENT`. When on the
  /// engine swaps the general-purpose system prompt for the
  /// coding-specialist prompt + five-phase workflow. Same two-state
  /// shape as the memory icon; mirrors Settings → Coding Agent.
  codingAgentEnabled: boolean;
  onCodingAgentEnabledChange: (next: boolean) => Promise<void>;
  /// Aggregated posture for the shield icon. `App` reads the relevant
  /// config keys + keyring presence and pushes the result down here so
  /// every other composer toggle keeps its single-source-of-truth shape.
  securityState: ShieldState;
  securityChecks: ShieldCheck[];
  /// Open Settings on the Security tab — used by the shield modal's
  /// "Open Settings" button. App owns the overlay state so the button
  /// just delegates upwards.
  onOpenSecuritySettings: () => void;
}

const PROVIDER_LABELS: Record<string, string> = {
  anthropic: "Anthropic",
  openai: "OpenAI",
  gemini: "Gemini",
  grok: "Grok",
  mistral: "Mistral",
  deepseek: "DeepSeek",
  kimi: "Kimi",
  zai: "Z.ai",
  ollama: "Ollama",
  gguf: "Native GGUF",
  mlx: "Native MLX",
  apple: "Apple Intelligence",
  "aictl-server": "AICTL (self-hosted)",
};

interface Group {
  provider: string;
  label: string;
  models: string[];
}

const groupModels = (entries: ModelEntry[]): Group[] => {
  const order: string[] = [];
  const buckets = new Map<string, string[]>();
  for (const e of entries) {
    if (!buckets.has(e.provider)) {
      buckets.set(e.provider, []);
      order.push(e.provider);
    }
    buckets.get(e.provider)!.push(e.model);
  }
  return order.map((provider) => ({
    provider,
    label: PROVIDER_LABELS[provider] ?? provider,
    models: buckets.get(provider)!,
  }));
};

const Composer: Component<Props> = (props) => {
  const [text, setText] = createSignal("");
  const [pickerError, setPickerError] = createSignal<string | null>(null);
  // Voice-to-text modal — populated lazily on first mic-button click so
  // the desktop doesn't pay the `voice_status` IPC cost at startup.
  const [voiceOpen, setVoiceOpen] = createSignal(false);
  const [voiceStatus, setVoiceStatus] = createSignal<VoiceStatus | null>(null);
  const [voiceError, setVoiceError] = createSignal<string | null>(null);
  let voiceErrorTimer: number | undefined;
  let textareaRef: HTMLTextAreaElement | undefined;

  const flashVoiceError = (msg: string) => {
    if (voiceErrorTimer !== undefined) {
      window.clearTimeout(voiceErrorTimer);
    }
    setVoiceError(msg);
    voiceErrorTimer = window.setTimeout(() => setVoiceError(null), 2400);
  };

  const openVoiceModal = async () => {
    if (props.disabled) return;
    try {
      const status = await ipc.voiceStatus();
      setVoiceStatus(status);
      if (!status.available) {
        flashVoiceError(
          "voice support is not compiled into this build (rebuild with --features voice)",
        );
        return;
      }
      setVoiceOpen(true);
    } catch (err) {
      flashVoiceError(`voice unavailable: ${err}`);
    }
  };

  const onVoiceAccept = (transcribed: string) => {
    setVoiceOpen(false);
    const cleaned = transcribed.trim();
    if (!cleaned) {
      flashVoiceError("nothing transcribed — try again");
      return;
    }
    const current = text();
    const next =
      current.length === 0
        ? cleaned
        : current.endsWith(" ") || current.endsWith("\n")
          ? current + cleaned
          : `${current} ${cleaned}`;
    setText(next);
    // Hand focus back so the user can keep typing or hit ↵ to send.
    queueMicrotask(() => textareaRef?.focus());
  };

  const onVoiceCancel = () => {
    setVoiceOpen(false);
    queueMicrotask(() => textareaRef?.focus());
  };
  // Transient flash next to the auto-accept toggle. Cleared after a
  // short delay so the message doesn't linger past its useful life.
  const [autoFlash, setAutoFlash] = createSignal<string | null>(null);
  let autoFlashTimer: number | undefined;

  // Skill picker — opens a dropdown of available skills next to the
  // bolt icon. The list is fetched lazily when the menu opens and
  // refreshed every open so newly-authored skills show up without a
  // restart.
  const [skillMenuOpen, setSkillMenuOpen] = createSignal(false);
  const [skillList, setSkillList] = createSignal<SkillRow[]>([]);
  const [skillError, setSkillError] = createSignal<string | null>(null);
  const [skillFlash, setSkillFlash] = createSignal<string | null>(null);
  let skillFlashTimer: number | undefined;
  let skillButtonRef: HTMLButtonElement | undefined;
  let skillMenuRef: HTMLDivElement | undefined;

  const flashSkill = (msg: string) => {
    if (skillFlashTimer !== undefined) {
      window.clearTimeout(skillFlashTimer);
    }
    setSkillFlash(msg);
    skillFlashTimer = window.setTimeout(() => setSkillFlash(null), 1800);
  };

  const refreshSkills = async () => {
    try {
      const rows = await ipc.skillsList();
      setSkillList(rows);
      setSkillError(null);
    } catch (err) {
      setSkillError(`${err}`);
    }
  };

  const openSkillMenu = () => {
    setSkillMenuOpen(true);
    void refreshSkills();
  };

  const closeSkillMenu = () => setSkillMenuOpen(false);

  const toggleSkillMenu = () => {
    if (props.disabled) return;
    if (skillMenuOpen()) {
      closeSkillMenu();
    } else {
      openSkillMenu();
    }
  };

  const selectSkill = async (name: string) => {
    closeSkillMenu();
    if (props.loadedSkill === name) {
      // Re-clicking the active skill unloads it so the icon doubles as
      // the deselect affordance — no separate "clear" entry needed.
      await unloadSkill();
      return;
    }
    try {
      await ipc.skillLoad(name);
      props.onLoadedSkillChange(name);
      flashSkill(`skill "${name}" loaded`);
    } catch (err) {
      flashSkill(`failed to load skill: ${err}`);
    }
  };

  const unloadSkill = async () => {
    const previous = props.loadedSkill;
    try {
      await ipc.skillUnload();
      props.onLoadedSkillChange(null);
      if (previous) {
        flashSkill(`skill "${previous}" unloaded`);
      } else {
        flashSkill("skill unloaded");
      }
    } catch (err) {
      flashSkill(`failed to unload skill: ${err}`);
    }
  };

  // Model picker — custom dropdown so we can cap height + width. Native
  // <select> popups ignore CSS, so on machines with many providers the
  // option list expanded to fill the screen.
  const [modelMenuOpen, setModelMenuOpen] = createSignal(false);
  const [modelQuery, setModelQuery] = createSignal("");
  let modelButtonRef: HTMLButtonElement | undefined;
  let modelMenuRef: HTMLDivElement | undefined;
  let modelSearchRef: HTMLInputElement | undefined;

  const openModelMenu = () => {
    setPickerError(null);
    setModelQuery("");
    setModelMenuOpen(true);
    // Defer focus so the input exists in the DOM by the time we reach
    // for it — Solid renders the menu in the same tick the signal flips.
    queueMicrotask(() => modelSearchRef?.focus());
  };
  const closeModelMenu = () => setModelMenuOpen(false);
  const toggleModelMenu = () => {
    if (props.disabled) return;
    if (modelMenuOpen()) closeModelMenu();
    else openModelMenu();
  };


  // Agent picker — same UX as the skill picker. Stored separately so a
  // user can have one of each loaded simultaneously.
  const [agentMenuOpen, setAgentMenuOpen] = createSignal(false);
  const [agentList, setAgentList] = createSignal<AgentRow[]>([]);
  const [agentError, setAgentError] = createSignal<string | null>(null);
  const [agentFlash, setAgentFlash] = createSignal<string | null>(null);
  let agentFlashTimer: number | undefined;
  let agentButtonRef: HTMLButtonElement | undefined;
  let agentMenuRef: HTMLDivElement | undefined;

  const flashAgent = (msg: string) => {
    if (agentFlashTimer !== undefined) {
      window.clearTimeout(agentFlashTimer);
    }
    setAgentFlash(msg);
    agentFlashTimer = window.setTimeout(() => setAgentFlash(null), 1800);
  };

  const refreshAgents = async () => {
    try {
      const rows = await ipc.agentsList();
      setAgentList(rows);
      setAgentError(null);
    } catch (err) {
      setAgentError(`${err}`);
    }
  };

  const openAgentMenu = () => {
    setAgentMenuOpen(true);
    void refreshAgents();
  };

  const closeAgentMenu = () => setAgentMenuOpen(false);

  const toggleAgentMenu = () => {
    if (props.disabled) return;
    if (agentMenuOpen()) {
      closeAgentMenu();
    } else {
      openAgentMenu();
    }
  };

  const selectAgent = async (name: string) => {
    closeAgentMenu();
    if (props.loadedAgent === name) {
      await unloadAgent();
      return;
    }
    try {
      await ipc.agentLoad(name);
      props.onLoadedAgentChange(name);
      flashAgent(`agent "${name}" loaded`);
    } catch (err) {
      flashAgent(`failed to load agent: ${err}`);
    }
  };

  const unloadAgent = async () => {
    const previous = props.loadedAgent;
    try {
      await ipc.agentUnload();
      props.onLoadedAgentChange(null);
      if (previous) {
        flashAgent(`agent "${previous}" unloaded`);
      } else {
        flashAgent("agent unloaded");
      }
    } catch (err) {
      flashAgent(`failed to unload agent: ${err}`);
    }
  };

  // Outside-click + Esc dismissal for every popover anchored to the
  // composer toolbar (model / skill / agent).
  const onDocPointer = (e: MouseEvent) => {
    const target = e.target;
    if (!(target instanceof Node)) return;
    if (modelMenuOpen()) {
      const insideModel =
        modelMenuRef?.contains(target) || modelButtonRef?.contains(target);
      if (!insideModel) closeModelMenu();
    }
    if (skillMenuOpen()) {
      const insideSkill =
        skillMenuRef?.contains(target) || skillButtonRef?.contains(target);
      if (!insideSkill) closeSkillMenu();
    }
    if (agentMenuOpen()) {
      const insideAgent =
        agentMenuRef?.contains(target) || agentButtonRef?.contains(target);
      if (!insideAgent) closeAgentMenu();
    }
  };
  const onDocKey = (e: KeyboardEvent) => {
    // ⌘⇧M — open the voice transcription modal. Same modifier shape as
    // the rest of the app's global shortcuts (⌘\, ⌘., ⌘,) and matches
    // the mic-mute mnemonic used by Slack / Discord. Suppressed while
    // the modal is already open (it owns its own keymap then).
    const isMicShortcut =
      (e.metaKey || e.ctrlKey) &&
      e.shiftKey &&
      (e.key === "m" || e.key === "M");
    if (isMicShortcut) {
      if (props.disabled || voiceOpen()) return;
      e.preventDefault();
      e.stopPropagation();
      void openVoiceModal();
      return;
    }
    if (e.key !== "Escape") return;
    if (modelMenuOpen()) {
      e.preventDefault();
      closeModelMenu();
    }
    if (skillMenuOpen()) {
      e.preventDefault();
      closeSkillMenu();
    }
    if (agentMenuOpen()) {
      e.preventDefault();
      closeAgentMenu();
    }
  };
  document.addEventListener("mousedown", onDocPointer);
  document.addEventListener("keydown", onDocKey);
  onCleanup(() => {
    document.removeEventListener("mousedown", onDocPointer);
    document.removeEventListener("keydown", onDocKey);
    if (skillFlashTimer !== undefined) {
      window.clearTimeout(skillFlashTimer);
    }
    if (agentFlashTimer !== undefined) {
      window.clearTimeout(agentFlashTimer);
    }
    if (webFlashTimer !== undefined) {
      window.clearTimeout(webFlashTimer);
    }
    if (imageFlashTimer !== undefined) {
      window.clearTimeout(imageFlashTimer);
    }
    if (toolsFlashTimer !== undefined) {
      window.clearTimeout(toolsFlashTimer);
    }
    if (pluginsFlashTimer !== undefined) {
      window.clearTimeout(pluginsFlashTimer);
    }
    if (mcpFlashTimer !== undefined) {
      window.clearTimeout(mcpFlashTimer);
    }
    if (voiceErrorTimer !== undefined) {
      window.clearTimeout(voiceErrorTimer);
    }
  });

  // MCP toggle (server-rack icon) — flips AICTL_MCP_ENABLED via the
  // parent and reloads the engine's catalogue so spawned children stop
  // (or start) without an app restart.
  const [mcpFlash, setMcpFlash] = createSignal<string | null>(null);
  let mcpFlashTimer: number | undefined;
  const toggleMcp = async () => {
    if (props.disabled) return;
    const next = !props.mcpEnabled;
    try {
      await props.onMcpEnabledChange(next);
      if (mcpFlashTimer !== undefined) {
        window.clearTimeout(mcpFlashTimer);
      }
      setMcpFlash(next ? "MCP servers enabled" : "MCP servers disabled");
      mcpFlashTimer = window.setTimeout(() => setMcpFlash(null), 1800);
    } catch (err) {
      if (mcpFlashTimer !== undefined) {
        window.clearTimeout(mcpFlashTimer);
      }
      setMcpFlash(`failed to toggle MCP: ${err}`);
      mcpFlashTimer = window.setTimeout(() => setMcpFlash(null), 1800);
    }
  };

  // Plugins toggle (cube icon) — flips AICTL_PLUGINS_ENABLED via the
  // parent, which also reloads the engine's plugin catalogue so the
  // change applies in real time. Same flash pattern as the siblings.
  const [pluginsFlash, setPluginsFlash] = createSignal<string | null>(null);
  let pluginsFlashTimer: number | undefined;
  const togglePlugins = async () => {
    if (props.disabled) return;
    const next = !props.pluginsEnabled;
    try {
      await props.onPluginsEnabledChange(next);
      if (pluginsFlashTimer !== undefined) {
        window.clearTimeout(pluginsFlashTimer);
      }
      setPluginsFlash(next ? "plugins enabled" : "plugins disabled");
      pluginsFlashTimer = window.setTimeout(() => setPluginsFlash(null), 1800);
    } catch (err) {
      if (pluginsFlashTimer !== undefined) {
        window.clearTimeout(pluginsFlashTimer);
      }
      setPluginsFlash(`failed to toggle plugins: ${err}`);
      pluginsFlashTimer = window.setTimeout(() => setPluginsFlash(null), 1800);
    }
  };

  // Master tools toggle — three states identical to the globe icon:
  //   * "all"     → cyan,   click disables master            → "none"
  //   * "partial" → yellow, click enables every tool         → "all"
  //   * "none"    → gray,   click enables every tool         → "all"
  // The parent's `onToolsEnabledChange(true)` handler clears the
  // per-tool disabled list when invoked, so yellow / gray click means
  // "everything back on" — same convention as the web globe.
  const [toolsFlash, setToolsFlash] = createSignal<string | null>(null);
  let toolsFlashTimer: number | undefined;
  const toggleTools = async () => {
    if (props.disabled) return;
    const next = props.toolsState !== "all";
    try {
      await props.onToolsEnabledChange(next);
      if (toolsFlashTimer !== undefined) {
        window.clearTimeout(toolsFlashTimer);
      }
      setToolsFlash(next ? "tools enabled" : "tools disabled");
      toolsFlashTimer = window.setTimeout(() => setToolsFlash(null), 1800);
    } catch (err) {
      if (toolsFlashTimer !== undefined) {
        window.clearTimeout(toolsFlashTimer);
      }
      setToolsFlash(`failed to toggle tools: ${err}`);
      toolsFlashTimer = window.setTimeout(() => setToolsFlash(null), 1800);
    }
  };

  // Globe toggle — three states:
  //   * "all"     → cyan,   click disables everything → "none"
  //   * "partial" → yellow, click enables everything  → "all"
  //   * "none"    → gray,   click enables everything  → "all"
  // So the semantics is: when fully enabled, click disables; otherwise click enables.
  // Same toast pattern as the auto-accept button so feedback feels consistent.
  const [webFlash, setWebFlash] = createSignal<string | null>(null);
  let webFlashTimer: number | undefined;
  const toggleWeb = async () => {
    if (props.disabled || !props.toolsEnabled) return;
    const next = props.webState !== "all";
    try {
      await props.onWebEnabledChange(next);
      if (webFlashTimer !== undefined) {
        window.clearTimeout(webFlashTimer);
      }
      setWebFlash(next ? "web tools enabled" : "web tools disabled");
      webFlashTimer = window.setTimeout(() => setWebFlash(null), 1800);
    } catch (err) {
      if (webFlashTimer !== undefined) {
        window.clearTimeout(webFlashTimer);
      }
      setWebFlash(`failed to toggle web tools: ${err}`);
      webFlashTimer = window.setTimeout(() => setWebFlash(null), 1800);
    }
  };

  // Memory toggle — flips AICTL_MEMORY_ENABLED through the parent. Same
  // toast pattern as the web/image toggles. Independent of the master
  // tools switch since memory is a prompt-side feature, not a tool gate.
  const [memoryFlash, setMemoryFlash] = createSignal<string | null>(null);
  let memoryFlashTimer: number | undefined;
  const toggleMemory = async () => {
    if (props.disabled) return;
    const next = !props.memoryEnabled;
    try {
      await props.onMemoryEnabledChange(next);
      if (memoryFlashTimer !== undefined) {
        window.clearTimeout(memoryFlashTimer);
      }
      setMemoryFlash(next ? "memory enabled" : "memory disabled");
      memoryFlashTimer = window.setTimeout(() => setMemoryFlash(null), 1800);
    } catch (err) {
      if (memoryFlashTimer !== undefined) {
        window.clearTimeout(memoryFlashTimer);
      }
      setMemoryFlash(`failed to toggle memory: ${err}`);
      memoryFlashTimer = window.setTimeout(() => setMemoryFlash(null), 1800);
    }
  };

  // Coding-agent toggle — same shape as the memory toggle.
  const [codingAgentFlash, setCodingAgentFlash] =
    createSignal<string | null>(null);
  let codingAgentFlashTimer: number | undefined;
  const toggleCodingAgent = async () => {
    if (props.disabled) return;
    const next = !props.codingAgentEnabled;
    try {
      await props.onCodingAgentEnabledChange(next);
      if (codingAgentFlashTimer !== undefined) {
        window.clearTimeout(codingAgentFlashTimer);
      }
      setCodingAgentFlash(
        next ? "coding agent enabled" : "coding agent disabled",
      );
      codingAgentFlashTimer = window.setTimeout(
        () => setCodingAgentFlash(null),
        1800,
      );
    } catch (err) {
      if (codingAgentFlashTimer !== undefined) {
        window.clearTimeout(codingAgentFlashTimer);
      }
      setCodingAgentFlash(`failed to toggle coding agent: ${err}`);
      codingAgentFlashTimer = window.setTimeout(
        () => setCodingAgentFlash(null),
        1800,
      );
    }
  };

  // Picture toggle — same tri-state shape as the globe (cyan / yellow /
  // gray) over `read_image` and `generate_image`. Click semantic: when
  // both enabled (cyan), click disables both → gray; otherwise click
  // enables both → cyan.
  const [imageFlash, setImageFlash] = createSignal<string | null>(null);
  let imageFlashTimer: number | undefined;
  const toggleImage = async () => {
    if (props.disabled || !props.toolsEnabled) return;
    const next = props.imageState !== "all";
    try {
      await props.onImageEnabledChange(next);
      if (imageFlashTimer !== undefined) {
        window.clearTimeout(imageFlashTimer);
      }
      setImageFlash(next ? "image tools enabled" : "image tools disabled");
      imageFlashTimer = window.setTimeout(() => setImageFlash(null), 1800);
    } catch (err) {
      if (imageFlashTimer !== undefined) {
        window.clearTimeout(imageFlashTimer);
      }
      setImageFlash(`failed to toggle image tools: ${err}`);
      imageFlashTimer = window.setTimeout(() => setImageFlash(null), 1800);
    }
  };

  // Location toggle — same tri-state shape as the globe over
  // `fetch_geolocation` and `view_map`. Click "all" disables both;
  // click "partial"/"none" re-enables both.
  const [locationFlash, setLocationFlash] = createSignal<string | null>(null);
  let locationFlashTimer: number | undefined;
  const toggleLocation = async () => {
    if (props.disabled || !props.toolsEnabled) return;
    const next = props.locationState !== "all";
    try {
      await props.onLocationEnabledChange(next);
      if (locationFlashTimer !== undefined) {
        window.clearTimeout(locationFlashTimer);
      }
      setLocationFlash(
        next ? "location tools enabled" : "location tools disabled",
      );
      locationFlashTimer = window.setTimeout(
        () => setLocationFlash(null),
        1800,
      );
    } catch (err) {
      if (locationFlashTimer !== undefined) {
        window.clearTimeout(locationFlashTimer);
      }
      setLocationFlash(`failed to toggle location tools: ${err}`);
      locationFlashTimer = window.setTimeout(
        () => setLocationFlash(null),
        1800,
      );
    }
  };

  const toggleAutoAccept = () => {
    if (props.disabled || !props.toolsEnabled) return;
    const next = !props.autoAccept;
    props.onAutoAcceptChange(next);
    if (autoFlashTimer !== undefined) {
      window.clearTimeout(autoFlashTimer);
    }
    setAutoFlash(next ? "auto-accept enabled" : "human-in-the-loop");
    autoFlashTimer = window.setTimeout(() => setAutoFlash(null), 1800);
  };

  const groups = createMemo(() => groupModels(props.models));

  const filteredGroups = createMemo(() => {
    const q = modelQuery().trim().toLowerCase();
    if (!q) return groups();
    return groups()
      .map((group) => ({
        ...group,
        models: group.models.filter(
          (m) =>
            m.toLowerCase().includes(q) ||
            group.label.toLowerCase().includes(q) ||
            group.provider.toLowerCase().includes(q),
        ),
      }))
      .filter((group) => group.models.length > 0);
  });

  createEffect(() => {
    const value = props.prefill;
    if (value !== null) {
      setText(value);
      props.onPrefillConsumed();
    }
  });

  const submit = async () => {
    if (props.disabled) return;
    const value = text().trim();
    if (!value) return;
    setText("");
    await props.onSend(value);
  };

  const onKeyDown = (e: KeyboardEvent) => {
    // ↩ sends, ⇧↩ falls through to the textarea and inserts a newline.
    // An ↩ that confirms an input method's candidate must not send. WebKit
    // reports that one with `isComposing` already false but keyCode 229.
    if (e.isComposing || e.keyCode === 229) return;
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      void submit();
    }
  };

  const selectModel = async (provider: string, model: string) => {
    closeModelMenu();
    setPickerError(null);
    try {
      await props.onChangeModel(provider, model);
    } catch (err) {
      setPickerError(`${err}`);
    }
  };

  // Drag-to-resize: the handle on top of the composer grows the panel
  // upward, and the chat message list (which sits as flex:1 above) gives
  // up the corresponding pixels. Stored as null until the user grabs the
  // handle so the default auto-sized layout still works on first paint.
  // Persisted across launches via `AICTL_DESKTOP_COMPOSER_HEIGHT` so the
  // user doesn't have to redo the gesture on every restart.
  const [composerHeight, setComposerHeight] = createSignal<number | null>(
    null,
  );
  let composerRef: HTMLDivElement | undefined;
  let dragStartY = 0;
  let dragStartHeight = 0;
  let lastDragHeight: number | null = null;

  // Hydrate the persisted height. Bad/out-of-range values are dropped so
  // a hand-edited config can't lock the user out of their chat.
  onMount(() => {
    void ipc
      .configValue("AICTL_DESKTOP_COMPOSER_HEIGHT")
      .then((raw) => {
        if (!raw) return;
        const n = Number.parseInt(raw, 10);
        if (!Number.isFinite(n)) return;
        const maxAllowed =
          typeof window !== "undefined"
            ? window.innerHeight * 0.85
            : Infinity;
        if (n >= 120 && n <= maxAllowed) setComposerHeight(n);
      })
      .catch(() => {});
  });

  const onResizeMove = (e: MouseEvent) => {
    const delta = dragStartY - e.clientY;
    const next = Math.max(
      120,
      Math.min(window.innerHeight * 0.85, dragStartHeight + delta),
    );
    setComposerHeight(next);
    lastDragHeight = next;
  };

  const onResizeUp = () => {
    document.removeEventListener("mousemove", onResizeMove);
    document.removeEventListener("mouseup", onResizeUp);
    document.body.style.userSelect = "";
    document.body.style.cursor = "";
    if (lastDragHeight !== null) {
      void ipc.configWrite(
        "AICTL_DESKTOP_COMPOSER_HEIGHT",
        String(Math.round(lastDragHeight)),
      );
    }
    lastDragHeight = null;
  };

  const onResizeDown = (e: MouseEvent) => {
    if (!composerRef) return;
    e.preventDefault();
    dragStartY = e.clientY;
    dragStartHeight = composerRef.getBoundingClientRect().height;
    document.addEventListener("mousemove", onResizeMove);
    document.addEventListener("mouseup", onResizeUp);
    // Suppress text selection / restore the right cursor for the
    // duration of the drag so the gesture feels like a window splitter
    // rather than a regular click on a label.
    document.body.style.userSelect = "none";
    document.body.style.cursor = "ns-resize";
  };

  const resetComposerHeight = () => {
    setComposerHeight(null);
    void ipc.configClear("AICTL_DESKTOP_COMPOSER_HEIGHT");
  };

  onCleanup(() => {
    document.removeEventListener("mousemove", onResizeMove);
    document.removeEventListener("mouseup", onResizeUp);
  });

  return (
    <div
      class="composer"
      ref={(el) => (composerRef = el)}
      style={
        composerHeight() !== null ? { height: `${composerHeight()}px` } : {}
      }
    >
      <div
        class="composer-resize-handle"
        role="separator"
        aria-orientation="horizontal"
        aria-label="Resize composer height"
        title="Drag to resize"
        onMouseDown={onResizeDown}
        onDblClick={resetComposerHeight}
      />
      <textarea
        ref={(el) => (textareaRef = el)}
        placeholder={
          props.disabled ? "Waiting for the answer…" : "Type a message"
        }
        value={text()}
        disabled={props.disabled}
        onInput={(e) => setText(e.currentTarget.value)}
        onKeyDown={onKeyDown}
      />
      <div class="composer-toolbar">
        <span class="model-picker-anchor">
          <button
            type="button"
            class="model-picker"
            ref={(el) => (modelButtonRef = el)}
            disabled={props.disabled}
            aria-haspopup="menu"
            aria-expanded={modelMenuOpen() ? "true" : "false"}
            title={pickerError() ?? "Switch active model"}
            onClick={toggleModelMenu}
          >
            <span class="model-picker-label">
              {props.activeModel.model ?? "Select model"}
            </span>
            <Icon name="chevron" size={12} />
          </button>
          <Show when={modelMenuOpen()}>
            <div
              class="skill-menu model-menu"
              role="menu"
              ref={(el) => (modelMenuRef = el)}
            >
              <div class="model-menu-search">
                <input
                  type="text"
                  class="model-menu-search-input"
                  placeholder="Search models"
                  value={modelQuery()}
                  ref={(el) => (modelSearchRef = el)}
                  onInput={(e) => setModelQuery(e.currentTarget.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Escape") {
                      e.preventDefault();
                      e.stopPropagation();
                      if (modelQuery()) {
                        setModelQuery("");
                      } else {
                        closeModelMenu();
                      }
                    }
                  }}
                />
              </div>
              <div class="model-menu-body">
                <Show when={pickerError()}>
                  <div class="skill-menu-error">{pickerError()}</div>
                </Show>
                <Show
                  when={filteredGroups().length > 0}
                  fallback={
                    <Show when={!pickerError()}>
                      <div class="skill-menu-empty">
                        {groups().length === 0
                          ? "No models available"
                          : "No matches"}
                      </div>
                    </Show>
                  }
                >
                  <For each={filteredGroups()}>
                    {(group) => (
                      <div class="model-menu-group">
                        <div class="model-menu-group-label">{group.label}</div>
                        <ul class="skill-menu-list">
                          <For each={group.models}>
                            {(model) => {
                              const active =
                                props.activeModel.provider === group.provider &&
                                props.activeModel.model === model;
                              return (
                                <li>
                                  <button
                                    type="button"
                                    class="skill-menu-item"
                                    role="menuitemradio"
                                    data-active={String(active)}
                                    aria-checked={active ? "true" : "false"}
                                    onClick={() =>
                                      void selectModel(group.provider, model)
                                    }
                                  >
                                    <span class="skill-menu-item-name">
                                      {model}
                                    </span>
                                  </button>
                                </li>
                              );
                            }}
                          </For>
                        </ul>
                      </div>
                    )}
                  </For>
                </Show>
              </div>
            </div>
          </Show>
        </span>
        <PingModal disabled={props.disabled} />
        <SecurityShield
          state={props.securityState}
          checks={props.securityChecks}
          disabled={props.disabled}
          onOpenSettings={props.onOpenSecuritySettings}
        />
        <span class="composer-icon-anchor">
        <button
          type="button"
          class="agent-icon"
          ref={(el) => (agentButtonRef = el)}
          data-active={String(props.loadedAgent !== null)}
          disabled={props.disabled}
          aria-haspopup="menu"
          aria-expanded={agentMenuOpen() ? "true" : "false"}
          aria-label={
            props.loadedAgent
              ? `Agent "${props.loadedAgent}" loaded — click to change or unload`
              : "Load an agent"
          }
          title={
            props.loadedAgent
              ? `agent "${props.loadedAgent}" loaded — click to change or unload`
              : "load an agent"
          }
          onClick={toggleAgentMenu}
        >
          <Icon name="agent" />
        </button>
        <Show when={agentMenuOpen()}>
          <div
            class="skill-menu agent-menu"
            role="menu"
            ref={(el) => (agentMenuRef = el)}
          >
            <div class="skill-menu-header">
              <span>Agents</span>
              <Show when={props.loadedAgent}>
                <button
                  type="button"
                  class="skill-menu-clear"
                  onClick={() => void unloadAgent()}
                >
                  unload
                </button>
              </Show>
            </div>
            <Show when={agentError()}>
              <div class="skill-menu-error">{agentError()}</div>
            </Show>
            <Show
              when={agentList().length > 0}
              fallback={
                <Show when={!agentError()}>
                  <div class="skill-menu-empty">No agents installed</div>
                </Show>
              }
            >
              <ul class="skill-menu-list">
                <For each={agentList()}>
                  {(a) => (
                    <li>
                      <button
                        type="button"
                        class="skill-menu-item"
                        role="menuitemradio"
                        data-active={String(props.loadedAgent === a.name)}
                        aria-checked={
                          props.loadedAgent === a.name ? "true" : "false"
                        }
                        onClick={() => void selectAgent(a.name)}
                      >
                        <span class="skill-menu-item-name">{a.name}</span>
                        <Show when={a.description}>
                          <span class="skill-menu-item-desc">
                            {a.description}
                          </span>
                        </Show>
                      </button>
                    </li>
                  )}
                </For>
              </ul>
            </Show>
          </div>
        </Show>
        </span>
        <Show when={agentFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <span class="composer-icon-anchor">
        <button
          type="button"
          class="skill-icon"
          ref={(el) => (skillButtonRef = el)}
          data-active={String(props.loadedSkill !== null)}
          disabled={props.disabled}
          aria-haspopup="menu"
          aria-expanded={skillMenuOpen() ? "true" : "false"}
          aria-label={
            props.loadedSkill
              ? `Skill "${props.loadedSkill}" loaded — click to change or unload`
              : "Load a skill"
          }
          title={
            props.loadedSkill
              ? `skill "${props.loadedSkill}" loaded — click to change or unload`
              : "load a skill"
          }
          onClick={toggleSkillMenu}
        >
          <Icon name="skill" />
        </button>
        <Show when={skillMenuOpen()}>
          <div
            class="skill-menu"
            role="menu"
            ref={(el) => (skillMenuRef = el)}
          >
            <div class="skill-menu-header">
              <span>Skills</span>
              <Show when={props.loadedSkill}>
                <button
                  type="button"
                  class="skill-menu-clear"
                  onClick={() => void unloadSkill()}
                >
                  unload
                </button>
              </Show>
            </div>
            <Show when={skillError()}>
              <div class="skill-menu-error">{skillError()}</div>
            </Show>
            <Show
              when={skillList().length > 0}
              fallback={
                <Show when={!skillError()}>
                  <div class="skill-menu-empty">No skills installed</div>
                </Show>
              }
            >
              <ul class="skill-menu-list">
                <For each={skillList()}>
                  {(s) => (
                    <li>
                      <button
                        type="button"
                        class="skill-menu-item"
                        role="menuitemradio"
                        data-active={String(props.loadedSkill === s.name)}
                        aria-checked={
                          props.loadedSkill === s.name ? "true" : "false"
                        }
                        onClick={() => void selectSkill(s.name)}
                      >
                        <span class="skill-menu-item-name">{s.name}</span>
                        <Show when={s.description}>
                          <span class="skill-menu-item-desc">
                            {s.description}
                          </span>
                        </Show>
                      </button>
                    </li>
                  )}
                </For>
              </ul>
            </Show>
          </div>
        </Show>
        </span>
        <Show when={skillFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="mcp-icon"
          data-active={String(props.mcpEnabled)}
          disabled={props.disabled}
          aria-pressed={props.mcpEnabled ? "true" : "false"}
          aria-label={
            props.mcpEnabled
              ? "MCP servers enabled (click to disable every Model Context Protocol server)"
              : "MCP servers disabled (click to re-enable)"
          }
          title={
            props.mcpEnabled
              ? "MCP servers enabled — click to disable"
              : "MCP servers disabled — click to enable"
          }
          onClick={() => void toggleMcp()}
        >
          <Icon name="mcp" />
        </button>
        <Show when={mcpFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="plugins-icon"
          data-active={String(props.pluginsEnabled)}
          disabled={props.disabled}
          aria-pressed={props.pluginsEnabled ? "true" : "false"}
          aria-label={
            props.pluginsEnabled
              ? "Plugins enabled (click to disable user plugin tools)"
              : "Plugins disabled (click to re-enable user plugin tools)"
          }
          title={
            props.pluginsEnabled
              ? "plugins enabled — click to disable"
              : "plugins disabled — click to enable"
          }
          onClick={() => void togglePlugins()}
        >
          <Icon name="plug" />
        </button>
        <Show when={pluginsFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="tools-icon"
          data-state={props.toolsState}
          disabled={props.disabled}
          aria-pressed={props.toolsState === "all" ? "true" : "false"}
          aria-label={
            props.toolsState === "all"
              ? "All tools enabled (click to disable every tool)"
              : props.toolsState === "none"
                ? "All tools disabled (click to enable every tool)"
                : "Some tools disabled (click to enable every tool)"
          }
          title={
            props.toolsState === "all"
              ? "all tools enabled — click to disable"
              : props.toolsState === "none"
                ? "all tools disabled — click to enable"
                : "some tools disabled — click to enable all"
          }
          onClick={() => void toggleTools()}
        >
          <Icon name="tools" />
        </button>
        <Show when={toolsFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="image-icon"
          data-state={props.imageState}
          disabled={props.disabled || !props.toolsEnabled}
          aria-pressed={props.imageState === "all" ? "true" : "false"}
          aria-label={
            props.imageState === "all"
              ? "Image tools enabled (click to disable read_image, generate_image)"
              : props.imageState === "none"
                ? "Image tools disabled (click to enable read_image, generate_image)"
                : "Some image tools disabled (click to enable read_image, generate_image)"
          }
          title={
            !props.toolsEnabled
              ? "tools master switch is off — enable it to use image tools"
              : props.imageState === "all"
                ? "all image tools enabled — click to disable"
                : props.imageState === "none"
                  ? "all image tools disabled — click to enable"
                  : "some image tools disabled — click to enable all"
          }
          onClick={() => void toggleImage()}
        >
          <Icon name="image" />
        </button>
        <Show when={imageFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="location-icon"
          data-state={props.locationState}
          disabled={props.disabled || !props.toolsEnabled}
          aria-pressed={props.locationState === "all" ? "true" : "false"}
          aria-label={
            props.locationState === "all"
              ? "All location tools enabled (click to disable fetch_geolocation, view_map)"
              : props.locationState === "none"
                ? "All location tools disabled (click to enable fetch_geolocation, view_map)"
                : "Some location tools disabled (click to enable all of fetch_geolocation, view_map)"
          }
          title={
            !props.toolsEnabled
              ? "tools master switch is off — enable it to use location tools"
              : props.locationState === "all"
                ? "all location tools enabled — click to disable"
                : props.locationState === "none"
                  ? "all location tools disabled — click to enable"
                  : "some location tools disabled — click to enable all"
          }
          onClick={() => void toggleLocation()}
        >
          <Icon name="pin" />
        </button>
        <Show when={locationFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="web-icon"
          data-state={props.webState}
          disabled={props.disabled || !props.toolsEnabled}
          aria-pressed={props.webState === "all" ? "true" : "false"}
          aria-label={
            props.webState === "all"
              ? "All web tools enabled (click to disable search_web_fc, search_web_ddg, fetch_url, extract_website)"
              : props.webState === "none"
                ? "All web tools disabled (click to enable search_web_fc, search_web_ddg, fetch_url, extract_website)"
                : "Some web tools disabled (click to enable all of search_web_fc, search_web_ddg, fetch_url, extract_website)"
          }
          title={
            !props.toolsEnabled
              ? "tools master switch is off — enable it to use web tools"
              : props.webState === "all"
                ? "all web tools enabled — click to disable"
                : props.webState === "none"
                  ? "all web tools disabled — click to enable"
                  : "some web tools disabled — click to enable all"
          }
          onClick={() => void toggleWeb()}
        >
          <Icon name="globe" />
        </button>
        <Show when={webFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="memory-icon"
          data-active={String(props.memoryEnabled)}
          disabled={props.disabled}
          aria-pressed={props.memoryEnabled ? "true" : "false"}
          aria-label={
            props.memoryEnabled
              ? "Memory enabled (click to disable long-term memory)"
              : "Memory disabled (click to enable long-term memory)"
          }
          title={
            props.memoryEnabled
              ? "memory enabled — click to disable"
              : "memory disabled — click to enable"
          }
          onClick={() => void toggleMemory()}
        >
          <Icon name="brain" />
        </button>
        <Show when={memoryFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="coding-agent-icon"
          data-active={String(props.codingAgentEnabled)}
          disabled={props.disabled}
          aria-pressed={props.codingAgentEnabled ? "true" : "false"}
          aria-label={
            props.codingAgentEnabled
              ? "Coding Agent enabled [experimental] (click to disable coding-agent mode)"
              : "Coding Agent disabled [experimental] (click to enable coding-agent mode)"
          }
          title={
            props.codingAgentEnabled
              ? "coding agent enabled [experimental] — click to disable"
              : "coding agent disabled [experimental] — click to enable"
          }
          onClick={() => void toggleCodingAgent()}
        >
          <Icon name="code" />
        </button>
        <Show when={codingAgentFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="auto-accept-icon"
          data-active={String(props.autoAccept)}
          disabled={props.disabled || !props.toolsEnabled}
          aria-pressed={props.autoAccept ? "true" : "false"}
          aria-label={
            props.autoAccept
              ? "Auto-accept tools (click to disable)"
              : "Human-in-the-loop (click to auto-accept)"
          }
          title={
            !props.toolsEnabled
              ? "tools master switch is off — enable it to use auto-accept"
              : props.autoAccept
                ? "auto-accept enabled — click for human-in-the-loop"
                : "human-in-the-loop — click to auto-accept tools"
          }
          onClick={toggleAutoAccept}
        >
          <Icon name="autoAccept" />
        </button>
        <Show when={autoFlash()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <button
          type="button"
          class="voice-icon"
          disabled={props.disabled}
          aria-label="Start voice transcription (Cmd+Shift+M)"
          title="voice → text (whisper, on-device) — ⌘⇧M"
          onClick={() => void openVoiceModal()}
        >
          <Icon name="mic" />
        </button>
        <button
          type="button"
          class="send-button"
          disabled={props.disabled}
          aria-label="Send message (Enter)"
          title="send message — ↵ (new line — ⇧↵)"
          onClick={submit}
        >
          <Icon name="arrowUp" />
        </button>
        <Show when={voiceError()}>
          {(msg) => (
            <Portal mount={document.body}>
              <div class="auto-accept-toast" role="status" aria-live="polite">
                <div class="panel">{msg()}</div>
              </div>
            </Portal>
          )}
        </Show>
        <Show when={voiceOpen() && voiceStatus()}>
          {(status) => (
            <VoiceModal
              modelLabel={status().model_label}
              modelPresent={status().model_present}
              onAccept={onVoiceAccept}
              onCancel={onVoiceCancel}
            />
          )}
        </Show>
      </div>
    </div>
  );
};

export default Composer;
