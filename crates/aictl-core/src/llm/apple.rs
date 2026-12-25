//! Apple Intelligence provider: the on-device model that ships with macOS,
//! reached through the `FoundationModels` framework.
//!
//! There is nothing to download or manage. The provider exists only when all
//! of these hold:
//!   * the build has the `apple-intelligence` cargo feature,
//!   * the target is macOS on Apple Silicon,
//!   * the running system reports the model as available (macOS 26 or newer,
//!     eligible hardware, Apple Intelligence turned on, model downloaded).
//!
//! Frontends list it through [`list_models`], which is empty otherwise.
//!
//! The model's context window is tiny (4096 tokens on macOS 26, 8192 on
//! macOS 27) while the regular tool prompt alone takes about 6500. So this
//! module swaps that prompt for [`COMPACT_PROMPT`] and trims the conversation
//! to fit, always keeping the newest messages.

#![cfg_attr(
    not(all(
        feature = "apple-intelligence",
        target_os = "macos",
        target_arch = "aarch64"
    )),
    allow(dead_code)
)]

use crate::error::AictlError;
use crate::llm::{TokenSink, TokenUsage};
use crate::{Message, Role};

mod ffi;

/// The only model id the provider serves.
pub const MODEL: &str = "apple-on-device";

/// Context window on macOS 26, the smallest one the framework has shipped.
const MIN_CONTEXT: u64 = 4096;

/// Whether the on-device model can be used right now, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    Available,
    /// Not macOS on Apple Silicon, or built without the feature.
    NotSupported,
    OsTooOld,
    DeviceNotEligible,
    NotEnabled,
    ModelNotReady,
    Unknown,
}

impl Availability {
    /// Must stay in sync with `aictl_apple_availability` in `shim.swift`.
    fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Available,
            1 => Self::OsTooOld,
            2 => Self::DeviceNotEligible,
            3 => Self::NotEnabled,
            4 => Self::ModelNotReady,
            _ => Self::Unknown,
        }
    }

    /// One-sentence explanation for the user.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::Available => "Apple Intelligence is available.",
            Self::NotSupported => {
                "Apple Intelligence is not part of this build. It needs a Mac with Apple Silicon and a build with `--features apple-intelligence`."
            }
            Self::OsTooOld => "Apple Intelligence needs macOS 26 or newer.",
            Self::DeviceNotEligible => "This Mac does not support Apple Intelligence.",
            Self::NotEnabled => {
                "Apple Intelligence is turned off. Turn it on in System Settings → Apple Intelligence & Siri."
            }
            Self::ModelNotReady => {
                "The Apple Intelligence model is still downloading. Try again later."
            }
            Self::Unknown => "Apple Intelligence is not available on this Mac.",
        }
    }
}

/// Ask the system for the current state. Not cached: the user can turn Apple
/// Intelligence on or off while aictl is running.
#[must_use]
pub fn availability() -> Availability {
    #[cfg(all(
        feature = "apple-intelligence",
        target_os = "macos",
        target_arch = "aarch64"
    ))]
    return Availability::from_code(ffi::availability_code());
    #[cfg(not(all(
        feature = "apple-intelligence",
        target_os = "macos",
        target_arch = "aarch64"
    )))]
    Availability::NotSupported
}

#[must_use]
pub fn is_available() -> bool {
    availability() == Availability::Available
}

/// The model id when Apple Intelligence is usable, otherwise nothing.
#[must_use]
pub fn list_models() -> Vec<String> {
    if is_available() {
        vec![MODEL.to_string()]
    } else {
        Vec::new()
    }
}

/// Context window of the on-device model in tokens.
#[must_use]
pub fn context_size() -> u64 {
    #[cfg(all(
        feature = "apple-intelligence",
        target_os = "macos",
        target_arch = "aarch64"
    ))]
    return ffi::context_size().max(MIN_CONTEXT);
    #[cfg(not(all(
        feature = "apple-intelligence",
        target_os = "macos",
        target_arch = "aarch64"
    )))]
    MIN_CONTEXT
}

/// Replaces the full tool prompt. Covers only the tools a ~3B model uses
/// reliably; the others still work if the user names them.
const COMPACT_PROMPT: &str = r#"You are aictl, a helpful assistant in the user's terminal. Answer questions directly when you already know the answer. Use a tool only when you need something from the user's computer or the web.

To use a tool, reply with only this block and then stop:

<tool name="TOOL_NAME">
INPUT
</tool>

INPUT is plain text, never XML or JSON. The real result arrives in the next message. Never write a result yourself. Use one tool at a time.

Tools:
- exec_shell: run a shell command
- read_file: file path
- write_file: file path on the first line, then the content
- edit_file: file path, then a line `<<<`, the old text, a line `===`, the new text, a line `>>>`
- list_directory: directory path, `.` for the current one
- find_files: glob pattern such as `**/*.rs`
- search_files: text to find in files
- git: `status`, `diff`, `log` or `blame` with arguments
- search_web_ddg: web search query
- fetch_url: URL
- fetch_datetime: no input, returns the current date and time
- calculate: math expression such as `2 * (3 + 4)`

Example. User: what is in the src folder?
<tool name="list_directory">
src
</tool>

When a message contains a tool result, use it to answer the user in plain text."#;

const TRUNCATED: &str = "\n[... shortened to fit the on-device model ...]\n";

/// Conversation reduced to what the on-device model can hold.
#[derive(Debug)]
struct Fitted {
    instructions: String,
    history: Vec<(Role, String)>,
    prompt: String,
    trimmed: bool,
}

/// Cut `text` to at most `max` bytes by dropping its middle, so that both the
/// beginning and the end survive.
fn shorten(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_string();
    }
    let keep = max.saturating_sub(TRUNCATED.len());
    let head = text.floor_char_boundary(keep / 2);
    let tail = text.ceil_char_boundary(text.len() - (keep - keep / 2));
    format!("{}{TRUNCATED}{}", &text[..head], &text[tail..])
}

/// Fit `messages` into a window of `context` tokens, assuming a token covers
/// at least `bytes_per_token` bytes. A quarter of the window is left for the
/// reply, up to 35% goes to instructions, and the rest to the conversation.
fn fit_messages(messages: &[Message], context: u64, bytes_per_token: usize) -> Fitted {
    let window = usize::try_from(context).unwrap_or(usize::MAX / 8) * bytes_per_token;
    let system_budget = window * 35 / 100;
    let mut trimmed = false;

    let system = messages
        .iter()
        .filter(|m| matches!(m.role, Role::System))
        .map(|m| m.content.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let rest = [
        crate::config::SYSTEM_PROMPT,
        crate::config::SYSTEM_PROMPT_CODING,
    ]
    .iter()
    .find_map(|full| system.strip_prefix(full));
    let instructions = if let Some(rest) = rest {
        // Whatever was appended to the base prompt: project file, agent,
        // memories, skill.
        let room = system_budget.saturating_sub(COMPACT_PROMPT.len());
        trimmed |= rest.len() > room;
        format!("{COMPACT_PROMPT}{}", shorten(rest, room))
    } else {
        trimmed |= system.len() > system_budget;
        shorten(&system, system_budget)
    };

    let mut room = (window * 3 / 4).saturating_sub(instructions.len());
    let mut turns = messages
        .iter()
        .filter(|m| !matches!(m.role, Role::System))
        .rev()
        .peekable();

    let prompt = match turns.next_if(|m| matches!(m.role, Role::User)) {
        Some(last) => {
            trimmed |= last.content.len() > room;
            shorten(&last.content, room)
        }
        None => "Continue.".to_string(),
    };
    room = room.saturating_sub(prompt.len());

    let mut history: Vec<(Role, String)> = Vec::new();
    for turn in turns {
        if turn.content.len() > room {
            trimmed = true;
            break;
        }
        room -= turn.content.len();
        history.push((turn.role.clone(), turn.content.clone()));
    }
    // A transcript has to open with a user turn.
    while matches!(history.last(), Some((Role::Assistant, _))) {
        history.pop();
    }
    history.reverse();

    Fitted {
        instructions,
        history,
        prompt,
        trimmed,
    }
}

/// Small models like to keep going after a tool call and make up its result.
/// Everything past the last tool block is therefore dropped.
fn drop_invented_result(text: &str) -> &str {
    const CLOSE: &str = "</tool>";
    match text.rfind(CLOSE) {
        Some(at) if text[..at].contains("<tool name=") => &text[..at + CLOSE.len()],
        _ => text,
    }
}

#[cfg(all(
    feature = "apple-intelligence",
    target_os = "macos",
    target_arch = "aarch64"
))]
pub async fn call_apple(
    model: &str,
    messages: &[Message],
    on_token: Option<TokenSink>,
) -> Result<(String, TokenUsage), AictlError> {
    use std::sync::Once;

    const TEMPERATURE: f64 = 0.2;
    static TRIM_WARNING: Once = Once::new();
    static IMAGE_WARNING: Once = Once::new();

    let state = availability();
    if state != Availability::Available {
        return Err(AictlError::Other(state.describe().to_string()));
    }
    if model != MODEL {
        return Err(AictlError::Other(format!(
            "unknown Apple Intelligence model '{model}' (the only one is '{MODEL}')"
        )));
    }
    if messages.iter().any(|m| !m.images.is_empty()) {
        IMAGE_WARNING.call_once(|| {
            crate::ui::warn_global("Apple Intelligence works on text only; images are ignored.");
        });
    }

    let context = context_size();
    // Ordinary text and code run at 3 to 4 bytes per token. Dense input such
    // as hex dumps can go lower, so an overflow gets one stricter attempt.
    for bytes_per_token in [3, 1] {
        let fitted = fit_messages(messages, context, bytes_per_token);
        if fitted.trimmed {
            TRIM_WARNING.call_once(|| {
                crate::ui::warn_global(&format!(
                    "the conversation is larger than the {context}-token window of the on-device model; older or longer parts are left out."
                ));
            });
        }
        let request = ffi::Request {
            instructions: &fitted.instructions,
            history: fitted
                .history
                .iter()
                .map(|(role, content)| ffi::Turn {
                    role: if matches!(role, Role::Assistant) {
                        "assistant"
                    } else {
                        "user"
                    },
                    content,
                })
                .collect(),
            prompt: &fitted.prompt,
            max_tokens: context / 4,
            temperature: TEMPERATURE,
        };
        let mut generation = ffi::Generation::start(&request).map_err(AictlError::Other)?;
        let mut streamed = false;
        while let Some(event) = generation.next().await {
            match event {
                ffi::Event::Delta(delta) => {
                    streamed = true;
                    if let Some(sink) = &on_token {
                        sink(&delta);
                    }
                }
                ffi::Event::Done(text, input, output) => {
                    let sent = fitted.instructions.len()
                        + fitted.prompt.len()
                        + fitted.history.iter().map(|(_, c)| c.len()).sum::<usize>();
                    let usage = TokenUsage {
                        input_tokens: input.unwrap_or(sent as u64 / 4),
                        output_tokens: output.unwrap_or(text.len() as u64 / 4),
                        ..TokenUsage::default()
                    };
                    let text = drop_invented_result(&text).trim();
                    if text.is_empty() {
                        return Err(AictlError::EmptyResponse {
                            provider: "Apple Intelligence",
                        });
                    }
                    return Ok((text.to_string(), usage));
                }
                ffi::Event::ContextExceeded if !streamed => break,
                ffi::Event::ContextExceeded => {
                    return Err(AictlError::Other(
                        "the reply did not fit in the on-device model's context window".to_string(),
                    ));
                }
                ffi::Event::Failed(message) => {
                    return Err(AictlError::Other(format!("Apple Intelligence: {message}")));
                }
            }
        }
    }
    Err(AictlError::Other(format!(
        "the message is too large for the on-device model ({context}-token window)"
    )))
}

#[cfg(not(all(
    feature = "apple-intelligence",
    target_os = "macos",
    target_arch = "aarch64"
)))]
#[allow(clippy::unused_async)]
pub async fn call_apple(
    _model: &str,
    _messages: &[Message],
    _on_token: Option<TokenSink>,
) -> Result<(String, TokenUsage), AictlError> {
    Err(AictlError::Other(
        Availability::NotSupported.describe().to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(role: Role, content: &str) -> Message {
        Message {
            role,
            content: content.to_string(),
            images: vec![],
        }
    }

    fn total(f: &Fitted) -> usize {
        f.instructions.len()
            + f.prompt.len()
            + f.history.iter().map(|(_, c)| c.len()).sum::<usize>()
    }

    #[test]
    fn full_tool_prompt_is_swapped_and_additions_survive() {
        let system = format!("{}\n\n# Memory\nlikes tea", crate::config::SYSTEM_PROMPT);
        let f = fit_messages(
            &[msg(Role::System, &system), msg(Role::User, "hi")],
            4096,
            3,
        );
        assert!(f.instructions.starts_with(COMPACT_PROMPT));
        assert!(f.instructions.ends_with("likes tea"));
        assert_eq!(f.prompt, "hi");
        assert!(!f.trimmed);
    }

    #[test]
    fn other_system_prompts_are_left_alone() {
        let f = fit_messages(
            &[msg(Role::System, "Summarize."), msg(Role::User, "hi")],
            4096,
            3,
        );
        assert_eq!(f.instructions, "Summarize.");
    }

    #[test]
    fn oversized_input_fits_and_keeps_the_newest_turns() {
        let system = format!("{}{}", crate::config::SYSTEM_PROMPT, "ż".repeat(40_000));
        let mut messages = vec![msg(Role::System, &system)];
        for i in 0..200 {
            messages.push(msg(
                Role::User,
                &format!("question {i} {}", "x".repeat(100)),
            ));
            messages.push(msg(Role::Assistant, &format!("answer {i}")));
        }
        messages.push(msg(Role::User, "latest"));
        let f = fit_messages(&messages, 4096, 3);
        assert!(f.trimmed);
        assert!(total(&f) <= 4096 * 3 * 3 / 4, "{}", total(&f));
        assert_eq!(f.prompt, "latest");
        assert!(matches!(f.history.first(), Some((Role::User, _))));
        assert_eq!(f.history.last().unwrap().1, "answer 199");
    }

    #[test]
    fn huge_last_message_keeps_both_ends() {
        let body = format!("START{}END", "é".repeat(50_000));
        let f = fit_messages(&[msg(Role::User, &body)], 4096, 3);
        assert!(f.trimmed);
        assert!(f.prompt.starts_with("START") && f.prompt.ends_with("END"));
        assert!(total(&f) <= 4096 * 3 * 3 / 4);
    }

    #[test]
    fn text_after_a_tool_call_is_dropped() {
        let call = "<tool name=\"read_file\">\na.txt\n</tool>";
        assert_eq!(
            drop_invented_result(&format!("{call}\n[tool_results] fake")),
            call
        );
        assert_eq!(drop_invented_result("plain answer"), "plain answer");
    }

    #[test]
    fn listed_only_when_available() {
        assert_eq!(list_models().is_empty(), !is_available());
    }

    #[cfg(not(all(
        feature = "apple-intelligence",
        target_os = "macos",
        target_arch = "aarch64"
    )))]
    #[test]
    fn absent_from_unsupported_builds() {
        assert_eq!(availability(), Availability::NotSupported);
        assert!(list_models().is_empty());
    }
}
