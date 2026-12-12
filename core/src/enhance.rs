use crate::config::{Config, EnhanceMode};
use crate::error::{AgentWrapperError, Result};
use crate::meta_prompt::{build_system_prompt, build_user_prompt};
use crate::model::{ChatMessage, ChatOptions, ModelClient};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Candidate {
    pub label: String,
    pub content: String,
}

pub fn enhance(
    client: &ModelClient,
    config: &Config,
    mode: EnhanceMode,
    draft: &str,
) -> Result<Vec<Candidate>> {
    enhance_with_context(client, config, mode, draft, None)
}

pub fn enhance_with_context(
    client: &ModelClient,
    config: &Config,
    mode: EnhanceMode,
    draft: &str,
    context: Option<&str>,
) -> Result<Vec<Candidate>> {
    if draft.trim().is_empty() {
        return Err(AgentWrapperError::InvalidInput(
            "draft must not be empty".into(),
        ));
    }

    let count = config.general.candidate_count.clamp(1, 9);
    let system = build_system_prompt(mode, count);
    let user = build_user_prompt(draft, context);
    let max_tokens = (600 + count as u32 * 1200).min(8000);
    let response = client.chat_messages(
        &[
            ChatMessage::new("system", system),
            ChatMessage::new("user", user),
        ],
        ChatOptions {
            model: Some(config.model.model.clone()),
            temperature: config.model.temperature,
            max_tokens: Some(max_tokens),
        },
    )?;

    let candidates = parse_candidates(&response, count)?;
    if candidates.is_empty() {
        return Err(AgentWrapperError::NoCandidates);
    }
    Ok(candidates)
}

const CANDIDATE_MARKER: &str = "@@CANDIDATE@@";
const END_MARKER: &str = "@@END@@";

pub fn parse_candidates(content: &str, count: usize) -> Result<Vec<Candidate>> {
    let marked = candidates_from_markers(content);
    if !marked.is_empty() {
        return Ok(marked.into_iter().take(count).collect());
    }

    let mut best: Vec<Candidate> = Vec::new();

    for candidate in json_candidates(content) {
        if let Ok(value) = serde_json::from_str::<Value>(&candidate) {
            let parsed = candidates_from_value(&value);
            if parsed.len() > best.len() {
                best = parsed;
            }
            if best.len() >= count {
                break;
            }
        }
    }

    // Some local models put several `label`/`content` pairs inside a single
    // object, so serde keeps only the last duplicate key. Recover every pair.
    if best.len() < count {
        let pairs = candidates_from_labeled_pairs(content);
        if pairs.len() > best.len() {
            best = pairs;
        }
    }

    if !best.is_empty() {
        return Ok(best.into_iter().take(count).collect());
    }

    // Fallback for models that ignore the JSON contract but still emit a clear
    // numbered list of complete prompts.
    let fallback = candidates_from_numbered_text(content);
    if !fallback.is_empty() {
        return Ok(fallback.into_iter().take(count).collect());
    }

    Err(AgentWrapperError::Other(
        "model did not return candidates in a supported format".into(),
    ))
}

fn json_candidates(content: &str) -> Vec<String> {
    let mut candidates = vec![content.trim().to_string()];

    let mut rest = content;
    while let Some(start) = rest.find("```") {
        let after = &rest[start + 3..];
        let after = after.strip_prefix("json").unwrap_or(after);
        let after = after.strip_prefix('\n').unwrap_or(after);
        let end = after.find("```").unwrap_or(after.len());
        candidates.push(after[..end].trim().to_string());
        rest = &after[end..];
        if rest.is_empty() {
            break;
        }
    }

    for (index, character) in content.char_indices() {
        if character == '{' || character == '[' {
            if let Some(end) = balanced_end(&content[index..], character) {
                candidates.push(content[index..index + end].to_string());
            }
        }
    }
    candidates
}

fn balanced_end(text: &str, open: char) -> Option<usize> {
    let close = match open {
        '{' => '}',
        '[' => ']',
        _ => return None,
    };
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for (index, character) in text.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
            continue;
        }
        match character {
            '"' => in_string = true,
            value if value == open => depth += 1,
            value if value == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + character.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

fn candidates_from_value(value: &Value) -> Vec<Candidate> {
    let items = if let Some(array) = value.as_array() {
        array.as_slice()
    } else if let Some(candidates) = value.get("candidates").and_then(Value::as_array) {
        candidates.as_slice()
    } else {
        return candidate_from_value(value, 0).into_iter().collect();
    };

    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| candidate_from_value(item, index))
        .collect()
}

fn candidate_from_value(value: &Value, index: usize) -> Option<Candidate> {
    if let Some(content) = value.as_str() {
        let content = content.trim();
        if content.is_empty() {
            return None;
        }
        return Some(Candidate {
            label: format!("方案 {}", index + 1),
            content: content.to_string(),
        });
    }

    let object = value.as_object()?;
    let content = object
        .get("content")
        .or_else(|| object.get("prompt"))
        .or_else(|| object.get("text"))
        .and_then(Value::as_str)?
        .trim();
    if content.is_empty() {
        return None;
    }
    let label = object
        .get("label")
        .or_else(|| object.get("name"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|label| !label.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("方案 {}", index + 1));
    Some(Candidate {
        label,
        content: content.to_string(),
    })
}

fn candidates_from_markers(content: &str) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    let mut current: Option<(String, Vec<&str>)> = None;

    for line in content.lines() {
        let trimmed = line.trim();
        let upper = trimmed.to_ascii_uppercase();

        if upper.starts_with(CANDIDATE_MARKER) {
            push_marker_candidate(&mut candidates, current.take());
            let label = trimmed[CANDIDATE_MARKER.len()..]
                .trim()
                .trim_matches([':', '：'])
                .trim()
                .to_string();
            let label = if label.is_empty() {
                format!("方案 {}", candidates.len() + 1)
            } else {
                label
            };
            current = Some((label, Vec::new()));
        } else if upper.starts_with(END_MARKER) {
            push_marker_candidate(&mut candidates, current.take());
            break;
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }

    push_marker_candidate(&mut candidates, current);
    candidates
}

fn push_marker_candidate(candidates: &mut Vec<Candidate>, current: Option<(String, Vec<&str>)>) {
    let Some((label, lines)) = current else {
        return;
    };
    let content = lines.join("\n").trim().to_string();
    if !content.is_empty() {
        candidates.push(Candidate { label, content });
    }
}

fn candidates_from_labeled_pairs(content: &str) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    let mut cursor = 0;

    while let Some(offset) = content[cursor..].find("\"label\"") {
        let mut position = cursor + offset + "\"label\"".len();
        position = skip_whitespace(content, position);
        if !content[position..].starts_with(':') {
            cursor = position;
            continue;
        }
        position = skip_whitespace(content, position + 1);
        let Some((label, after_label)) = json_string_at(content, position) else {
            cursor = position;
            continue;
        };

        let Some(offset) = content[after_label..].find("\"content\"") else {
            break;
        };
        let mut position = after_label + offset + "\"content\"".len();
        position = skip_whitespace(content, position);
        if !content[position..].starts_with(':') {
            cursor = position;
            continue;
        }
        position = skip_whitespace(content, position + 1);
        let Some((body, after_body)) = json_string_at(content, position) else {
            cursor = position;
            continue;
        };

        let label = label.trim();
        let body = body.trim();
        if !body.is_empty() {
            candidates.push(Candidate {
                label: if label.is_empty() {
                    format!("方案 {}", candidates.len() + 1)
                } else {
                    label.to_string()
                },
                content: body.to_string(),
            });
        }
        cursor = after_body;
    }

    candidates
}

fn skip_whitespace(text: &str, mut position: usize) -> usize {
    while let Some(character) = text.get(position..).and_then(|rest| rest.chars().next()) {
        if !character.is_whitespace() {
            break;
        }
        position += character.len_utf8();
    }
    position
}

fn json_string_at(text: &str, start: usize) -> Option<(String, usize)> {
    let rest = text.get(start..)?;
    if !rest.starts_with('"') {
        return None;
    }
    let mut escaped = false;
    for (offset, character) in rest.char_indices().skip(1) {
        if escaped {
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if character == '"' {
            let literal = &rest[..offset + 1];
            let value = serde_json::from_str::<String>(literal).ok()?;
            return Some((value, start + offset + 1));
        }
    }
    None
}

fn candidates_from_numbered_text(content: &str) -> Vec<Candidate> {
    let mut candidates = Vec::new();
    let mut current: Option<(String, Vec<&str>)> = None;

    for line in content.lines() {
        let trimmed = line.trim();
        let marker = trimmed
            .strip_prefix('[')
            .and_then(|rest| rest.split_once(']'))
            .map(|(number, rest)| (number.trim(), rest.trim()))
            .or_else(|| {
                trimmed
                    .split_once('.')
                    .filter(|(number, _)| number.chars().all(|ch| ch.is_ascii_digit()))
                    .map(|(number, rest)| (number.trim(), rest.trim()))
            });

        if let Some((number, rest)) = marker {
            if let Some((label, lines)) = current.take() {
                let content = lines.join("\n").trim().to_string();
                if !content.is_empty() {
                    candidates.push(Candidate { label, content });
                }
            }
            let split = rest.split_once('：').or_else(|| rest.split_once(':'));
            let (label_part, first_line) = match split {
                Some((label, content)) => (label, Some(content)),
                None => (rest, None),
            };
            let label = label_part
                .trim_matches(|character| matches!(character, ':' | '：' | '[' | ']' | '【' | '】'))
                .trim()
                .to_string();
            let label = if label.is_empty() {
                format!("方案 {number}")
            } else {
                label
            };
            let mut lines = Vec::new();
            if let Some(first_line) = first_line {
                if !first_line.trim().is_empty() {
                    lines.push(first_line.trim());
                }
            }
            current = Some((label, lines));
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }

    if let Some((label, lines)) = current {
        let content = lines.join("\n").trim().to_string();
        if !content.is_empty() {
            candidates.push(Candidate { label, content });
        }
    }

    candidates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_marker_format() {
        let content = r##"@@CANDIDATE@@ 严谨开发版
# Role: 后端工程师

## Goal
实现登录接口。

@@CANDIDATE@@ 简报版：
先实现最小可用的登录接口。
@@END@@
"##;
        let candidates = parse_candidates(content, 3).unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].label, "严谨开发版");
        assert!(candidates[0].content.contains("## Goal"));
        assert_eq!(candidates[1].label, "简报版");
        assert!(candidates[1].content.contains("最小可用"));
    }

    #[test]
    fn parses_fenced_candidate_json() {
        let content = r##"```json
{"candidates":[
 {"label":"严谨开发版","content":"# Role: 后端工程师\n..."},
 {"label":"简洁版","content":"帮我实现登录接口"}
]}
```"##;
        let candidates = parse_candidates(content, 3).unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].label, "严谨开发版");
        assert!(candidates[1].content.contains("登录"));
    }

    #[test]
    fn parses_plain_array() {
        let content = r#"[
 {"label":"A","content":"prompt A"},
 {"label":"B","content":"prompt B"}
]"#;
        let candidates = parse_candidates(content, 3).unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[1].label, "B");
    }

    #[test]
    fn parses_single_candidate_object() {
        let content = r##"{"label":"唯一方案","content":"# Role: 评审者"}"##;
        let candidates = parse_candidates(content, 3).unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].label, "唯一方案");
    }

    #[test]
    fn recovers_repeated_keys_in_one_object() {
        let content = r##"{"candidates":[{"label":"严谨版","content":"prompt A\nline two","label":"简报版","content":"prompt B"}]}"##;
        let candidates = parse_candidates(content, 3).unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].label, "严谨版");
        assert!(candidates[0].content.contains("line two"));
        assert_eq!(candidates[1].label, "简报版");
    }

    #[test]
    fn parses_numbered_text_fallback() {
        let content = "1. 严谨开发版：实现登录接口，包含错误处理和测试\n2. 简洁版：实现登录接口";
        let candidates = parse_candidates(content, 3).unwrap();
        assert_eq!(candidates.len(), 2);
        assert!(candidates[0].content.contains("错误处理"));
    }
}
