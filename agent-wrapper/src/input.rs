//! Tracks the text currently typed into an agent's prompt.
//!
//! We deliberately keep this agent-agnostic: bytes are forwarded unchanged to
//! the child PTY, and this tracker only mirrors ordinary line editing. Any
//! sequence we cannot model (arrow keys, custom controls, unpaste parsing)
//! marks the draft as unavailable so the app can fall back to the clipboard.

const PASTE_END: &[u8] = b"\x1b[201~";
const MAX_PASTE_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Default)]
pub struct InputTracker {
    bytes: Vec<u8>,
    dirty: bool,
    last_input_at: u64,
    state: State,
    paste: Vec<u8>,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Normal,
    Escape,
    Csi(Vec<u8>),
    Paste,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputSnapshot {
    pub draft: String,
    pub available: bool,
    pub last_input_at: u64,
}

impl InputTracker {
    pub fn feed(&mut self, bytes: &[u8], now_ms: u64) {
        self.last_input_at = now_ms;
        for &byte in bytes {
            self.feed_byte(byte);
        }
    }

    pub fn set_text(&mut self, text: &str, now_ms: u64) {
        self.bytes.clear();
        self.bytes.extend_from_slice(text.as_bytes());
        self.dirty = false;
        self.last_input_at = now_ms;
        self.state = State::Normal;
        self.paste.clear();
    }

    pub fn snapshot(&self) -> InputSnapshot {
        InputSnapshot {
            draft: String::from_utf8_lossy(&self.bytes).into_owned(),
            available: !self.dirty && !self.bytes.is_empty(),
            last_input_at: self.last_input_at,
        }
    }

    fn feed_byte(&mut self, byte: u8) {
        match std::mem::take(&mut self.state) {
            State::Normal => self.feed_normal(byte),
            State::Escape => self.feed_escape(byte),
            State::Csi(mut parameters) => {
                parameters.push(byte);
                if (0x40..=0x7e).contains(&byte) {
                    if parameters.as_slice() == b"200~" {
                        // A paste into a non-empty line may land at an unknown
                        // cursor position; keep the mirror unusable.
                        if !self.bytes.is_empty() {
                            self.dirty = true;
                        }
                        self.state = State::Paste;
                        self.paste.clear();
                    } else if parameters.as_slice() == b"201~" {
                        self.state = State::Normal;
                    } else {
                        self.dirty = true;
                        self.state = State::Normal;
                    }
                } else if parameters.len() > 32 {
                    self.dirty = true;
                    self.state = State::Normal;
                } else {
                    self.state = State::Csi(parameters);
                }
            }
            State::Paste => {
                self.paste.push(byte);
                if self.paste.ends_with(PASTE_END) {
                    let content_len = self.paste.len() - PASTE_END.len();
                    self.bytes.extend_from_slice(&self.paste[..content_len]);
                    self.paste.clear();
                    self.state = State::Normal;
                } else if self.paste.len() > MAX_PASTE_BYTES {
                    self.dirty = true;
                    self.paste.clear();
                    self.state = State::Normal;
                } else {
                    self.state = State::Paste;
                }
            }
        }
    }

    fn feed_normal(&mut self, byte: u8) {
        match byte {
            0x1b => self.state = State::Escape,
            b'\r' | b'\n' => {
                // The agent has submitted the prompt.
                self.bytes.clear();
                self.dirty = false;
            }
            0x7f | 0x08 => self.pop_char(),
            0x15 => {
                // Ctrl+U clears the line in the input widgets we support.
                self.bytes.clear();
                self.dirty = false;
            }
            0x17 => {
                // Ctrl+W deletes a word; only model it while the mirror is valid.
                if !self.dirty {
                    self.pop_word();
                }
            }
            0x03 => {
                // Ctrl+C clears/cancels the current input.
                self.bytes.clear();
                self.dirty = false;
            }
            0x09 => self.dirty = true,
            0x00..=0x1f => self.dirty = true,
            _ => self.bytes.push(byte),
        }
    }

    fn feed_escape(&mut self, byte: u8) {
        match byte {
            b'[' => self.state = State::Csi(Vec::new()),
            b'\r' | b'\n' => {
                // Alt+Enter is used by several TUIs for a literal newline. We
                // no longer know the exact buffer, so keep it unusable.
                self.dirty = true;
                self.state = State::Normal;
            }
            _ => {
                // Alt+key, SS3 function keys and similar sequences.
                self.dirty = true;
                self.state = State::Normal;
            }
        }
    }

    fn pop_char(&mut self) {
        if self.bytes.is_empty() {
            return;
        }
        let mut index = self.bytes.len() - 1;
        while index > 0 && (self.bytes[index] & 0xc0) == 0x80 {
            index -= 1;
        }
        self.bytes.truncate(index);
    }

    fn pop_word(&mut self) {
        while self
            .bytes
            .last()
            .is_some_and(|byte| byte.is_ascii_whitespace())
        {
            self.pop_char();
        }
        while self
            .bytes
            .last()
            .is_some_and(|byte| !byte.is_ascii_whitespace())
        {
            self.pop_char();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(tracker: &InputTracker) -> InputSnapshot {
        tracker.snapshot()
    }

    #[test]
    fn tracks_plain_text_and_backspace() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"helo", 1);
        tracker.feed(b"\x7f", 2);
        tracker.feed(b"lo", 3);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "hello");
        assert!(snapshot.available);
        assert_eq!(snapshot.last_input_at, 3);
    }

    #[test]
    fn enter_and_ctrl_u_clear_the_line() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"first", 1);
        tracker.feed(b"\r", 2);
        assert!(!draft(&tracker).available);
        assert_eq!(draft(&tracker).draft, "");

        tracker.feed(b"second", 3);
        tracker.feed(b"\x15", 4);
        assert_eq!(draft(&tracker).draft, "");
        assert!(!draft(&tracker).available);
    }

    #[test]
    fn arrow_keys_make_the_draft_unavailable() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        assert!(draft(&tracker).available);
        tracker.feed(b"\x1b[D", 2);
        let snapshot = draft(&tracker);
        assert!(!snapshot.available);
        assert_eq!(snapshot.draft, "draft");
    }

    #[test]
    fn bracketed_paste_is_added_to_the_draft() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"\x1b[200~multi\nline \xe4\xb8\xad\xe6\x96\x87\x1b[201~", 1);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "multi\nline 中文");
        assert!(snapshot.available);
    }

    #[test]
    fn pasting_into_a_non_empty_line_is_unavailable() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"prefix ", 1);
        tracker.feed(b"\x1b[200~pasted\x1b[201~", 2);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "prefix pasted");
        assert!(!snapshot.available);
    }

    #[test]
    fn utf8_backspace_removes_one_character() {
        let mut tracker = InputTracker::default();
        tracker.feed("你好".as_bytes(), 1);
        tracker.feed(b"\x7f", 2);
        assert_eq!(draft(&tracker).draft, "你");
    }

    #[test]
    fn injected_text_resets_tracking() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"old", 1);
        tracker.set_text("new prompt", 2);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "new prompt");
        assert!(snapshot.available);
        assert_eq!(snapshot.last_input_at, 2);
    }
}
