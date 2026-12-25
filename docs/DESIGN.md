# Design

One design language for the desktop app, the terminal app and the website. It is the one nodio, kayet, zora, horin and nox use, so the apps look like a family. Quiet, macOS-native, text first: neutral surfaces, hairlines, one accent, no decoration.

- App: [`tokens.css`](../crates/aictl-desktop/webview/src/styles/tokens.css) (palette, base elements), [`shell.css`](../crates/aictl-desktop/webview/src/styles/shell.css) (window, sidebar, chat, composer, menus), [`components.css`](../crates/aictl-desktop/webview/src/styles/components.css) (shared buttons, fields and dialogs first, then settings, files, editor, maps).
- Terminal: [`ui.rs`](../crates/aictl-cli/src/ui.rs) (header, tool lines, answers, usage line), `prompt_string` in [`repl.rs`](../crates/aictl-cli/src/repl.rs), [`menu.rs`](../crates/aictl-cli/src/commands/menu.rs).
- Website: [`style.css`](../website/style.css) (tokens and shared), [`docs.css`](../website/docs.css).

## Color

Components use tokens, never literal colors. Both themes are first class; the app and the site can also follow the system.

| Role | App token | Light | Dark |
| --- | --- | --- | --- |
| Content background | `--bg` | `#ffffff` | `#161618` |
| Window: title bar, sidebar | `--sidebar-bg` | `#f7f7f8` | `#1c1c1f` |
| Menus, dialogs, composer | `--elevated` | `#ffffff` | `#232326` |
| Text | `--fg` | `#1d1d1f` | `#ededef` |
| Secondary text | `--fg-soft` | `#55555a` | `#b4b4b9` |
| Labels, idle icons | `--fg-faint` | `#77777c` | `#8a8a8f` |
| Hairlines | `--border` | `#e6e6e8` | `#2a2a2e` |
| Accent | `--accent` | `#0891b2` | `#22d3ee` |
| Good / bad / attention | `--success` `--danger` `--warning` | `#15803d` `#dc2626` `#b45309` | `#4ade80` `#f87171` `#f5b94a` |

`--hover` (5% of the text color), `--pill` (8%) and the `*-soft` tints are mixed from these. The website's dark theme is one step darker (`#111214`, cards `#18191b`).

The accent means "on" or "link": active toggles, the focus ring, meters, links. It is not used for buttons or headings. A primary button is filled with the text color. A dialog has at most one.

## Type

- App: the system font at 13px, chat text at 14px. Weight 600 for titles, 500 for emphasis in chrome.
- Website: system font for text, JetBrains Mono for headings, navigation and code.
- In the app monospace is only for code: snippets, commands, keys, paths, tool calls, diffs, the editor.
- Sentence case. No uppercase labels and no letter-spacing.
- Section labels: 11px, 600, `--fg-faint`.

## Shape and depth

- Radius: 6px controls and rows, 8px cards and menus, 12px dialogs, the composer and the main pane.
- Hairline borders (1px solid). No dashed lines.
- Shadows only on what floats: `--shadow` for the composer, `--shadow-float` for menus and dialogs. Dialogs sit on `--scrim`.

## App layout

- The title bar is 52px, in the sidebar's color, with the traffic lights at (19, 29) (`tauri.conf.json`). Its controls start at 88px, on the same line. Keep the two values in step.
- The main pane is a card inset into the window: hairline on top and on the left, rounded top left corner, and the same on the right when the files pane is open.
- Sidebar rows are 28px and rounded: `--hover` under the pointer, `--pill` when active. A row's actions replace its secondary text on hover.
- Messages and the composer share one centered column. The user's messages are bubbles on the right, answers are plain text, tool calls are outlined cards.
- The title bar and both side panes are translucent: the macOS sidebar material under 45% of `--sidebar-bg` (`--chrome`). Everything you read in, the chat, the editor, menus and dialogs, stays opaque. It can be turned off in Settings, Appearance, and follows Reduce transparency.
- Side panes open and close only when the user says so, never because the window was resized. In a narrow window they give up width first, files before sidebar, and the chat keeps at least `CHAT_FLOOR`.
- The composer toolbar is a single row. It wraps only when the chat is narrower than `CHAT_COMPACT_WIDTH` in `App.tsx`.
- Rendered markdown stays compact: 8px between blocks.

## Controls

- Buttons are 28px high (24px inside tables), 13px text, outlined with `--border-strong`. Destructive ones have `--danger` text and a tinted hover.
- Icon buttons are 28px, borderless, `--fg-faint`; `--hover` and `--fg` under the pointer.
- Fields are 28px high with a 2px accent focus ring at 60%.
- Icons are 16px line drawings, 1.5px stroke, in `currentColor`. They live in [`Icon.tsx`](../crates/aictl-desktop/webview/src/components/Icon.tsx); add one there instead of inlining an SVG. Every icon-only button needs a `title` and an `aria-label`.
- State is never color alone: a toggle also says its state in the tooltip and in `aria-pressed`.

## Terminal

- The terminal's own 16 colors, so it follows the user's theme. Never a background color, and never white text: use the default color in bold.
- Cyan is the accent: the mascot, the `❯` prompt, the `›` selection, the current item, "on", inline code, commands to type. Dark grey is secondary text: labels, tool lines and their results, the usage line. Yellow, red and green are for attention, errors and success only.
- No boxes and no rules. A blank line separates parts. The header, the prompt, tool lines and the usage line start at the left edge; everything else is indented by two.
- The header has three lines. More appear only when there is something to say: an update, incognito, a named session, plugins, MCP servers.
- One usage line per turn, under the answer.
- The preview on the website shows this output exactly. The test `website_preview_matches_output` fails when they drift apart.

## Motion

80 to 160ms, ease-out, for color, opacity and small moves. `prefers-reduced-motion` turns transitions off.

The diagram on the landing page is the one longer animation: it draws itself once when it scrolls into view, then stays still, except for the small pulsing dot of the core and the pulsing shield of the security layer, the only things on the site that loop. Hovering a surface or a model lights up its route in a dimmed accent. The name of the core is rust orange (`--rust`, used only there) and the security layer's is the accent.

## Website

- The landing page says what aictl is, shows it, and lets you download it. Details belong in the docs.
- Text column up to 1080px, generous space between sections, no illustrations: the preview window is the picture, and the engine diagram is built from plain cards and hairlines.
- Works without JavaScript, except for the preview tabs, the diagram's drawing animation, the docs filter and the theme switch.
