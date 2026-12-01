//! Voice message to Gemini (Alt+V): prompt/draft stay in the input, Gemini's own voice input
//! appends the spoken text behind them (→ send).
//!
//! Gemini remembers the input text when its dictation starts and writes "that text + transcript"
//! back when the final result arrives – also after we have touched the input. So the prompt must
//! already be in the input before the microphone goes on; cutting it out and putting it back
//! afterwards loses it (Gemini overwrites or sends without it).

use crate::bridge;
use crate::notify::{self, Level};
use crate::state::AppState;
use crate::voice::VoiceState;
use tauri::{AppHandle, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

/// Join two parts with a blank line; empty parts are left out. `None` when both are empty.
pub fn compose(prefix: Option<&str>, text: &str) -> Option<String> {
    let text = text.trim();
    let prefix = prefix.map(str::trim).filter(|p| !p.is_empty());
    match (prefix, text.is_empty()) {
        (Some(p), false) => Some(format!("{p}\n\n{text}")),
        (Some(p), true) => Some(p.to_string()),
        (None, false) => Some(text.to_string()),
        (None, true) => None,
    }
}

/// Text for the input before the microphone goes on: a pending (not yet pre-filled) prompt first,
/// then what was already in the input.
pub fn initial_input(pending_prompt: Option<&str>, draft: &str) -> String {
    compose(pending_prompt, draft).unwrap_or_default()
}

fn normalized(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether Gemini added anything to the input (`before`) during the recording.
pub fn recognized(before: &str, after: &str) -> bool {
    let after = normalized(after);
    !after.is_empty() && after != normalized(before)
}

/// What to do after a successful recording.
pub fn should_send(auto_send: bool) -> bool {
    auto_send
}

/// Called from the voice thread (blocking is fine). `text` is the whole input after the
/// microphone was switched off (prompt/draft + transcript, already in place).
pub fn deliver(app: &AppHandle, text: &str) {
    let before = std::mem::take(&mut *app.state::<VoiceState>().draft.lock().unwrap());
    if !recognized(&before, text) {
        // The prompt is still in the input and stays active for the next try.
        notify::show(app, Level::Info, "voice.nothing", None);
        return;
    }
    // The active prompt has been used up (it is in the input in front of the spoken text).
    let _ = crate::prompts::take_active_content(app);
    let auto_send = app.state::<AppState>().settings().voice.auto_send;
    if !should_send(auto_send) {
        log::info!("voice message ready in the input (not sent)");
        return;
    }
    std::thread::sleep(std::time::Duration::from_millis(150));
    match bridge::send(app) {
        Ok(()) => log::info!("voice message sent"),
        Err(e) => {
            log::error!("voice message could not be sent: {e}");
            let _ = app.clipboard().write_text(text.trim().to_string());
            notify::show(app, Level::Error, "bridge.failed", Some(e.to_string()));
        }
    }
}
