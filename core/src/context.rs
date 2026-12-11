use crate::error::Result;
use crate::ollama::{ChatClient, ChatOptions};
use crate::templates::CONTEXT_SUMMARY_SYSTEM_PROMPT;
use crate::util::{estimate_tokens, truncate_chars, truncate_to_tokens};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryMessage {
    pub role: String,
    pub content: String,
}

impl HistoryMessage {
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContextSummary {
    pub text: String,
    pub summarized: bool,
    pub warning: Option<String>,
}

pub struct ContextEngine<'a, C: ChatClient> {
    client: &'a C,
    max_tokens: usize,
}

impl<'a, C: ChatClient> ContextEngine<'a, C> {
    pub fn new(client: &'a C, max_tokens: usize) -> Self {
        Self {
            client,
            max_tokens: max_tokens.max(128),
        }
    }

    pub fn summarize(&self, messages: &[HistoryMessage]) -> Result<ContextSummary> {
        if messages.is_empty() {
            return Ok(ContextSummary {
                text: "无前置上下文".to_string(),
                summarized: false,
                warning: None,
            });
        }

        let history = format_history(messages);
        if estimate_tokens(&history) <= self.max_tokens {
            return Ok(ContextSummary {
                text: history,
                summarized: false,
                warning: None,
            });
        }

        let output_budget = self.max_tokens.clamp(128, 1024) as u32;
        match self.client.chat(
            CONTEXT_SUMMARY_SYSTEM_PROMPT,
            &history,
            ChatOptions {
                temperature: 0.2,
                max_tokens: Some(output_budget),
                ..ChatOptions::default()
            },
        ) {
            Ok(summary) if !summary.trim().is_empty() => Ok(ContextSummary {
                text: truncate_to_tokens(summary.trim(), self.max_tokens),
                summarized: true,
                warning: None,
            }),
            Ok(_) => Ok(self.fallback(messages, "summary model returned empty content")),
            Err(error) => Ok(self.fallback(messages, &error.to_string())),
        }
    }

    fn fallback(&self, messages: &[HistoryMessage], reason: &str) -> ContextSummary {
        let mut kept: Vec<&HistoryMessage> = messages.iter().collect();
        let mut text = format_history(messages);
        while estimate_tokens(&text) > self.max_tokens && kept.len() > 1 {
            kept.remove(0);
            text = format_history_refs(&kept);
        }
        ContextSummary {
            text: truncate_to_tokens(&text, self.max_tokens),
            summarized: false,
            warning: Some(format!(
                "context summarization failed; kept the most recent messages ({reason})"
            )),
        }
    }
}

pub fn format_history(messages: &[HistoryMessage]) -> String {
    messages
        .iter()
        .map(|message| format!("{}: {}", message.role, message.content))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_history_refs(messages: &[&HistoryMessage]) -> String {
    messages
        .iter()
        .map(|message| format!("{}: {}", message.role, message.content))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn summarize_history<C: ChatClient>(
    client: &C,
    messages: &[HistoryMessage],
    max_tokens: usize,
) -> Result<ContextSummary> {
    ContextEngine::new(client, max_tokens).summarize(messages)
}

/// The terminal wrapper prints this when a harness cannot provide a session.
pub const NO_CONTEXT_WARNING: &str =
    "could not read the agent session; continuing without prior context";

pub fn compact_preview(value: &str, max_chars: usize) -> String {
    truncate_chars(value, max_chars)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{PromptFilterError, Result};
    use std::cell::Cell;

    struct FakeClient {
        reply: std::result::Result<String, String>,
        calls: Cell<usize>,
    }

    impl FakeClient {
        fn ok(reply: &str) -> Self {
            Self {
                reply: Ok(reply.to_string()),
                calls: Cell::new(0),
            }
        }

        fn err(message: &str) -> Self {
            Self {
                reply: Err(message.to_string()),
                calls: Cell::new(0),
            }
        }
    }

    impl ChatClient for FakeClient {
        fn chat(&self, _system: &str, _user: &str, _options: ChatOptions) -> Result<String> {
            self.calls.set(self.calls.get() + 1);
            self.reply.clone().map_err(PromptFilterError::Ollama)
        }

        fn list_models(&self) -> Result<Vec<String>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn empty_history_returns_no_context() {
        let client = FakeClient::ok("unused");
        let summary = ContextEngine::new(&client, 128).summarize(&[]).unwrap();
        assert_eq!(summary.text, "无前置上下文");
        assert_eq!(client.calls.get(), 0);
    }

    #[test]
    fn short_history_is_returned_without_model_call() {
        let client = FakeClient::ok("unused");
        let messages = vec![HistoryMessage::new("user", "hello")];
        let summary = ContextEngine::new(&client, 128)
            .summarize(&messages)
            .unwrap();
        assert!(summary.text.contains("hello"));
        assert!(!summary.summarized);
        assert_eq!(client.calls.get(), 0);
    }

    #[test]
    fn long_history_is_summarized() {
        let client = FakeClient::ok("SUMMARY");
        let messages = vec![HistoryMessage::new("user", "x".repeat(10_000))];
        let summary = ContextEngine::new(&client, 128)
            .summarize(&messages)
            .unwrap();
        assert_eq!(summary.text, "SUMMARY");
        assert!(summary.summarized);
        assert_eq!(client.calls.get(), 1);
    }

    #[test]
    fn model_failure_falls_back_to_recent_messages() {
        let client = FakeClient::err("timeout");
        let messages = vec![
            HistoryMessage::new("user", "old ".repeat(10_000)),
            HistoryMessage::new("assistant", "recent"),
        ];
        let summary = ContextEngine::new(&client, 128)
            .summarize(&messages)
            .unwrap();
        assert!(summary.warning.is_some());
        assert!(summary.text.contains("recent"));
    }
}
