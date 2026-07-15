//! System-wide Clipboard Service
//!
//! Provides a unified clipboard across all NovOS applications.
//! Supports plain text and file references initially.

use alloc::string::String;
use spin::Mutex;

static CLIPBOARD: Mutex<Option<String>> = Mutex::new(None);

/// Copy content to the clipboard
pub fn copy(content: &str) {
    *CLIPBOARD.lock() = Some(String::from(content));
}

/// Cut content to the clipboard
/// (Functionally identical to copy for the clipboard, but signals intent)
pub fn cut(content: &str) {
    copy(content);
}

/// Paste content from the clipboard
pub fn paste() -> Option<String> {
    CLIPBOARD.lock().clone()
}

/// Clear the clipboard
pub fn clear() {
    *CLIPBOARD.lock() = None;
}

/// Peek at the clipboard content without modifying it
pub fn peek() -> Option<String> {
    CLIPBOARD.lock().clone()
}
