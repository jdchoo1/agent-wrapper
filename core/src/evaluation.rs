use crate::error::Result;
use crate::ollama::{ChatClient, ChatOptions};
use crate::templates::EVALUATION_SYSTEM_PROMPT;
use crate::util::truncate_chars;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TestResult {
    pub candidate_index: usize,
    pub candidate_label: String,
    pub output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvaluationScore {
    pub index: usize,
    pub score: u8,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvaluationResult {
    pub scores: Vec<EvaluationScore>,
    pub winner: Option<usize>,
    pub summary: String,
    pub raw: String,
}

pub fn test_candidate<C: ChatClient>(
    client: &C,
    candidate: &str,
    test_input: &str,
    model: Option<&str>,
) -> Result<String> {
    client.chat(
        candidate,
        test_input,
        ChatOptions {
            model: model.map(ToOwned::to_owned),
            temperature: 0.3,
            max_tokens: Some(4096),
        },
    )
}

pub fn evaluate_candidates<C: ChatClient>(
    client: &C,
    test_input: &str,
    results: &[TestResult],
    model: Option<&str>,
) -> Result<EvaluationResult> {
    let mut user = String::new();
    user.push_str("测试输入：\n");
    user.push_str(test_input.trim());
    user.push_str("\n\n以下候选提示词在本地模型上的输出：\n");
    for result in results {
        user.push_str(&format!(
            "\n--- 候选 {}（{}）---\n{}\n",
            result.candidate_index,
            result.candidate_label,
            result.output.trim()
        ));
    }
    user.push_str("\n请严格按系统提示的 JSON 格式输出评估结果。");

    let raw = client.chat(
        EVALUATION_SYSTEM_PROMPT,
        &user,
        ChatOptions {
            model: model.map(ToOwned::to_owned),
            temperature: 0.1,
            max_tokens: Some(4096),
        },
    )?;
    Ok(parse_evaluation(&raw, results.len()))
}

pub fn parse_evaluation(raw: &str, candidate_count: usize) -> EvaluationResult {
    let cleaned = strip_code_fences(raw.trim());
    let parsed = serde_json::from_str::<Value>(&cleaned).or_else(|_| {
        let start = cleaned.find('{');
        let end = cleaned.rfind('}');
        match (start, end) {
            (Some(start), Some(end)) if end > start => {
                serde_json::from_str::<Value>(&cleaned[start..=end])
            }
            _ => Err(serde_json::Error::io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "no JSON object found",
            ))),
        }
    });

    let Ok(value) = parsed else {
        return EvaluationResult {
            scores: Vec::new(),
            winner: None,
            summary: truncate_chars(raw.trim(), 1200),
            raw: raw.to_string(),
        };
    };

    let mut scores = Vec::new();
    if let Some(items) = value.get("scores").and_then(Value::as_array) {
        for item in items {
            let index = item
                .get("index")
                .and_then(as_usize)
                .or_else(|| item.get("candidate").and_then(as_usize));
            let score = item
                .get("score")
                .and_then(as_f64)
                .map(|value| value.round().clamp(1.0, 10.0) as u8);
            let reason = item
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_string();
            if let (Some(index), Some(score)) = (index, score) {
                scores.push(EvaluationScore {
                    index,
                    score,
                    reason,
                });
            }
        }
    }

    let winner = value
        .get("winner")
        .and_then(as_usize)
        .filter(|winner| *winner > 0 && *winner <= candidate_count.max(scores.len()));

    let summary = value
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_string();

    EvaluationResult {
        scores,
        winner,
        summary,
        raw: raw.to_string(),
    }
}

fn as_usize(value: &Value) -> Option<usize> {
    value
        .as_u64()
        .map(|value| value as usize)
        .or_else(|| value.as_str().and_then(|value| value.trim().parse().ok()))
}

fn as_f64(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|value| value.trim().parse().ok()))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Result;

    #[test]
    fn parses_plain_json() {
        let raw = r#"{"scores":[{"index":1,"score":8,"reason":"clear"},{"index":2,"score":6,"reason":"vague"}],"winner":1,"summary":"one is better"}"#;
        let result = parse_evaluation(raw, 2);
        assert_eq!(result.scores.len(), 2);
        assert_eq!(result.scores[0].score, 8);
        assert_eq!(result.winner, Some(1));
        assert_eq!(result.summary, "one is better");
    }

    #[test]
    fn parses_fenced_json_and_clamps_scores() {
        let raw = "```json\n{\"scores\":[{\"index\":\"1\",\"score\":99,\"reason\":\"x\"}],\"winner\":0,\"summary\":\"ok\"}\n```";
        let result = parse_evaluation(raw, 1);
        assert_eq!(result.scores[0].score, 10);
        assert_eq!(result.winner, None);
    }

    #[test]
    fn falls_back_to_raw_text() {
        let raw = "not json at all";
        let result = parse_evaluation(raw, 2);
        assert!(result.scores.is_empty());
        assert!(result.winner.is_none());
        assert_eq!(result.summary, raw);
    }

    struct EchoClient;

    impl ChatClient for EchoClient {
        fn chat(&self, system: &str, user: &str, _options: ChatOptions) -> Result<String> {
            Ok(format!("system={system}|user={user}"))
        }

        fn list_models(&self) -> Result<Vec<String>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn test_candidate_sends_candidate_as_system() {
        let output = test_candidate(&EchoClient, "CANDIDATE", "INPUT", None).unwrap();
        assert!(output.contains("system=CANDIDATE"));
        assert!(output.contains("user=INPUT"));
    }
}
