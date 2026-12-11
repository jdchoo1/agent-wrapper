use prompt_filter_core::util::truncate_chars;
use prompt_filter_core::{Config, HistoryMessage, PromptFilterError, Result};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarnessKind {
    ClaudeCode,
    Codex,
    DeepSeek,
    Cursor,
    Pi,
    OhMyPi,
    Hermes,
    Generic,
    None,
}

impl HarnessKind {
    pub fn parse(value: &str) -> Result<Self> {
        let normalized = value.trim().to_ascii_lowercase().replace('_', "-");
        match normalized.as_str() {
            "claude" | "claude-code" | "claude-cli" => Ok(Self::ClaudeCode),
            "codex" | "codex-cli" => Ok(Self::Codex),
            "deepseek" | "deepseek-cli" | "deepseek-harness" => Ok(Self::DeepSeek),
            "cursor" => Ok(Self::Cursor),
            "pi" => Ok(Self::Pi),
            "oh-my-pi" | "ohmy pi" | "ohmy-pi" => Ok(Self::OhMyPi),
            "hermes" => Ok(Self::Hermes),
            "generic" => Ok(Self::Generic),
            "none" | "off" => Ok(Self::None),
            other => Err(PromptFilterError::InvalidInput(format!(
                "unknown harness '{other}'; supported: claude-code, codex, deepseek, cursor, pi, oh-my-pi, hermes, generic, none"
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::DeepSeek => "deepseek",
            Self::Cursor => "cursor",
            Self::Pi => "pi",
            Self::OhMyPi => "oh-my-pi",
            Self::Hermes => "hermes",
            Self::Generic => "generic",
            Self::None => "none",
        }
    }

    pub fn supports_native_session(self) -> bool {
        matches!(
            self,
            Self::ClaudeCode
                | Self::Codex
                | Self::DeepSeek
                | Self::Hermes
                | Self::Pi
                | Self::OhMyPi
        )
    }
}

#[derive(Debug, Clone)]
pub struct HarnessContext {
    pub kind: HarnessKind,
    pub messages: Vec<HistoryMessage>,
    pub source: Option<PathBuf>,
    pub warning: Option<String>,
}

pub fn read_session(kind: HarnessKind, config: &Config, cwd: &Path) -> Result<HarnessContext> {
    if kind == HarnessKind::None {
        return Ok(HarnessContext {
            kind,
            messages: Vec::new(),
            source: None,
            warning: None,
        });
    }

    let candidate = match kind {
        HarnessKind::ClaudeCode => claude_session_file(config, cwd),
        HarnessKind::Codex => configured_or_default(
            config.harness.codex_session_path.as_deref(),
            &[".codex/sessions"],
        ),
        HarnessKind::DeepSeek => configured_or_default(
            config.harness.deepseek_session_path.as_deref(),
            &[".deepseek/sessions", ".deepseek/history"],
        ),
        HarnessKind::Hermes => configured_or_default(
            config.harness.hermes_session_path.as_deref(),
            &[".hermes/sessions", ".hermes"],
        ),
        HarnessKind::Pi => configured_or_default(
            config.harness.pi_session_path.as_deref(),
            &[".pi/sessions", ".pi"],
        ),
        HarnessKind::OhMyPi => configured_or_default(
            config.harness.pi_session_path.as_deref(),
            &[".oh-my-pi/sessions", ".oh-my-pi"],
        ),
        HarnessKind::Cursor => config
            .harness
            .cursor_session_path
            .as_deref()
            .and_then(|path| newest_session_file(&expand_home(path))),
        HarnessKind::Generic | HarnessKind::None => None,
    };

    let Some(path) = candidate else {
        return Ok(HarnessContext {
            kind,
            messages: Vec::new(),
            source: None,
            warning: Some(format!(
                "no {} session found; continuing without prior context",
                kind.as_str()
            )),
        });
    };

    match parse_session_file(&path) {
        Ok(messages) if messages.is_empty() => Ok(HarnessContext {
            kind,
            messages,
            source: Some(path.clone()),
            warning: Some(format!(
                "session {} contained no readable user/assistant messages; continuing without context",
                path.display()
            )),
        }),
        Ok(messages) => Ok(HarnessContext {
            kind,
            messages,
            source: Some(path),
            warning: None,
        }),
        Err(error) => Ok(HarnessContext {
            kind,
            messages: Vec::new(),
            source: Some(path),
            warning: Some(format!(
                "could not parse the agent session; continuing without prior context ({error})"
            )),
        }),
    }
}

fn claude_session_file(config: &Config, cwd: &Path) -> Option<PathBuf> {
    if let Some(path) = config.harness.claude_code_session_path.as_deref() {
        return newest_session_file(&expand_home(path));
    }

    let projects = dirs::home_dir()?.join(".claude").join("projects");
    let encoded = encode_claude_project_path(cwd);
    let exact = projects.join(&encoded);
    if exact.is_dir() {
        return newest_session_file(&exact);
    }

    let last_component = cwd
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if last_component.is_empty() {
        return None;
    }

    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in fs::read_dir(&projects).ok()?.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !name.contains(&last_component) {
            continue;
        }
        if let Some(file) = newest_session_file(&path) {
            let modified = file
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            if best
                .as_ref()
                .map(|(time, _)| modified > *time)
                .unwrap_or(true)
            {
                best = Some((modified, file));
            }
        }
    }
    best.map(|(_, path)| path)
}

fn encode_claude_project_path(cwd: &Path) -> String {
    cwd.to_string_lossy()
        .replace(['/', '\\', ':'], "-")
        .trim_end_matches('-')
        .to_string()
}

fn configured_or_default(configured: Option<&str>, defaults: &[&str]) -> Option<PathBuf> {
    if let Some(path) = configured {
        return newest_session_file(&expand_home(path));
    }
    for relative in defaults {
        if let Some(home) = dirs::home_dir() {
            let path = home.join(relative);
            if let Some(file) = newest_session_file(&path) {
                return Some(file);
            }
        }
    }
    None
}

fn expand_home(value: &str) -> PathBuf {
    let trimmed = value.trim();
    if trimmed == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from(trimmed));
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

fn newest_session_file(path: &Path) -> Option<PathBuf> {
    if path.is_file() {
        return Some(path.to_path_buf());
    }
    if !path.is_dir() {
        return None;
    }

    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in WalkDir::new(path)
        .max_depth(8)
        .into_iter()
        .filter_map(std::result::Result::ok)
        .take(20_000)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let candidate = entry.path();
        let extension = candidate
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if !matches!(extension, "jsonl" | "json") {
            continue;
        }
        let modified = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        if best
            .as_ref()
            .map(|(time, _)| modified > *time)
            .unwrap_or(true)
        {
            best = Some((modified, candidate.to_path_buf()));
        }
    }
    best.map(|(_, path)| path)
}

pub fn parse_session_file(path: &Path) -> Result<Vec<HistoryMessage>> {
    let contents = fs::read_to_string(path).map_err(|e| PromptFilterError::io(path, e))?;
    let trimmed = contents.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }

    let mut messages = Vec::new();
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        walk_value(&value, &mut messages);
    } else {
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Ok(value) = serde_json::from_str::<Value>(line) {
                walk_value(&value, &mut messages);
            }
        }
    }

    dedupe_consecutive(&mut messages);
    if messages.len() > 40 {
        messages = messages.split_off(messages.len() - 40);
    }
    for message in &mut messages {
        message.content = truncate_chars(&message.content, 8_000);
    }
    Ok(messages)
}

fn walk_value(value: &Value, messages: &mut Vec<HistoryMessage>) {
    match value {
        Value::Array(items) => {
            for item in items {
                walk_value(item, messages);
            }
        }
        Value::Object(object) => {
            if let Some(message) = direct_message(object) {
                messages.push(message);
                return;
            }

            // Codex event messages use `{type:"event_msg", payload:{type:"user_message", message:"..."}}`.
            if let Some(kind) = object.get("type").and_then(Value::as_str) {
                let role = match kind {
                    "user_message" | "human" | "user" => Some("user"),
                    "agent_message" | "assistant_message" | "assistant" => Some("assistant"),
                    _ => None,
                };
                if let Some(role) = role {
                    if let Some(text) = object.get("message").and_then(content_to_text) {
                        let text = text.trim();
                        if !text.is_empty() {
                            messages.push(HistoryMessage::new(role, text));
                            return;
                        }
                    }
                }
            }

            let mut handled = false;
            for key in [
                "payload", "message", "item", "data", "response", "request", "content",
            ] {
                if let Some(child) = object.get(key) {
                    // `content` is only a message container for event-style records;
                    // walking plain content arrays here would duplicate the parent.
                    if key == "content" && object.contains_key("role") {
                        continue;
                    }
                    walk_value(child, messages);
                    handled = true;
                }
            }
            if !handled {
                for child in object.values() {
                    if child.is_object() || child.is_array() {
                        walk_value(child, messages);
                    }
                }
            }
        }
        _ => {}
    }
}

fn direct_message(object: &serde_json::Map<String, Value>) -> Option<HistoryMessage> {
    let role = object
        .get("role")
        .and_then(Value::as_str)
        .or_else(|| object.get("speaker").and_then(Value::as_str))?;
    let role = normalize_role(role)?;
    let content = object
        .get("content")
        .and_then(content_to_text)
        .or_else(|| object.get("text").and_then(content_to_text))?;
    let content = content.trim();
    if content.is_empty() {
        return None;
    }
    Some(HistoryMessage::new(role, content))
}

fn normalize_role(role: &str) -> Option<&'static str> {
    match role.trim().to_ascii_lowercase().as_str() {
        "user" | "human" | "input" => Some("user"),
        "assistant" | "ai" | "agent" | "output" => Some("assistant"),
        _ => None,
    }
}

fn content_to_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Array(items) => {
            let mut parts = Vec::new();
            for item in items {
                if let Value::String(text) = item {
                    parts.push(text.clone());
                    continue;
                }
                if let Value::Object(object) = item {
                    let block_type = object
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    if matches!(block_type, "tool_use" | "tool_result" | "image") {
                        continue;
                    }
                    if let Some(text) = object
                        .get("text")
                        .and_then(Value::as_str)
                        .or_else(|| object.get("input_text").and_then(Value::as_str))
                        .or_else(|| object.get("output_text").and_then(Value::as_str))
                    {
                        parts.push(text.to_string());
                    } else if let Some(text) = object.get("content").and_then(content_to_text) {
                        parts.push(text);
                    }
                }
            }
            if parts.is_empty() {
                None
            } else {
                Some(parts.join("\n"))
            }
        }
        Value::Object(object) => object
            .get("text")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .or_else(|| object.get("content").and_then(content_to_text)),
        _ => None,
    }
}

fn dedupe_consecutive(messages: &mut Vec<HistoryMessage>) {
    let mut deduped: Vec<HistoryMessage> = Vec::with_capacity(messages.len());
    for message in messages.drain(..) {
        if deduped
            .last()
            .map(|previous| previous.role == message.role && previous.content == message.content)
            .unwrap_or(false)
        {
            continue;
        }
        deduped.push(message);
    }
    *messages = deduped;
}

#[cfg(test)]
mod tests {
    use super::*;
    use prompt_filter_core::util::new_id;

    fn write_temp(contents: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("prompt-filter-session-{}.jsonl", new_id("test")));
        fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn parses_claude_jsonl() {
        let path = write_temp(
            r#"{"type":"user","message":{"role":"user","content":[{"type":"text","text":"帮我加登录"}]}}
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"好的，需要 JWT 吗？"}]}}
{"type":"user","message":{"role":"user","content":"要 JWT"}}"#,
        );
        let messages = parse_session_file(&path).unwrap();
        assert_eq!(messages.len(), 3);
        assert_eq!(messages[0].role, "user");
        assert!(messages[0].content.contains("登录"));
        assert_eq!(messages[2].content, "要 JWT");
        fs::remove_file(path).ok();
    }

    #[test]
    fn parses_codex_event_and_response_items() {
        let path = write_temp(
            r#"{"type":"event_msg","payload":{"type":"user_message","message":"先读代码"}}
{"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"已读取"}]}}"#,
        );
        let messages = parse_session_file(&path).unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "先读代码");
        assert_eq!(messages[1].content, "已读取");
        fs::remove_file(path).ok();
    }

    #[test]
    fn skips_tool_blocks() {
        let path = write_temp(
            r#"{"role":"user","content":[{"type":"text","text":"visible"},{"type":"tool_use","name":"x"}]}"#,
        );
        let messages = parse_session_file(&path).unwrap();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].content, "visible");
        fs::remove_file(path).ok();
    }

    #[test]
    fn dedupes_consecutive_duplicates() {
        let path = write_temp(
            r#"{"role":"user","content":"same"}
{"role":"user","content":"same"}
{"role":"assistant","content":"other"}"#,
        );
        let messages = parse_session_file(&path).unwrap();
        assert_eq!(messages.len(), 2);
        fs::remove_file(path).ok();
    }

    #[test]
    fn parses_harness_names() {
        assert_eq!(
            HarnessKind::parse("claude-code").unwrap(),
            HarnessKind::ClaudeCode
        );
        assert_eq!(HarnessKind::parse("codex").unwrap(), HarnessKind::Codex);
        assert!(HarnessKind::parse("unknown").is_err());
    }
}
