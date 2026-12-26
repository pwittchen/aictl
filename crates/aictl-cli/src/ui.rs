//! Terminal frontend implementations of [`aictl_core::ui::AgentUI`].
//!
//! The trait, [`ToolApproval`], [`ProgressHandle`], and the warning
//! sink machinery all live in the `aictl-core` crate. This module supplies
//! the two terminal flavours used by the CLI binary:
//!
//! * [`PlainUI`] — single-shot / piped / scriptable output; no colors,
//!   no spinner, no streaming framing beyond a `\r\n` translation that
//!   lets streamed answers coexist with the raw-mode Esc listener.
//! * [`InteractiveUI`] — REPL output: termimad-rendered markdown, a
//!   `crossterm` selector for tool confirmation, `indicatif` progress
//!   bars for downloads, and the raw-mode Esc cancel listener.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::io::Write;
use std::pin::Pin;
use std::sync::Mutex;
use std::time::Duration;

use crossterm::style::{Attribute, Color, Stylize};
use indicatif::{ProgressBar, ProgressStyle};

use aictl_core::llm::TokenUsage;
use aictl_core::tools::ToolCall;

// Re-export the core-side trait + types so legacy `crate::ui::AgentUI`
// / `crate::ui::ToolApproval` paths keep resolving in REPL and slash-
// command code without an import sweep.
pub use aictl_core::ui::{AgentUI, ProgressBackend, ProgressHandle, ToolApproval};

const PAD: &str = "  ";
const WELCOME_TEXT: &str = "/help for commands · ctrl+d to exit";
const MAX_RESULT_LINES: usize = 15;
const MAX_ANSWER_WIDTH: usize = 76;
const FALLBACK_WIDTH: u16 = 80;

// ── Helpers ──────────────────────────────────────────────────────────

fn term_width() -> usize {
    crossterm::terminal::size().map_or(FALLBACK_WIDTH, |(w, _)| w) as usize
}

fn max_content_width() -> usize {
    // "  │ " = 5 visible prefix chars
    term_width().saturating_sub(5)
}

fn truncate_line(line: &str, max: usize) -> String {
    if max < 2 {
        return String::new();
    }
    if line.chars().count() <= max {
        return line.to_string();
    }
    let truncated: String = line.chars().take(max - 1).collect();
    format!("{truncated}…")
}

fn first_input_line(input: &str) -> String {
    let first = input.lines().next().unwrap_or("");
    if input.contains('\n') {
        format!("{first} …")
    } else {
        first.to_string()
    }
}

/// Write `text` to `out`, translating every bare `\n` into `\r\n`. Used by the
/// streaming path because [`aictl_core::with_esc_cancel`] holds the terminal in
/// crossterm raw mode for the duration of the LLM call — in raw mode a lone
/// line-feed moves the cursor down but does not reset it to column 0, so
/// multi-line streamed output otherwise marches off to the right.
fn write_with_crlf<W: Write>(out: &mut W, text: &str) {
    if !text.contains('\n') {
        let _ = out.write_all(text.as_bytes());
        return;
    }
    let bytes = text.as_bytes();
    let mut last = 0usize;
    for (idx, b) in bytes.iter().enumerate() {
        if *b == b'\n' {
            let _ = out.write_all(&bytes[last..idx]);
            let _ = out.write_all(b"\r\n");
            last = idx + 1;
        }
    }
    if last < bytes.len() {
        let _ = out.write_all(&bytes[last..]);
    }
}

/// Token count for the usage line: `840`, `14.0k`, `1.2M`.
#[allow(clippy::cast_precision_loss)]
fn compact_count(n: u64) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..999_950 => format!("{:.1}k", n as f64 / 1_000.0),
        _ => format!("{:.1}M", n as f64 / 1_000_000.0),
    }
}

/// Model id without a trailing release date (`claude-haiku-4-5-20251001`).
fn short_model(model: &str) -> &str {
    match model.rsplit_once('-') {
        Some((name, date)) if date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => model,
    }
}

/// The line under an answer: model, work done, tokens, cost, time, context.
/// `elapsed` of zero means "not measured" and drops the time and context.
fn usage_line(
    usage: &TokenUsage,
    model: &str,
    llm_calls: u32,
    tool_calls: u32,
    elapsed: Duration,
    context_pct: u8,
) -> String {
    let mut parts = vec![short_model(model).to_string()];
    if llm_calls > 1 {
        parts.push(format!("{llm_calls} requests"));
    }
    match tool_calls {
        0 => {}
        1 => parts.push("1 tool".to_string()),
        n => parts.push(format!("{n} tools")),
    }
    parts.push(format!(
        "{}↑ {}↓",
        compact_count(usage.input_tokens),
        compact_count(usage.output_tokens)
    ));
    if usage.cache_read_input_tokens > 0 {
        parts.push(format!(
            "{} cached",
            compact_count(usage.cache_read_input_tokens)
        ));
    }
    if let Some(cost) = usage.estimate_cost(model) {
        parts.push(format!("${cost:.4}"));
    }
    if !elapsed.is_zero() {
        parts.push(format!("{:.1}s", elapsed.as_secs_f64()));
        parts.push(format!("ctx {context_pct}%"));
    }
    parts.join(" · ")
}

/// `── name input`, cut to `width` columns.
fn tool_line(tool_call: &ToolCall, auto: bool, width: usize) -> String {
    let suffix = if auto { " · auto" } else { "" };
    let text = format!("{} {}", tool_call.name, first_input_line(&tool_call.input));
    let budget = width.saturating_sub(3 + suffix.chars().count());
    format!("── {}{suffix}", truncate_line(text.trim_end(), budget))
}

/// Markdown styles for rendered answers: weight for structure, the accent for
/// inline code, no backgrounds so it reads on light and dark terminals.
fn markdown_skin() -> termimad::MadSkin {
    use termimad::{Alignment, CompoundStyle, StyledChar};

    let mut skin = termimad::MadSkin::default();
    for header in &mut skin.headers {
        header.compound_style = CompoundStyle::with_attr(Attribute::Bold);
        header.align = Alignment::Left;
    }
    skin.bold = CompoundStyle::with_attr(Attribute::Bold);
    skin.italic = CompoundStyle::with_attr(Attribute::Italic);
    skin.inline_code = CompoundStyle::with_fg(Color::Cyan);
    skin.code_block.compound_style = CompoundStyle::default();
    skin.table.compound_style = CompoundStyle::with_fg(Color::DarkGrey);
    skin.bullet = StyledChar::from_fg_char(Color::DarkGrey, '•');
    skin.quote_mark = StyledChar::from_fg_char(Color::DarkGrey, '▐');
    skin.horizontal_rule = StyledChar::from_fg_char(Color::DarkGrey, '─');
    skin
}

// ── Welcome header ───────────────────────────────────────────────────

/// One `·`-separated fact in the header, with the color it needs.
type Fact = (String, Color);

/// What the header says. Collected by [`WelcomeInfo::collect`], printed by
/// [`WelcomeInfo::lines`].
struct WelcomeInfo {
    provider: String,
    model: String,
    /// Always shown next to the mascot's body.
    facts: Vec<Fact>,
    /// Shown below, one per line, only when there is something to say.
    notices: Vec<Fact>,
}

/// Where the API keys are. Anything readable on disk needs attention.
fn keys_fact(backend: &str, locked: usize, plain: usize, both: usize) -> Fact {
    let on_disk = plain + both;
    if locked + on_disk == 0 {
        ("no keys yet".to_string(), Color::DarkGrey)
    } else if on_disk == 0 {
        (format!("keys in {backend}"), Color::DarkGrey)
    } else if locked == 0 {
        ("keys in plain text".to_string(), Color::Yellow)
    } else {
        (
            format!("{on_disk} of {} keys in plain text", locked + on_disk),
            Color::Yellow,
        )
    }
}

impl WelcomeInfo {
    fn collect(provider: &str, model: &str, version_info: &str) -> Self {
        let pol = aictl_core::security::policy();
        let mut facts: Vec<Fact> = Vec::new();

        if let Some(dir) = std::env::current_dir()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        {
            facts.push((format!("{dir}/"), Color::DarkGrey));
        }
        facts.push(if aictl_core::tools::tools_enabled() {
            let n = aictl_core::tools::TOOL_COUNT.saturating_sub(pol.disabled_tools.len());
            (format!("{n} tools"), Color::DarkGrey)
        } else {
            ("tools off".to_string(), Color::Yellow)
        });
        facts.push(if !pol.enabled {
            ("unrestricted".to_string(), Color::Red)
        } else if pol.paths.restrict_to_cwd {
            ("cwd jail on".to_string(), Color::DarkGrey)
        } else {
            ("cwd jail off".to_string(), Color::Yellow)
        });
        let (locked, plain, both, _unset) = aictl_core::keys::counts();
        facts.push(keys_fact(
            aictl_core::keys::backend_name(),
            locked,
            plain,
            both,
        ));

        let mut notices: Vec<Fact> = Vec::new();
        let plugins = aictl_core::plugins::list().len();
        if plugins > 0 {
            notices.push((format!("plugins: {plugins} loaded"), Color::DarkGrey));
        }
        if aictl_core::mcp::enabled() {
            let servers = aictl_core::mcp::list().len();
            let failed = aictl_core::mcp::failed_count();
            if failed > 0 {
                notices.push((
                    format!("mcp: {servers} servers, {failed} failed · /mcp"),
                    Color::Yellow,
                ));
            } else if servers > 0 {
                notices.push((format!("mcp: {servers} servers"), Color::DarkGrey));
            }
        }
        if aictl_core::session::is_incognito() {
            notices.push((
                "incognito: this session is not saved".to_string(),
                Color::Yellow,
            ));
        } else if let Some((_, Some(name))) = aictl_core::session::current_info() {
            notices.push((format!("session: {name}"), Color::DarkGrey));
        }
        if version_info.contains("available") {
            let version = version_info.trim_matches(['(', ')']);
            notices.push((format!("{version} · run /update"), Color::Yellow));
        }

        Self {
            provider: provider.to_string(),
            model: model.to_string(),
            facts,
            notices,
        }
    }

    /// The header, ready to print. `mascot` is the face, the body and
    /// whatever floats below them, each padded to six columns.
    fn lines(&self, mascot: &[&str], face: Color, body: Color) -> Vec<String> {
        const BLANK: &str = "      ";
        let muted = |s: &str| s.with(Color::DarkGrey).to_string();

        let mut texts = vec![
            format!(
                "{} {}",
                "aictl".bold(),
                muted(&format!(
                    "{} · {} · {}",
                    crate::VERSION,
                    self.provider,
                    self.model
                )),
            ),
            self.facts
                .iter()
                .map(|(text, color)| text.as_str().with(*color).to_string())
                .collect::<Vec<_>>()
                .join(&muted(" · ")),
        ];
        texts.extend(
            self.notices
                .iter()
                .map(|(text, color)| text.as_str().with(*color).to_string()),
        );
        texts.push(muted(WELCOME_TEXT));

        (0..texts.len().max(mascot.len()))
            .map(|i| {
                let art = mascot.get(i).copied().unwrap_or(BLANK);
                let color = if i == 0 { face } else { body };
                let text = texts.get(i).map_or("", String::as_str);
                format!("{}{text}", art.with(color))
            })
            .collect()
    }
}

// ── Progress backend (indicatif glue) ───────────────────────────────

/// `ProgressBackend` wrapper around an [`indicatif::ProgressBar`]. Held
/// behind a `Mutex` because the engine borrows the UI immutably while
/// the bar mutates internal state on every tick.
struct IndicatifBackend(Mutex<ProgressBar>);

impl ProgressBackend for IndicatifBackend {
    fn update(&self, current: u64, message: Option<&str>) {
        let Ok(pb) = self.0.lock() else { return };
        if let Some(m) = message {
            pb.set_message(m.to_string());
        }
        pb.set_position(current);
    }

    fn finish(&self, final_message: Option<&str>) {
        let Ok(pb) = self.0.lock() else { return };
        if let Some(m) = final_message {
            pb.finish_with_message(m.to_string());
        } else {
            pb.finish_and_clear();
        }
    }
}

// ── PlainUI (single-shot / pipe-friendly) ────────────────────────────

/// Output shape for single-shot (`--message`) runs. `Md` is the default
/// and matches the historical pass-through of the LLM's raw markdown
/// source. `Text` strips markdown so downstream tooling sees plain
/// prose. `Json` emits a one-line `{"answer", "model", "provider"}`
/// envelope on stdout — streaming and reasoning/tool chatter are
/// suppressed on stdout (stderr noise still goes to stderr).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    /// Strip markdown formatting and print plain prose.
    Text,
    /// Print the LLM's raw markdown source (default).
    #[default]
    Md,
    /// Emit a JSON envelope on stdout.
    Json,
}

pub struct PlainUI {
    pub quiet: bool,
    pub format: OutputFormat,
    /// Used to populate the `model` field of the JSON envelope. Empty
    /// for non-JSON formats — the field is read only on the JSON path.
    pub model: String,
    /// Used to populate the `provider` field of the JSON envelope.
    pub provider: String,
    /// True once a streamed response has been printed in this turn — tells
    /// the agent loop to skip the trailing `show_answer` re-render. Only
    /// flipped on the `Md` path; `Text` and `Json` swallow stream chunks
    /// so the final `show_answer` is responsible for output.
    pub streamed: Cell<bool>,
}

impl AgentUI for PlainUI {
    fn start_spinner(&self, _msg: &str) {}
    fn stop_spinner(&self) {}

    fn show_reasoning(&self, text: &str) {
        if !self.quiet && !matches!(self.format, OutputFormat::Json) {
            eprintln!("{text}");
        }
    }

    fn show_auto_tool(&self, tool_call: &ToolCall) {
        if !self.quiet && !matches!(self.format, OutputFormat::Json) {
            eprintln!("[auto] Running: {}", tool_call.input);
        }
    }

    fn show_tool_result(&self, result: &str) {
        if !self.quiet && !matches!(self.format, OutputFormat::Json) {
            if result.starts_with("Security policy denied:") || result.starts_with("Error:") {
                eprintln!("{}", result.with(Color::Red));
            } else {
                eprintln!("{result}");
            }
        }
    }

    fn confirm_tool(&self, tool_call: &ToolCall) -> ToolApproval {
        eprint!(
            "Tool call [{}]: {}\nAllow? [y/N] ",
            tool_call.name, tool_call.input
        );
        std::io::stderr().flush().ok();
        let mut input = String::new();
        if std::io::stdin().read_line(&mut input).is_err() {
            return ToolApproval::Deny;
        }
        match input.trim() {
            "y" | "Y" | "yes" | "Yes" => ToolApproval::Allow,
            _ => ToolApproval::Deny,
        }
    }

    fn show_answer(&self, text: &str) {
        match self.format {
            OutputFormat::Json => {
                let envelope = serde_json::json!({
                    "answer": text,
                    "model": self.model,
                    "provider": self.provider,
                });
                println!("{envelope}");
            }
            OutputFormat::Text => {
                println!("{}", strip_markdown(text));
            }
            OutputFormat::Md => {
                if self.streamed.replace(false) {
                    // Streamed response already on screen. Just terminate the
                    // line so the next prompt isn't glued to the last token.
                    println!();
                    return;
                }
                println!("{text}");
            }
        }
    }

    fn show_error(&self, text: &str) {
        eprintln!("{text}");
    }

    fn stream_chunk(&self, text: &str) {
        if text.is_empty() {
            return;
        }
        // Streaming markdown deltas can split formatting markers across
        // chunks (e.g. `**` arriving as `*` then `*`), so reliable
        // stripping or JSON wrapping requires the full answer. Defer to
        // `show_answer` for those formats.
        if !matches!(self.format, OutputFormat::Md) {
            return;
        }
        self.streamed.set(true);
        // `with_esc_cancel` puts the terminal in raw mode for the duration of
        // the LLM call, so bare `\n` is a line-feed with no carriage return.
        // Translate embedded newlines to `\r\n` so the cursor snaps back to
        // column 0 on each line — otherwise long responses cascade right
        // across the terminal.
        let mut out = std::io::stdout();
        write_with_crlf(&mut out, text);
        let _ = out.flush();
    }

    fn show_token_usage(
        &self,
        _usage: &TokenUsage,
        _model: &str,
        _final_answer: bool,
        _tool_calls: u32,
        _elapsed: Duration,
        _context_pct: u8,
    ) {
    }

    fn show_summary(
        &self,
        _usage: &TokenUsage,
        _model: &str,
        _llm_calls: u32,
        _tool_calls: u32,
        _elapsed: Duration,
        _context_pct: u8,
    ) {
    }
}

/// Strip the most common markdown formatting markers so the output is
/// plain prose. Conservative on purpose — keeps the original line
/// structure and only rewrites well-formed inline markup. Anything
/// ambiguous (single-asterisk italics next to multiplication, raw HTML,
/// nested fences) is left intact rather than risking damage to
/// downstream-relevant text.
fn strip_markdown(text: &str) -> String {
    use regex::Regex;
    use std::sync::OnceLock;

    static FENCE: OnceLock<Regex> = OnceLock::new();
    static HEADING: OnceLock<Regex> = OnceLock::new();
    static BOLD: OnceLock<Regex> = OnceLock::new();
    static INLINE_CODE: OnceLock<Regex> = OnceLock::new();
    static LINK: OnceLock<Regex> = OnceLock::new();
    static IMAGE: OnceLock<Regex> = OnceLock::new();
    static QUOTE: OnceLock<Regex> = OnceLock::new();
    static BULLET: OnceLock<Regex> = OnceLock::new();
    static HR: OnceLock<Regex> = OnceLock::new();

    let fence =
        FENCE.get_or_init(|| Regex::new(r"(?ms)^```[A-Za-z0-9_+\-]*\r?\n(.*?)^```\s*$").unwrap());
    let heading = HEADING.get_or_init(|| Regex::new(r"(?m)^\s{0,3}#{1,6}\s+").unwrap());
    let bold = BOLD.get_or_init(|| Regex::new(r"\*\*([^*\n]+)\*\*").unwrap());
    let inline_code = INLINE_CODE.get_or_init(|| Regex::new(r"`([^`\n]+)`").unwrap());
    let image = IMAGE.get_or_init(|| Regex::new(r"!\[([^\]]*)\]\([^)]+\)").unwrap());
    let link = LINK.get_or_init(|| Regex::new(r"\[([^\]]+)\]\([^)]+\)").unwrap());
    let quote = QUOTE.get_or_init(|| Regex::new(r"(?m)^>\s?").unwrap());
    let bullet = BULLET.get_or_init(|| Regex::new(r"(?m)^(\s*)[-*+]\s+").unwrap());
    let hr = HR.get_or_init(|| Regex::new(r"(?m)^\s{0,3}(?:-{3,}|\*{3,}|_{3,})\s*$").unwrap());

    let s = fence.replace_all(text, "$1");
    let s = image.replace_all(&s, "$1");
    let s = link.replace_all(&s, "$1");
    let s = inline_code.replace_all(&s, "$1");
    let s = bold.replace_all(&s, "$1");
    let s = heading.replace_all(&s, "");
    let s = quote.replace_all(&s, "");
    let s = bullet.replace_all(&s, "$1");
    let s = hr.replace_all(&s, "");
    s.into_owned()
}

// ── InteractiveUI (colors, spinner, markdown) ────────────────────────

pub struct InteractiveUI {
    spinner: RefCell<ProgressBar>,
    first_spinner: Cell<bool>,
    /// True once any text has been streamed in this turn — flips the trailing
    /// `show_answer` into a no-op so the markdown-rendered answer doesn't
    /// duplicate the raw streamed text.
    streamed: Cell<bool>,
    /// `true` when the streaming cursor is at column 0 — used by
    /// `stream_chunk` to know whether to emit the `PAD` left margin before
    /// the next text byte. Reset to `true` by `stream_begin` and after every
    /// `\r\n` we emit mid-chunk.
    at_line_start: Cell<bool>,
    /// Visible character count on the current streamed line (excluding the
    /// leading `PAD`). Used by the word-wrap logic in `stream_chunk` to
    /// decide when to break to a new line so streamed output matches the
    /// fixed width of tool output blocks.
    stream_col: Cell<usize>,
    /// Buffered run of non-whitespace characters that hasn't been emitted
    /// yet — held until we see whitespace (or end of stream) so we can
    /// word-wrap at a clean boundary instead of mid-token. Survives across
    /// chunks so a word split mid-delta still wraps correctly.
    stream_word: RefCell<String>,
    /// Pending space characters that follow the last emitted word. Held
    /// alongside `stream_word` so they can either ride along with the next
    /// word on the same line or be dropped after a wrap.
    stream_spaces: Cell<usize>,
    /// `true` while a "preparing tool call…" spinner started by
    /// `stream_suspend` is still running. `stream_end` reads this to know
    /// whether to stop a spinner (and reset to `false`).
    suspend_spinner: Cell<bool>,
    /// Latest `<phase>` tag observed mid-stream (Phase 4). Drained by
    /// `take_latest_phase` after each REPL turn so the next prompt
    /// prefix reflects the model's currently-claimed phase even when
    /// the tag arrived inside an intermediate LLM call rather than the
    /// final answer. `Mutex` (not `Cell`) because the streaming sink
    /// runs on a tokio task and writes from a non-REPL thread.
    latest_phase: Mutex<Option<aictl_core::coding::WorkflowPhase>>,
    /// `true` right after a `── tool` line, so its result (or the next tool
    /// of a batch) follows without a blank line.
    after_tool_line: Cell<bool>,
}

impl InteractiveUI {
    pub fn new() -> Self {
        Self {
            spinner: RefCell::new(ProgressBar::hidden()),
            first_spinner: Cell::new(true),
            streamed: Cell::new(false),
            at_line_start: Cell::new(true),
            stream_col: Cell::new(0),
            stream_word: RefCell::new(String::new()),
            stream_spaces: Cell::new(0),
            suspend_spinner: Cell::new(false),
            latest_phase: Mutex::new(None),
            after_tool_line: Cell::new(false),
        }
    }

    /// Drain and return the most recent `<phase>` tag observed during
    /// the agent turn that just ended. The REPL calls this after
    /// `run_and_display_turn` so the next prompt prefix is informed by
    /// any mid-stream phase transition the model emitted — including
    /// tags buried inside intermediate LLM calls rather than the final
    /// answer.
    pub fn take_latest_phase(&self) -> Option<aictl_core::coding::WorkflowPhase> {
        self.latest_phase.lock().ok().and_then(|mut g| g.take())
    }

    pub fn print_welcome(provider: &str, model: &str, version_info: &str) {
        const MASCOTS: [[&str; 2]; 6] = [
            ["[o_o] ", " |_|  "],
            ["[^_^] ", " |_|  "],
            ["[>_<] ", " |_|  "],
            ["[-_-] ", " |_|  "],
            ["[o_O] ", " |_|  "],
            ["[._.) ", " |_|  "],
        ];
        const SLEEPY: [&str; 2] = ["[u_u] ", " |_|  "];
        const SLEEPY_SPIRAL: [&str; 3] = [" z    ", "z     ", " z    "];
        const CREAM_CAKE_FAN: [&str; 2] = ["[x_x] ", " |_|  "];
        let now_str = std::process::Command::new("date")
            .arg("+%H:%M")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default();
        let (hour_str, minute_str) = now_str.trim().split_once(':').unwrap_or(("", ""));
        let local_hour = hour_str.parse::<u32>().ok();
        let local_minute = minute_str.parse::<u32>().ok();
        let sleepy = matches!(local_hour, Some(h) if !(6..22).contains(&h));
        let eol = local_hour == Some(21) && local_minute == Some(37);
        let face = if eol {
            CREAM_CAKE_FAN
        } else if sleepy {
            SLEEPY
        } else {
            let pick = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as usize)
                % MASCOTS.len();
            MASCOTS[pick]
        };
        let face_color = if eol { Color::Yellow } else { Color::Cyan };
        let body_color = if eol { Color::Reset } else { Color::Cyan };
        let mut mascot = face.to_vec();
        if sleepy {
            mascot.extend(SLEEPY_SPIRAL);
        }

        eprintln!();
        for line in WelcomeInfo::collect(provider, model, version_info)
            .lines(&mascot, face_color, body_color)
        {
            eprintln!("{line}");
        }
        eprintln!();
    }

    /// Print a tool line. Consecutive ones (a parallel batch) stay together.
    fn print_tool_line(&self, tool_call: &ToolCall, auto: bool) {
        if !self.after_tool_line.replace(true) {
            eprintln!();
        }
        let line = tool_line(tool_call, auto, max_content_width());
        eprintln!("{}", line.with(Color::DarkGrey));
    }

    fn pad_line(text: &str, color: Color) {
        eprintln!("{PAD}{}", text.with(color));
    }

    /// Emit the buffered streamed word (with any pending inter-word spaces)
    /// to `out`, wrapping to a fresh `PAD`-prefixed line if it wouldn't fit
    /// inside `max_w` visible columns. Updates `stream_col`, `at_line_start`,
    /// and clears `stream_word` / `stream_spaces`.
    fn flush_stream_word<W: Write>(&self, out: &mut W, max_w: usize) {
        let mut word = self.stream_word.borrow_mut();
        if word.is_empty() {
            return;
        }
        let word_len = word.chars().count();
        let spaces = self.stream_spaces.replace(0);
        let col = self.stream_col.get();
        let needs_wrap = col > 0 && col + spaces + word_len > max_w;

        if needs_wrap {
            let _ = write!(out, "\r\n");
            let _ = write!(out, "{PAD}");
            let _ = out.write_all(word.as_bytes());
            self.stream_col.set(word_len);
            self.at_line_start.set(false);
        } else {
            if self.at_line_start.get() {
                let _ = write!(out, "{PAD}");
            }
            for _ in 0..spaces {
                let _ = out.write_all(b" ");
            }
            let _ = out.write_all(word.as_bytes());
            self.stream_col.set(col + spaces + word_len);
            self.at_line_start.set(false);
        }
        word.clear();
    }

    fn print_block(text: &str, color: Color) {
        let max_w = max_content_width();
        let lines: Vec<&str> = text.lines().collect();
        let total = lines.len();

        if total <= MAX_RESULT_LINES {
            for line in &lines {
                Self::pad_line(&truncate_line(line, max_w), color);
            }
        } else {
            let head = MAX_RESULT_LINES - 3;
            let tail = 2;
            for line in &lines[..head] {
                Self::pad_line(&truncate_line(line, max_w), color);
            }
            let hidden = total - head - tail;
            Self::pad_line(&format!("… {hidden} lines hidden …"), Color::DarkGrey);
            for line in &lines[total - tail..] {
                Self::pad_line(&truncate_line(line, max_w), color);
            }
        }
    }
}

impl AgentUI for InteractiveUI {
    fn start_spinner(&self, msg: &str) {
        let pb = ProgressBar::new_spinner();
        let template = if self.first_spinner.get() {
            self.first_spinner.set(false);
            String::from("{spinner} {msg}")
        } else {
            format!("{PAD}{{spinner}} {{msg}}")
        };
        pb.set_style(
            ProgressStyle::with_template(&template)
                .unwrap()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ "),
        );
        pb.set_message(format!("{}", msg.with(Color::DarkGrey)));
        pb.enable_steady_tick(Duration::from_millis(80));
        *self.spinner.borrow_mut() = pb;
    }

    fn stop_spinner(&self) {
        self.spinner.borrow().finish_and_clear();
    }

    fn show_reasoning(&self, text: &str) {
        self.after_tool_line.set(false);
        eprintln!();
        Self::print_block(text, Color::DarkGrey);
    }

    fn show_auto_tool(&self, tool_call: &ToolCall) {
        self.print_tool_line(tool_call, true);
    }

    fn show_tool_result(&self, result: &str) {
        if !self.after_tool_line.replace(false) {
            eprintln!();
        }
        if result.starts_with("Security policy denied:") || result.starts_with("Error:") {
            Self::print_block(result, Color::Red);
        } else {
            Self::print_block(result, Color::DarkGrey);
        }
    }

    fn confirm_tool(&self, tool_call: &ToolCall) -> ToolApproval {
        use crossterm::{
            cursor,
            event::{self, Event, KeyCode, KeyEventKind},
            execute,
            terminal::{self, ClearType},
        };

        self.print_tool_line(tool_call, false);

        let mut selected: usize = 0;
        let options = ["Allow", "Deny", "Auto-accept"];

        let draw = |sel: usize, out: &mut std::io::Stdout| {
            for (i, label) in options.iter().enumerate() {
                if i == sel {
                    let _ = write!(out, "  {} {}\r\n", "›".with(Color::Cyan), label.bold());
                } else {
                    let _ = write!(out, "    {}\r\n", label.with(Color::DarkGrey));
                }
            }
            let _ = write!(
                out,
                "\r\n  {}\r\n",
                "↑/↓ navigate · enter select".with(Color::DarkGrey)
            );
            let _ = out.flush();
        };

        let total_lines = options.len() + 2;

        let _ = terminal::enable_raw_mode();
        let mut stdout = std::io::stdout();
        let _ = execute!(stdout, cursor::Hide);
        let _ = write!(stdout, "\r\n");
        draw(selected, &mut stdout);

        let result = loop {
            if !event::poll(std::time::Duration::from_millis(100)).unwrap_or(false) {
                continue;
            }
            let Ok(ev) = event::read() else {
                break ToolApproval::Deny;
            };
            match ev {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Up | KeyCode::Left => {
                        selected = selected.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Right => {
                        if selected + 1 < options.len() {
                            selected += 1;
                        }
                    }
                    KeyCode::Enter => {
                        break match selected {
                            0 => ToolApproval::Allow,
                            2 => ToolApproval::AutoAccept,
                            _ => ToolApproval::Deny,
                        };
                    }
                    KeyCode::Esc | KeyCode::Char('n' | 'N') => break ToolApproval::Deny,
                    KeyCode::Char('y' | 'Y') => break ToolApproval::Allow,
                    KeyCode::Char('a' | 'A') => break ToolApproval::AutoAccept,
                    _ => continue,
                },
                _ => continue,
            }

            #[allow(clippy::cast_possible_truncation)]
            let _ = execute!(
                stdout,
                cursor::MoveUp(total_lines as u16),
                terminal::Clear(ClearType::FromCursorDown),
            );
            draw(selected, &mut stdout);
        };

        #[allow(clippy::cast_possible_truncation)]
        let _ = execute!(
            stdout,
            cursor::MoveUp(total_lines as u16 + 1),
            terminal::Clear(ClearType::FromCursorDown),
            cursor::Show,
        );
        let _ = terminal::disable_raw_mode();

        result
    }

    fn show_answer(&self, text: &str) {
        self.first_spinner.set(true);
        self.after_tool_line.set(false);
        if self.streamed.replace(false) {
            return;
        }
        let skin = markdown_skin();
        let width = max_content_width().min(MAX_ANSWER_WIDTH);
        let rendered = format!(
            "{}",
            termimad::FmtText::from_text(&skin, text.into(), Some(width))
        );
        eprintln!();
        for line in rendered.lines() {
            eprintln!("{PAD}{line}");
        }
    }

    fn show_error(&self, text: &str) {
        self.first_spinner.set(true);
        eprintln!();
        eprintln!("{PAD}{}", text.with(Color::Red));
        eprintln!();
    }

    fn stream_begin(&self) {
        self.first_spinner.set(true);
        self.after_tool_line.set(false);
        self.streamed.set(true);
        self.at_line_start.set(true);
        self.stream_col.set(0);
        self.stream_word.borrow_mut().clear();
        self.stream_spaces.set(0);
        let mut out = std::io::stderr();
        let _ = write!(out, "\r\n");
        let _ = out.flush();
    }

    fn stream_chunk(&self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.streamed.set(true);
        let mut out = std::io::stderr();
        let max_w = max_content_width();
        for ch in text.chars() {
            match ch {
                '\n' => {
                    self.flush_stream_word(&mut out, max_w);
                    let _ = write!(out, "\r\n");
                    self.at_line_start.set(true);
                    self.stream_col.set(0);
                    self.stream_spaces.set(0);
                }
                ' ' | '\t' => {
                    self.flush_stream_word(&mut out, max_w);
                    self.stream_spaces.set(self.stream_spaces.get() + 1);
                }
                _ => {
                    self.stream_word.borrow_mut().push(ch);
                }
            }
        }
        let _ = out.flush();
    }

    fn stream_suspend(&self) {
        let mut out = std::io::stderr();
        self.flush_stream_word(&mut out, max_content_width());
        if !self.at_line_start.get() {
            let _ = write!(out, "\r\n");
            self.at_line_start.set(true);
            self.stream_col.set(0);
            self.stream_spaces.set(0);
        }
        let _ = out.flush();
        self.first_spinner.set(false);
        self.start_spinner("preparing tool call...");
        self.suspend_spinner.set(true);
    }

    fn stream_end(&self) {
        if self.suspend_spinner.replace(false) {
            self.stop_spinner();
        }
        let mut out = std::io::stderr();
        self.flush_stream_word(&mut out, max_content_width());
        if !self.at_line_start.get() {
            let _ = write!(out, "\r\n");
        }
        let _ = out.flush();
    }

    /// Usage per provider call is not printed: [`Self::show_summary`] gives
    /// the totals once, under the answer.
    fn show_token_usage(
        &self,
        _usage: &TokenUsage,
        _model: &str,
        _final_answer: bool,
        _tool_calls: u32,
        _elapsed: Duration,
        _context_pct: u8,
    ) {
    }

    fn show_summary(
        &self,
        usage: &TokenUsage,
        model: &str,
        llm_calls: u32,
        tool_calls: u32,
        elapsed: Duration,
        context_pct: u8,
    ) {
        let line = usage_line(usage, model, llm_calls, tool_calls, elapsed, context_pct);
        eprintln!();
        eprintln!("{}", line.with(Color::DarkGrey));
        eprintln!();
    }

    fn warn(&self, text: &str) {
        eprintln!("{PAD}{}", format!("Warning: {text}").with(Color::Yellow));
    }

    fn progress_begin(&self, label: &str, total: Option<u64>) -> ProgressHandle {
        let pb = if let Some(n) = total {
            let pb = ProgressBar::new(n);
            pb.set_style(
                ProgressStyle::with_template(
                    "  {spinner:.cyan} {msg} {bytes}/{total_bytes} ({bytes_per_sec}) {bar:30.cyan/black.bright}",
                )
                .unwrap_or_else(|_| ProgressStyle::default_bar()),
            );
            pb
        } else {
            let pb = ProgressBar::new_spinner();
            pb.set_style(
                ProgressStyle::with_template("  {spinner:.cyan} {msg} {bytes} ({bytes_per_sec})")
                    .unwrap_or_else(|_| ProgressStyle::default_spinner()),
            );
            pb
        };
        pb.set_message(label.to_string());
        ProgressHandle::from_backend(Box::new(IndicatifBackend(Mutex::new(pb))))
    }

    fn on_phase_change(&self, phase: aictl_core::coding::WorkflowPhase) {
        // Record the most recent phase tag the streaming sink observed.
        // The REPL drains this via `take_latest_phase` after the turn so
        // the next prompt prefix flips to the model's currently-claimed
        // phase even when the tag fired mid-stream rather than in the
        // final answer.
        if let Ok(mut slot) = self.latest_phase.lock() {
            *slot = Some(phase);
        }
    }

    fn interruption(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            use crossterm::event::{self, Event, KeyCode, KeyEventKind};

            // Bracket the polling loop with a Drop guard so raw mode is
            // disabled whether the future completes (Esc pressed) or is
            // dropped because the surrounding `select!` resolved on the
            // other branch (LLM call returned first).
            struct RawModeGuard;
            impl RawModeGuard {
                fn new() -> Self {
                    let _ = crossterm::terminal::enable_raw_mode();
                    Self
                }
            }
            impl Drop for RawModeGuard {
                fn drop(&mut self) {
                    let _ = crossterm::terminal::disable_raw_mode();
                }
            }
            let _guard = RawModeGuard::new();

            loop {
                let pressed = tokio::task::spawn_blocking(|| {
                    if event::poll(Duration::from_millis(50)).unwrap_or(false) {
                        matches!(
                            event::read(),
                            Ok(Event::Key(k))
                                if k.code == KeyCode::Esc && k.kind == KeyEventKind::Press
                        )
                    } else {
                        false
                    }
                })
                .await
                .unwrap_or(false);
                if pressed {
                    return;
                }
                tokio::task::yield_now().await;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_fits_within_limit() {
        assert_eq!(truncate_line("hello", 10), "hello");
    }

    #[test]
    fn truncate_exact_limit() {
        assert_eq!(truncate_line("hello", 5), "hello");
    }

    #[test]
    fn truncate_exceeds_limit() {
        let result = truncate_line("hello world", 6);
        assert_eq!(result, "hello…");
    }

    #[test]
    fn truncate_empty_string() {
        assert_eq!(truncate_line("", 10), "");
    }

    #[test]
    fn truncate_max_less_than_2() {
        assert_eq!(truncate_line("hello", 1), "");
        assert_eq!(truncate_line("hello", 0), "");
    }

    #[test]
    fn truncate_unicode() {
        assert_eq!(truncate_line("café", 4), "café");
        assert_eq!(truncate_line("café", 3), "ca…");
    }

    #[test]
    fn first_input_single_line() {
        assert_eq!(first_input_line("hello"), "hello");
    }

    #[test]
    fn first_input_multiline() {
        assert_eq!(first_input_line("first\nsecond\nthird"), "first …");
    }

    #[test]
    fn first_input_empty() {
        assert_eq!(first_input_line(""), "");
    }

    fn strip_ansi(s: &str) -> String {
        regex::Regex::new("\x1b\\[[0-9;]*m")
            .unwrap()
            .replace_all(s, "")
            .into_owned()
    }

    fn call(name: &str, input: &str) -> ToolCall {
        ToolCall {
            name: name.to_string(),
            input: input.to_string(),
        }
    }

    fn usage(input: u64, output: u64) -> TokenUsage {
        TokenUsage {
            input_tokens: input,
            output_tokens: output,
            ..TokenUsage::default()
        }
    }

    #[test]
    fn compact_count_units() {
        assert_eq!(compact_count(840), "840");
        assert_eq!(compact_count(14_020), "14.0k");
        assert_eq!(compact_count(999_949), "999.9k");
        assert_eq!(compact_count(1_200_000), "1.2M");
    }

    #[test]
    fn short_model_drops_only_dates() {
        assert_eq!(short_model("claude-haiku-4-5-20251001"), "claude-haiku-4-5");
        assert_eq!(short_model("claude-sonnet-5"), "claude-sonnet-5");
        assert_eq!(short_model("gpt-4.1"), "gpt-4.1");
    }

    #[test]
    fn usage_line_skips_what_did_not_happen() {
        let line = usage_line(&usage(840, 12), "local", 1, 0, Duration::ZERO, 0);
        assert_eq!(line, "local · 840↑ 12↓");
    }

    #[test]
    fn tool_line_marks_auto_and_fits() {
        assert_eq!(
            tool_line(&call("git", "status"), true, 80),
            "── git status · auto"
        );
        let long = tool_line(&call("exec_shell", &"x".repeat(200)), true, 40);
        assert_eq!(long.chars().count(), 40);
        assert!(long.ends_with("… · auto"));
    }

    #[test]
    fn keys_fact_flags_plain_text() {
        assert_eq!(keys_fact("keychain", 0, 0, 0).0, "no keys yet");
        assert_eq!(keys_fact("keychain", 2, 0, 0).0, "keys in keychain");
        assert_eq!(
            keys_fact("keychain", 0, 3, 0),
            ("keys in plain text".to_string(), Color::Yellow)
        );
        assert_eq!(
            keys_fact("keychain", 2, 1, 0).0,
            "1 of 3 keys in plain text"
        );
    }

    /// The terminal preview on the website shows what this module prints.
    /// If this fails, update `website/index.html` (`#view-terminal`) to match.
    /// The app version is left out: releases don't update the website.
    #[test]
    fn website_preview_matches_output() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../website/index.html");
        let html = std::fs::read_to_string(path).unwrap();
        let start = html
            .find("<div class=\"term\"><span class=\"a\">[-_-]")
            .unwrap();
        let end = start + html[start..].find("</div>").unwrap();
        let preview = regex::Regex::new("<[^>]+>")
            .unwrap()
            .replace_all(&html[start..end], "")
            .into_owned();

        let info = WelcomeInfo {
            provider: "anthropic".to_string(),
            model: "claude-sonnet-5".to_string(),
            facts: vec![
                ("parser/".to_string(), Color::DarkGrey),
                (
                    format!("{} tools", aictl_core::tools::TOOL_COUNT),
                    Color::DarkGrey,
                ),
                ("cwd jail on".to_string(), Color::DarkGrey),
                keys_fact("keychain", 1, 0, 0),
            ],
            notices: vec![],
        };
        let mut expected: Vec<String> = info
            .lines(&["[-_-] ", " |_|  "], Color::Cyan, Color::Cyan)
            .iter()
            .map(|l| strip_ansi(l).replace(&format!("{} · ", crate::VERSION), ""))
            .collect();
        expected.push(tool_line(
            &call("git", "log --oneline v1.4.0..HEAD"),
            false,
            80,
        ));
        expected.push(usage_line(
            &usage(18_402, 126),
            "claude-sonnet-5",
            2,
            1,
            Duration::from_millis(4_100),
            llm_pct(9_260),
        ));
        for line in expected {
            assert!(
                preview.lines().any(|l| l == line),
                "website preview lacks {line:?}"
            );
        }
    }

    fn llm_pct(tokens: u64) -> u8 {
        aictl_core::llm::pct(tokens, aictl_core::llm::context_limit("claude-sonnet-5"))
    }
}
