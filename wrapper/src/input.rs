//! Tracks the text currently typed into an agent's prompt.
//!
//! We deliberately keep this agent-agnostic: bytes are forwarded unchanged to
//! the child PTY, and this tracker only mirrors ordinary line editing. Any
//! sequence we cannot model (arrow keys, custom controls, unpaste parsing)
//! marks the draft as unavailable so the app can fall back to the clipboard.

const PASTE_END: &[u8] = b"\x1b[201~";
const MAX_PASTE_BYTES: usize = 2 * 1024 * 1024;
const MAX_CONTROL_SEQUENCE_BYTES: usize = 8 * 1024;

#[derive(Debug, Default)]
pub struct InputTracker {
    bytes: Vec<u8>,
    dirty: bool,
    last_input_at: u64,
    state: State,
    paste: Vec<u8>,
    sequence_len: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    Normal,
    Escape,
    Csi(Vec<u8>),
    Paste,
    /// First byte after `ESC ]`, used to tell an OSC response from Alt+].
    OscStart,
    /// Operating System Command response (colors, titles, ...).
    Osc,
    /// An `ESC` inside an OSC, waiting for the string terminator.
    OscEscape,
    /// DCS/APC/PM terminal response, ignored until ST.
    StringSequence,
    StringSequenceEscape,
    /// X10 mouse report; the payload is exactly three bytes.
    Mouse(u8),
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
        self.sequence_len = 0;
    }

    pub fn snapshot(&self) -> InputSnapshot {
        InputSnapshot {
            draft: String::from_utf8_lossy(&self.bytes).into_owned(),
            available: !self.dirty && !self.bytes.is_empty(),
            last_input_at: self.last_input_at,
        }
    }

    /// True while the tracker is between key sequences. Enter is only safe to
    /// intercept in this state; inside a paste it is content, not a submit.
    pub fn accepts_submit(&self) -> bool {
        matches!(self.state, State::Normal)
    }

    /// Short state name used by the optional input trace.
    pub fn state_name(&self) -> &'static str {
        match self.state {
            State::Normal => "normal",
            State::Escape => "escape",
            State::Csi(_) => "csi",
            State::Paste => "paste",
            State::OscStart => "osc-start",
            State::Osc => "osc",
            State::OscEscape => "osc-escape",
            State::StringSequence => "string",
            State::StringSequenceEscape => "string-escape",
            State::Mouse(_) => "mouse",
        }
    }

    fn feed_byte(&mut self, byte: u8) {
        match std::mem::take(&mut self.state) {
            State::Normal => self.feed_normal(byte),
            State::Escape => self.feed_escape(byte),
            State::OscStart => {
                if byte.is_ascii_digit() || byte == b'?' {
                    self.sequence_len = 1;
                    self.state = State::Osc;
                } else {
                    // Alt+] or another unknown sequence; the buffer may be
                    // different from what we mirrored.
                    self.dirty = true;
                    self.state = State::Normal;
                    self.feed_normal(byte);
                }
            }
            State::Osc => {
                self.sequence_len += 1;
                if self.sequence_len > MAX_CONTROL_SEQUENCE_BYTES {
                    self.dirty = true;
                    self.state = State::Normal;
                } else if byte == 0x07 || byte == 0x9c {
                    // BEL or C1 ST terminates OSC.
                    self.state = State::Normal;
                } else if byte == 0x1b {
                    self.state = State::OscEscape;
                } else {
                    self.state = State::Osc;
                }
            }
            State::OscEscape => {
                if byte == b'\\' || byte == 0x07 || byte == 0x9c {
                    // ST or BEL terminates OSC.
                    self.state = State::Normal;
                } else {
                    self.sequence_len += 1;
                    if self.sequence_len > MAX_CONTROL_SEQUENCE_BYTES {
                        self.dirty = true;
                        self.state = State::Normal;
                    } else {
                        self.state = State::Osc;
                    }
                }
            }
            State::StringSequence => {
                self.sequence_len += 1;
                if self.sequence_len > MAX_CONTROL_SEQUENCE_BYTES {
                    self.dirty = true;
                    self.state = State::Normal;
                } else if byte == 0x1b {
                    self.state = State::StringSequenceEscape;
                } else if byte == 0x07 || byte == 0x9c {
                    self.state = State::Normal;
                } else {
                    self.state = State::StringSequence;
                }
            }
            State::StringSequenceEscape => {
                if byte == b'\\' || byte == 0x07 || byte == 0x9c {
                    self.state = State::Normal;
                } else {
                    self.sequence_len += 1;
                    if self.sequence_len > MAX_CONTROL_SEQUENCE_BYTES {
                        self.dirty = true;
                        self.state = State::Normal;
                    } else {
                        self.state = State::StringSequence;
                    }
                }
            }
            State::Mouse(remaining) => {
                self.state = if remaining <= 1 {
                    State::Normal
                } else {
                    State::Mouse(remaining - 1)
                };
            }
            State::Csi(mut parameters) => {
                parameters.push(byte);
                if (0x40..=0x7e).contains(&byte) {
                    let params = &parameters[..parameters.len() - 1];
                    match byte {
                        b'~' if params == b"200" => {
                            // A paste into a non-empty line may land at an
                            // unknown cursor position; keep the mirror unusable.
                            if !self.bytes.is_empty() {
                                self.dirty = true;
                            }
                            self.state = State::Paste;
                            self.paste.clear();
                        }
                        b'~' if params == b"201" => {
                            self.state = State::Normal;
                        }
                        // xterm modifyOtherKeys reports, e.g. CSI 27;1;13~.
                        b'~' if params.starts_with(b"27;") => {
                            self.feed_modified_key(params);
                            self.state = State::Normal;
                        }
                        // Terminal replies to CSI queries (cursor position,
                        // device attributes, keyboard mode, window size,
                        // focus, mode reports, cursor style, mouse) are not
                        // keystrokes.
                        b'R' if is_cursor_position_report(params) => {
                            self.state = State::Normal;
                        }
                        b'n' if !params.is_empty() && params.iter().all(u8::is_ascii_digit) => {
                            self.state = State::Normal;
                        }
                        b'c' if params.first() == Some(&b'?') => {
                            self.state = State::Normal;
                        }
                        b'u' if matches!(params.first(), Some(b'?') | Some(b'>') | Some(b'=')) => {
                            self.state = State::Normal;
                        }
                        b't' => {
                            self.state = State::Normal;
                        }
                        b'I' | b'O' if params.is_empty() => {
                            self.state = State::Normal;
                        }
                        b'y' => {
                            // DECRPM / mode status report.
                            self.state = State::Normal;
                        }
                        b'q' if params.contains(&b' ') => {
                            // DECSCUSR cursor-style report.
                            self.state = State::Normal;
                        }
                        b'M' if params.is_empty() => {
                            // X10 mouse report: three payload bytes follow.
                            self.state = State::Mouse(3);
                        }
                        b'M' | b'm' if params.first() == Some(&b'<') => {
                            // SGR mouse report.
                            self.state = State::Normal;
                        }
                        // Kitty keyboard protocol: keys such as Enter,
                        // Backspace, Ctrl+U and Shift+Tab arrive as CSI-u.
                        b'u' => {
                            self.feed_kitty_key(params);
                            self.state = State::Normal;
                        }
                        // Legacy Shift+Tab cycles modes in many TUIs; it does
                        // not edit the input buffer.
                        b'Z' if params.is_empty() => {
                            self.state = State::Normal;
                        }
                        _ => {
                            self.dirty = true;
                            self.state = State::Normal;
                        }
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
            b']' => {
                self.sequence_len = 0;
                self.state = State::OscStart;
            }
            b'P' | b'_' | b'^' => {
                self.sequence_len = 0;
                self.state = State::StringSequence;
            }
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

    /// Handles Kitty keyboard protocol reports (`CSI codepoint;mods[:event] u`).
    /// Modern TUIs such as Claude Code use them for Enter, Backspace, Ctrl+U
    /// and Shift+Tab, which otherwise look like unknown escape sequences.
    fn feed_kitty_key(&mut self, params: &[u8]) {
        let mut fields = params.split(|byte| *byte == b';');
        let Some(codepoint) = fields.next().and_then(parse_decimal) else {
            self.dirty = true;
            return;
        };

        let mut modifiers = 1u32;
        let mut event = 1u32;
        if let Some(field) = fields.next() {
            let mut parts = field.split(|byte| *byte == b':');
            if let Some(value) = parts.next().filter(|value| !value.is_empty()) {
                let Some(parsed) = parse_decimal(value) else {
                    self.dirty = true;
                    return;
                };
                modifiers = parsed;
            }
            if let Some(value) = parts.next() {
                event = parse_decimal(value).unwrap_or(1);
            }
        }

        // 3 = key release. The matching press already updated the mirror.
        if event == 3 {
            return;
        }

        let modifiers = modifiers.saturating_sub(1);
        let shift = modifiers & 1 != 0;
        let alt = modifiers & 2 != 0;
        let ctrl = modifiers & 4 != 0;

        match codepoint {
            // Enter submits the prompt; Shift/Alt+Enter inserts a newline.
            10 | 13 => {
                if shift || alt {
                    self.bytes.push(b'\n');
                } else {
                    self.bytes.clear();
                    self.dirty = false;
                }
            }
            // Backspace.
            8 | 127 => self.pop_char(),
            // Ctrl+U clears the line. Some terminals report NAK (21) instead
            // of the Unicode codepoint for the key.
            21 | 117 if ctrl || codepoint == 21 => {
                self.bytes.clear();
                self.dirty = false;
            }
            // Ctrl+W deletes a word.
            23 | 119 if ctrl || codepoint == 23 => {
                if !self.dirty {
                    self.pop_word();
                }
            }
            // Ctrl+C clears/cancels the current input.
            3 | 99 if ctrl || codepoint == 3 => {
                self.bytes.clear();
                self.dirty = false;
            }
            // Shift+Tab cycles modes without editing the buffer.
            9 if shift => {}
            // Plain Tab triggers completion; the buffer is no longer known.
            9 => self.dirty = true,
            // Any other functional key (arrows, Home/End, Delete, ...) may
            // move the cursor or edit the buffer in ways we do not mirror.
            _ => self.dirty = true,
        }
    }

    /// Handles xterm modifyOtherKeys reports (`CSI 27;mods;codepoint~`).
    fn feed_modified_key(&mut self, params: &[u8]) {
        let mut fields = params.split(|byte| *byte == b';');
        if fields.next() != Some(&b"27"[..]) {
            self.dirty = true;
            return;
        }
        let Some(modifiers) = fields.next().and_then(parse_decimal) else {
            self.dirty = true;
            return;
        };
        let Some(codepoint) = fields.next().and_then(parse_decimal) else {
            self.dirty = true;
            return;
        };

        let modifiers = modifiers.saturating_sub(1);
        let shift = modifiers & 1 != 0;
        let alt = modifiers & 2 != 0;
        let ctrl = modifiers & 4 != 0;

        match codepoint {
            10 | 13 => {
                if shift || alt {
                    self.bytes.push(b'\n');
                } else {
                    self.bytes.clear();
                    self.dirty = false;
                }
            }
            8 | 127 => self.pop_char(),
            21 | 117 if ctrl || codepoint == 21 => {
                self.bytes.clear();
                self.dirty = false;
            }
            23 | 119 if ctrl || codepoint == 23 => {
                if !self.dirty {
                    self.pop_word();
                }
            }
            3 | 99 if ctrl || codepoint == 3 => {
                self.bytes.clear();
                self.dirty = false;
            }
            9 if shift => {}
            9 => self.dirty = true,
            _ => self.dirty = true,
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

/// True when `bytes` is exactly a plain Enter key press (raw CR/LF or a
/// non-modified Kitty CSI-u report). Shift/Alt+Enter insert newlines and are
/// deliberately excluded.
pub fn is_plain_enter(bytes: &[u8]) -> bool {
    if bytes == b"\r" || bytes == b"\n" {
        return true;
    }
    // xterm modifyOtherKeys: CSI 27;modifiers;codepoint~
    if let Some(params) = bytes
        .strip_prefix(b"\x1b[27;")
        .and_then(|rest| rest.strip_suffix(b"~"))
    {
        let mut fields = params.split(|byte| *byte == b';');
        let Some(modifiers) = fields.next().and_then(parse_decimal) else {
            return false;
        };
        let Some(codepoint) = fields.next().and_then(parse_decimal) else {
            return false;
        };
        return codepoint == 13 && (modifiers.saturating_sub(1) & 0b11) == 0;
    }
    let Some(params) = bytes
        .strip_prefix(b"\x1b[")
        .and_then(|rest| rest.strip_suffix(b"u"))
    else {
        return false;
    };
    let mut fields = params.split(|byte| *byte == b';');
    if fields.next().and_then(parse_decimal) != Some(13) {
        return false;
    }
    let Some(modifier_field) = fields.next() else {
        return true;
    };
    let mut modifier_parts = modifier_field.split(|byte| *byte == b':');
    let Some(modifiers) = modifier_parts.next().and_then(parse_decimal) else {
        return false;
    };
    if modifier_parts
        .next()
        .and_then(parse_decimal)
        .is_some_and(|event| event == 3)
    {
        // Key release.
        return false;
    }
    modifiers.saturating_sub(1) == 0
}

fn is_cursor_position_report(params: &[u8]) -> bool {
    !params.is_empty()
        && params
            .iter()
            .all(|byte| byte.is_ascii_digit() || *byte == b';')
        && params.contains(&b';')
}

fn parse_decimal(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    bytes.iter().try_fold(0u32, |value, &byte| {
        if !byte.is_ascii_digit() {
            return None;
        }
        value.checked_mul(10)?.checked_add(u32::from(byte - b'0'))
    })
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

    #[test]
    fn kitty_enter_submits_and_clears_the_draft() {
        let mut tracker = InputTracker::default();
        tracker.feed("你好".as_bytes(), 1);
        assert!(draft(&tracker).available);
        tracker.feed(b"\x1b[13u", 2);
        assert_eq!(draft(&tracker).draft, "");
        assert!(!draft(&tracker).available);
    }

    #[test]
    fn kitty_shift_enter_inserts_a_newline() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"line one", 1);
        tracker.feed(b"\x1b[13;2u", 2);
        tracker.feed(b"line two", 3);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "line one\nline two");
        assert!(snapshot.available);
    }

    #[test]
    fn shift_tab_does_not_dirty_the_draft() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        tracker.feed(b"\x1b[Z", 2);
        let legacy = draft(&tracker);
        assert!(legacy.available);
        assert_eq!(legacy.draft, "draft");

        tracker.feed(b"\x1b[9;2u", 3);
        let kitty = draft(&tracker);
        assert!(kitty.available);
        assert_eq!(kitty.draft, "draft");
    }

    #[test]
    fn kitty_backspace_and_ctrl_u_are_tracked() {
        let mut tracker = InputTracker::default();
        tracker.feed("你好".as_bytes(), 1);
        tracker.feed(b"\x1b[127u", 2);
        assert_eq!(draft(&tracker).draft, "你");
        tracker.feed(b"\x1b[117;5u", 3);
        assert_eq!(draft(&tracker).draft, "");
        assert!(!draft(&tracker).available);
    }

    #[test]
    fn kitty_release_events_do_not_change_the_draft() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        tracker.feed(b"\x1b[127;1:3u", 2);
        assert_eq!(draft(&tracker).draft, "draft");
        assert!(draft(&tracker).available);
    }

    #[test]
    fn osc_terminal_responses_do_not_pollute_the_draft() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"\x1b]11;rgb:ffff/ffff/ffff\x07", 1);
        tracker.feed("深度阅读当前项目".as_bytes(), 2);
        let bel = draft(&tracker);
        assert_eq!(bel.draft, "深度阅读当前项目");
        assert!(bel.available);

        tracker.feed(b"\x1b]10;rgb:0000/0000/0000\x1b\\", 3);
        let st = draft(&tracker);
        assert_eq!(st.draft, "深度阅读当前项目");
        assert!(st.available);
    }

    #[test]
    fn csi_terminal_responses_do_not_dirty_the_draft() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        tracker.feed(b"\x1b[12;40R", 2); // cursor position report
        tracker.feed(b"\x1b[?2004;1u", 3); // keyboard mode report
        tracker.feed(b"\x1b[?62;c", 4); // device attributes
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "draft");
        assert!(snapshot.available);
    }

    #[test]
    fn alt_bracket_is_not_mistaken_for_an_osc_response() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"\x1b]x", 1);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "x");
        assert!(!snapshot.available);
    }

    #[test]
    fn detects_plain_enter_sequences() {
        assert!(is_plain_enter(b"\r"));
        assert!(is_plain_enter(b"\x1b[13u"));
        assert!(is_plain_enter(b"\x1b[13;1u"));
        assert!(is_plain_enter(b"\x1b[13;1:1u"));
        assert!(is_plain_enter(b"\x1b[27;1;13~"));
        assert!(!is_plain_enter(b"\x1b[13;2u")); // Shift+Enter
        assert!(!is_plain_enter(b"\x1b[13;3u")); // Alt+Enter
        assert!(!is_plain_enter(b"\x1b[13;1:3u")); // release
        assert!(!is_plain_enter(b"\x1b[130u")); // different codepoint
        assert!(!is_plain_enter(b"\x1b[27;2;13~")); // Shift+Enter
        assert!(!is_plain_enter(b"hello\r"));
        assert!(!is_plain_enter(b"\x1b[13uhello"));
    }

    #[test]
    fn terminal_mode_and_mouse_reports_are_ignored() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        tracker.feed(b"\x1b[?2004;1$y", 2); // DECRPM
        tracker.feed(b"\x1b[<0;10;20M", 3); // SGR mouse
        tracker.feed(b"\x1b[M !", 4); // X10 mouse + partial payload
        tracker.feed(b"!", 5); // remaining mouse payload
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "draft");
        assert!(snapshot.available);
    }

    #[test]
    fn dcs_and_apc_reports_are_ignored() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        tracker.feed(b"\x1bP+q6d696e6974\x1b\\", 2); // DCS + ST
        tracker.feed(b"\x1b_Gi=1;OK\x1b\\", 3); // APC + ST
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "draft");
        assert!(snapshot.available);
    }

    #[test]
    fn c1_string_terminator_ends_osc() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"\x1b]11;rgb:ffff/ffff/ffff\x9c", 1);
        tracker.feed(b"hello", 2);
        let snapshot = draft(&tracker);
        assert_eq!(snapshot.draft, "hello");
        assert!(snapshot.available);
    }

    #[test]
    fn modify_other_keys_enter_submits() {
        let mut tracker = InputTracker::default();
        tracker.feed(b"draft", 1);
        tracker.feed(b"\x1b[27;1;13~", 2);
        assert_eq!(draft(&tracker).draft, "");
        assert!(!draft(&tracker).available);
    }

    #[test]
    fn kitty_ctrl_u_nak_codepoint_clears() {
        let mut tracker = InputTracker::default();
        tracker.feed("你好".as_bytes(), 1);
        tracker.feed(b"\x1b[21;5u", 2);
        assert_eq!(draft(&tracker).draft, "");
        assert!(!draft(&tracker).available);
    }
}
