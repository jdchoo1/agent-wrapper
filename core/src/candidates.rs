use crate::error::{PromptFilterError, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Candidate {
    pub index: usize,
    pub label: String,
    pub content: String,
}

impl Candidate {
    pub fn new(index: usize, label: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            index,
            label: label.into(),
            content: content.into(),
        }
    }
}

fn bracket_marker() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(r"^\s*(?:\*\*)?\[(\d+)\](?:\*\*)?\s*(?:【([^】]+)】)?\s*[:：]?\s*(.*)$")
            .expect("valid bracket marker regex")
    })
}

fn numbered_marker() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(
            r"^\s*(?:\*\*)?(?:版本|候选)?\s*(\d+)\s*(?:[\.\)、]|【([^】]+)】)\s*(?:【([^】]+)】)?\s*[:：]?\s*(.*)$",
        )
        .expect("valid numbered marker regex")
    })
}

/// Parse the model response into candidates.
///
/// The preferred format is:
/// `[1]【严谨开发版】：...`
/// Numbered lists are accepted as a fallback. If no markers are found the whole
/// response becomes a single candidate so the user can still select it.
pub fn parse_candidates(text: &str, expected: usize) -> Result<Vec<Candidate>> {
    let cleaned = strip_code_fences(text.trim());
    if cleaned.is_empty() {
        return Err(PromptFilterError::NoCandidates);
    }

    if let Some(candidates) = parse_json_candidates(&cleaned)? {
        return Ok(finalize(candidates));
    }

    let bracket = parse_with_regex(&cleaned, bracket_marker(), MarkerKind::Bracket);
    if !bracket.is_empty() {
        return Ok(finalize(bracket));
    }

    let numbered = parse_with_regex(&cleaned, numbered_marker(), MarkerKind::Numbered);
    if !numbered.is_empty() {
        return Ok(finalize(numbered));
    }

    let paragraphs = split_paragraphs(&cleaned);
    if expected > 1 && paragraphs.len() > 1 {
        return Ok(finalize(
            paragraphs
                .into_iter()
                .enumerate()
                .map(|(index, content)| {
                    Candidate::new(index + 1, format!("候选 {}", index + 1), content)
                })
                .collect(),
        ));
    }

    Ok(vec![Candidate::new(1, "增强结果", cleaned)])
}

#[derive(Debug, Clone, Copy)]
enum MarkerKind {
    Bracket,
    Numbered,
}

fn parse_with_regex(text: &str, regex: &Regex, kind: MarkerKind) -> Vec<Candidate> {
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut current: Option<Candidate> = None;

    for line in text.lines() {
        let captures = regex.captures(line);
        let Some(captures) = captures else {
            if let Some(candidate) = current.as_mut() {
                candidate.content.push('\n');
                candidate.content.push_str(line);
            }
            continue;
        };

        if let Some(candidate) = current.take() {
            candidates.push(candidate);
        }

        let index: usize = captures
            .get(1)
            .and_then(|value| value.as_str().parse().ok())
            .unwrap_or(candidates.len() + 1);
        let label = match kind {
            MarkerKind::Bracket => captures
                .get(2)
                .map(|value| value.as_str().trim().to_string())
                .or_else(|| {
                    captures
                        .get(3)
                        .map(|value| value.as_str().trim().to_string())
                }),
            MarkerKind::Numbered => captures
                .get(2)
                .or_else(|| captures.get(3))
                .map(|value| value.as_str().trim().to_string()),
        }
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| format!("候选 {index}"));

        let initial_content = match kind {
            MarkerKind::Bracket => captures
                .get(3)
                .map(|value| value.as_str().trim().to_string())
                .unwrap_or_default(),
            MarkerKind::Numbered => captures
                .get(4)
                .map(|value| value.as_str().trim().to_string())
                .unwrap_or_default(),
        };

        current = Some(Candidate {
            index,
            label,
            content: initial_content,
        });
    }

    if let Some(candidate) = current {
        candidates.push(candidate);
    }
    candidates
}

fn parse_json_candidates(text: &str) -> Result<Option<Vec<Candidate>>> {
    if !(text.starts_with('[') || text.starts_with('{')) {
        return Ok(None);
    }
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Ok(None);
    };

    let items = if let Some(array) = value.as_array() {
        array.clone()
    } else if let Some(array) = value.get("candidates").and_then(Value::as_array) {
        array.clone()
    } else {
        return Ok(None);
    };

    let mut candidates = Vec::new();
    for (position, item) in items.into_iter().enumerate() {
        let content = match &item {
            Value::String(text) => text.clone(),
            Value::Object(object) => object
                .get("content")
                .or_else(|| object.get("text"))
                .or_else(|| object.get("prompt"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned)
                .unwrap_or_default(),
            _ => continue,
        };
        if content.trim().is_empty() {
            continue;
        }
        let label = item
            .get("label")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| format!("候选 {}", position + 1));
        let index = item
            .get("index")
            .and_then(Value::as_u64)
            .map(|value| value as usize)
            .unwrap_or(position + 1);
        candidates.push(Candidate::new(index, label, content));
    }

    if candidates.is_empty() {
        Ok(None)
    } else {
        Ok(Some(candidates))
    }
}

fn finalize(mut candidates: Vec<Candidate>) -> Vec<Candidate> {
    for candidate in &mut candidates {
        candidate.content = candidate.content.trim().to_string();
    }
    candidates.retain(|candidate| !candidate.content.is_empty());

    let mut deduped: Vec<Candidate> = Vec::new();
    for candidate in candidates {
        if deduped
            .last()
            .map(|previous| previous.content == candidate.content)
            .unwrap_or(false)
        {
            continue;
        }
        deduped.push(candidate);
    }

    for (position, candidate) in deduped.iter_mut().enumerate() {
        candidate.index = position + 1;
    }
    deduped
}

fn split_paragraphs(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.trim().is_empty() {
                paragraphs.push(current.trim().to_string());
                current.clear();
            }
        } else {
            if !current.is_empty() {
                current.push('\n');
            }
            current.push_str(line);
        }
    }
    if !current.trim().is_empty() {
        paragraphs.push(current.trim().to_string());
    }
    paragraphs
}

fn strip_code_fences(text: &str) -> String {
    let trimmed = text.trim();
    if !trimmed.starts_with("```") {
        return trimmed.to_string();
    }
    let without_first = trimmed.lines().skip(1).collect::<Vec<_>>().join("\n");
    if let Some(stripped) = without_first.strip_suffix("```") {
        stripped.trim().to_string()
    } else {
        without_first.trim().to_string()
    }
}

pub fn format_candidates(candidates: &[Candidate]) -> String {
    let mut output = String::new();
    for candidate in candidates {
        output.push_str(&format!(
            "[{}] 【{}】\n{}\n\n",
            candidate.index, candidate.label, candidate.content
        ));
    }
    output.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spec_format() {
        let text = r#"[1]【严谨开发版】：实现一个登录接口
[2]【简洁直接版】：写登录接口
[3]【细节交付版】：实现登录接口，要求 JWT，返回示例"#;
        let candidates = parse_candidates(text, 3).unwrap();
        assert_eq!(candidates.len(), 3);
        assert_eq!(candidates[0].label, "严谨开发版");
        assert!(candidates[0].content.contains("登录接口"));
        assert_eq!(candidates[2].index, 3);
    }

    #[test]
    fn parses_multiline_candidates() {
        let text = r#"[1]【A】：first line
second line

third line
[2]【B】：other"#;
        let candidates = parse_candidates(text, 2).unwrap();
        assert_eq!(candidates.len(), 2);
        assert!(candidates[0].content.contains("second line"));
        assert!(candidates[0].content.contains("third line"));
        assert_eq!(candidates[1].content, "other");
    }

    #[test]
    fn parses_numbered_fallback() {
        let text = "1. 第一条候选\n2. 第二条候选";
        let candidates = parse_candidates(text, 2).unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].content, "第一条候选");
    }

    #[test]
    fn parses_json_array() {
        let text =
            r#"[{"index":1,"label":"A","content":"one"},{"index":2,"label":"B","content":"two"}]"#;
        let candidates = parse_candidates(text, 2).unwrap();
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[1].label, "B");
    }

    #[test]
    fn falls_back_to_single_candidate() {
        let candidates = parse_candidates("只有一条增强结果", 3).unwrap();
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].label, "增强结果");
    }

    #[test]
    fn split_paragraphs_when_no_markers() {
        let candidates = parse_candidates("第一段\n\n第二段", 2).unwrap();
        assert_eq!(candidates.len(), 2);
    }

    #[test]
    fn strips_code_fences() {
        let text = "```text\n[1]【A】：hello\n```";
        let candidates = parse_candidates(text, 1).unwrap();
        assert_eq!(candidates[0].content, "hello");
    }

    #[test]
    fn deduplicates_identical_candidates() {
        let text = "[1]【A】：same\n[2]【B】：same";
        let candidates = parse_candidates(text, 2).unwrap();
        assert_eq!(candidates.len(), 1);
    }
}
