use agent_wrapper_core::session::SessionRecord;
use agent_wrapper_core::{home_dir, truncate_chars};
use serde_json::Value;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;

const TRANSCRIPT_TAIL_BYTES: u64 = 512 * 1024;
const MAX_CONTEXT_CHARS: usize = 6000;
const MAX_CONVERSATION_CHARS: usize = 4500;
const MAX_MESSAGE_CHARS: usize = 1400;
const MAX_MESSAGES: usize = 8;

/// Builds the optional context that is handed to the enhancement model.
///
/// Every terminal session gets project-level context (cwd, git branch and a
/// short status). Claude Code sessions additionally get the tail of their
/// transcript when it can be located. Other agents are deliberately generic;
/// adding a transcript adapter should not change the terminal integration.
pub fn build_context(record: &SessionRecord) -> Option<String> {
    let mut sections = Vec::new();
    sections.push(project_context(record));

    if record.agent == "claude" {
        if let Some(path) = locate_claude_transcript(record) {
            if let Some(conversation) = recent_conversation(&path) {
                sections.push(conversation);
            }
        }
    }

    let context = sections
        .into_iter()
        .filter(|section| !section.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if context.trim().is_empty() {
        None
    } else {
        Some(truncate_chars(&context, MAX_CONTEXT_CHARS))
    }
}

fn project_context(record: &SessionRecord) -> String {
    let mut lines = vec![
        format!("Active agent: {}", record.agent),
        format!("Working directory: {}", record.cwd),
    ];
    if let Some(branch) = git_output(&record.cwd, &["rev-parse", "--abbrev-ref", "HEAD"]) {
        lines.push(format!("Git branch: {branch}"));
    }
    if let Some(commit) = git_output(&record.cwd, &["log", "-1", "--format=%s"]) {
        lines.push(format!("Latest commit: {commit}"));
    }
    if let Some(status) = git_output(&record.cwd, &["status", "--short", "--untracked-files=no"]) {
        let status = truncate_chars(&status, 1600);
        if !status.is_empty() {
            lines.push(format!("Changed files:\n{status}"));
        }
    }
    lines.join("\n")
}

fn git_output(cwd: &str, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(args)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn locate_claude_transcript(record: &SessionRecord) -> Option<PathBuf> {
    if let Some(path) = record.transcript_path.as_deref() {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }

    let home = home_dir().ok()?;
    let projects = home.join(".claude").join("projects");
    let session_id = record
        .transcript_path
        .as_deref()
        .and_then(|path| Path::new(path).file_stem())
        .and_then(|value| value.to_str())
        .unwrap_or(&record.id);

    // The transcript directory encodes the cwd in a lossy way. Searching by the
    // unique session filename is more reliable than reproducing that encoding.
    if let Ok(entries) = std::fs::read_dir(&projects) {
        for entry in entries.flatten() {
            let candidate = entry.path().join(format!("{session_id}.jsonl"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // Claude was started with --continue or a flag that does not expose an ID.
    // In that case the newest transcript for this cwd is the best available
    // guess.
    let encoded: String = record
        .cwd
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect();
    let dir = projects.join(encoded);
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("jsonl") {
                continue;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let Ok(modified) = metadata.modified() else {
                continue;
            };
            if modified
                < std::time::UNIX_EPOCH + std::time::Duration::from_millis(record.started_at)
            {
                continue;
            }
            if newest.as_ref().is_none_or(|(time, _)| modified > *time) {
                newest = Some((modified, path));
            }
        }
    }
    newest.map(|(_, path)| path)
}

fn recent_conversation(path: &Path) -> Option<String> {
    let text = read_tail(path, TRANSCRIPT_TAIL_BYTES)?;
    let messages = parse_transcript_messages(&text);
    if messages.is_empty() {
        return None;
    }

    let mut selected = Vec::new();
    let mut used = 0;
    for (role, content) in messages.into_iter().rev().take(MAX_MESSAGES) {
        let content = truncate_chars(&content, MAX_MESSAGE_CHARS);
        let cost = content.chars().count() + role.len() + 4;
        if used + cost > MAX_CONVERSATION_CHARS && !selected.is_empty() {
            break;
        }
        used += cost;
        selected.push((role, content));
    }
    selected.reverse();
    if selected.is_empty() {
        return None;
    }

    let mut out = String::from("Recent agent conversation:");
    for (role, content) in selected {
        out.push_str("\n\n");
        out.push_str(&role);
        out.push_str(": ");
        out.push_str(&content);
    }
    Some(out)
}

fn parse_transcript_messages(contents: &str) -> Vec<(String, String)> {
    let mut messages = Vec::new();
    for line in contents.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(message) = value.get("message") else {
            continue;
        };
        let role = message
            .get("role")
            .and_then(Value::as_str)
            .or_else(|| value.get("type").and_then(Value::as_str));
        let Some(role) = role.filter(|role| *role == "user" || *role == "assistant") else {
            continue;
        };
        let Some(content) = message.get("content") else {
            continue;
        };
        let text = match content {
            Value::String(text) => text.clone(),
            Value::Array(blocks) => blocks
                .iter()
                .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => continue,
        };
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        messages.push((
            if role == "user" { "User" } else { "Assistant" }.to_string(),
            text.to_string(),
        ));
    }
    messages
}

fn read_tail(path: &Path, max_bytes: u64) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = length.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if start > 0 {
        if let Some(newline) = text.find('\n') {
            text.drain(..=newline);
        }
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_text_blocks_and_skips_tool_results() {
        let contents = concat!(
            "{\"message\":{\"role\":\"user\",\"content\":\"hello\"}}\n",
            "{\"message\":{\"role\":\"assistant\",\"content\":[",
            "{\"type\":\"thinking\",\"thinking\":\"hidden\"},",
            "{\"type\":\"text\",\"text\":\"hi there\"}]}}\n",
            "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":[",
            "{\"type\":\"tool_result\",\"content\":\"skip me\"}]}}\n"
        );
        let messages = parse_transcript_messages(contents);
        assert_eq!(
            messages,
            vec![
                ("User".to_string(), "hello".to_string()),
                ("Assistant".to_string(), "hi there".to_string())
            ]
        );
    }

    #[test]
    fn ignores_non_message_records() {
        let contents = concat!(
            "{\"type\":\"api-request\",\"params\":{}}\n",
            "{\"type\":\"summary\",\"summary\":\"not a message\"}\n"
        );
        assert!(parse_transcript_messages(contents).is_empty());
    }
}
