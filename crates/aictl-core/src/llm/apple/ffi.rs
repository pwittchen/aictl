//! Safe wrapper over the C ABI exported by `shim.swift`.

#![cfg(all(
    feature = "apple-intelligence",
    target_os = "macos",
    target_arch = "aarch64"
))]

use std::ffi::{CStr, CString, c_char, c_void};

use serde::Serialize;
use tokio::sync::mpsc;

type EventCallback = extern "C" fn(*mut c_void, i32, *const c_char, i64, i64);

unsafe extern "C" {
    fn aictl_apple_availability() -> i32;
    fn aictl_apple_context_size() -> i64;
    fn aictl_apple_generate(
        json: *const c_char,
        context: *mut c_void,
        callback: EventCallback,
    ) -> *mut c_void;
    fn aictl_apple_release(handle: *mut c_void);
}

#[derive(Serialize)]
pub struct Turn<'a> {
    pub role: &'static str,
    pub content: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Request<'a> {
    pub instructions: &'a str,
    pub history: Vec<Turn<'a>>,
    pub prompt: &'a str,
    pub max_tokens: u64,
    pub temperature: f64,
}

pub enum Event {
    Delta(String),
    /// Full reply plus input / output token counts when the OS reports them.
    Done(String, Option<u64>, Option<u64>),
    Failed(String),
    ContextExceeded,
}

pub fn availability_code() -> i32 {
    // SAFETY: takes no arguments and has no preconditions.
    unsafe { aictl_apple_availability() }
}

pub fn context_size() -> u64 {
    // SAFETY: takes no arguments and has no preconditions.
    u64::try_from(unsafe { aictl_apple_context_size() }).unwrap_or(0)
}

/// A running generation. Dropping it cancels the work, which is how timeouts
/// and Esc (both of which drop the provider future) reach the model.
pub struct Generation {
    handle: *mut c_void,
    events: mpsc::UnboundedReceiver<Event>,
}

// SAFETY: the handle is an owned reference to a Swift object that wraps a
// thread-safe `Task`; it is only used once, in `drop`.
unsafe impl Send for Generation {}

impl Generation {
    pub fn start(request: &Request) -> Result<Self, String> {
        let json = serde_json::to_string(request).map_err(|e| e.to_string())?;
        // JSON escapes control characters, so there are no interior NULs.
        let json = CString::new(json).map_err(|e| e.to_string())?;
        let (tx, events) = mpsc::unbounded_channel::<Event>();
        let context = Box::into_raw(Box::new(tx)).cast::<c_void>();
        // SAFETY: `json` outlives the call (the shim copies it) and `context`
        // is reclaimed by `on_event` on the single terminal event.
        let handle = unsafe { aictl_apple_generate(json.as_ptr(), context, on_event) };
        Ok(Self { handle, events })
    }

    pub async fn next(&mut self) -> Option<Event> {
        self.events.recv().await
    }
}

impl Drop for Generation {
    fn drop(&mut self) {
        // SAFETY: `handle` came from `aictl_apple_generate` and is released
        // exactly once.
        unsafe { aictl_apple_release(self.handle) };
    }
}

extern "C" fn on_event(
    context: *mut c_void,
    kind: i32,
    text: *const c_char,
    input: i64,
    output: i64,
) {
    let sender = context.cast::<mpsc::UnboundedSender<Event>>();
    // SAFETY: the shim passes a valid C string that lives for this call.
    let text = unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned();
    if kind == 0 {
        // SAFETY: the sender stays alive until the terminal event below, and
        // the shim delivers events one at a time.
        let _ = unsafe { &*sender }.send(Event::Delta(text));
        return;
    }
    // SAFETY: every other kind is terminal and delivered exactly once, so
    // this is the last use of the pointer created in `start`.
    let sender = unsafe { Box::from_raw(sender) };
    let _ = sender.send(match kind {
        1 => Event::Done(text, u64::try_from(input).ok(), u64::try_from(output).ok()),
        3 => Event::ContextExceeded,
        _ => Event::Failed(text),
    });
}
