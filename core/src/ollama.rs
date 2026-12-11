use crate::config::Config;
use crate::error::{PromptFilterError, Result};
use crate::util::truncate_chars;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

/// One rendered chat message in a chat-completions request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatOptions {
    pub model: Option<String>,
    pub temperature: f32,
    pub max_tokens: Option<u32>,
}

impl Default for ChatOptions {
    fn default() -> Self {
        Self {
            model: None,
            temperature: 0.7,
            max_tokens: None,
        }
    }
}

/// Minimal client abstraction so enhancement can be tested without a live
/// Ollama instance.
pub trait ChatClient {
    fn chat(&self, system: &str, user: &str, options: ChatOptions) -> Result<String>;
    fn list_models(&self) -> Result<Vec<String>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OllamaStatus {
    pub reachable: bool,
    pub endpoint: String,
    pub api_style: String,
    pub models: Vec<String>,
    pub configured_model_present: bool,
}

pub struct OllamaClient {
    endpoint: String,
    model: String,
    timeout: Duration,
    agent: ureq::Agent,
}

impl OllamaClient {
    pub fn from_config(config: &Config) -> Self {
        Self::new(
            &config.ollama.endpoint,
            &config.ollama.model,
            Duration::from_secs(config.ollama.timeout_secs.max(1)),
        )
    }

    pub fn new(endpoint: &str, model: &str, timeout: Duration) -> Self {
        let agent = ureq::AgentBuilder::new().timeout(timeout).build();
        Self {
            endpoint: endpoint.trim().trim_end_matches('/').to_string(),
            model: model.trim().to_string(),
            timeout,
            agent,
        }
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    pub fn uses_openai_api(&self) -> bool {
        let lower = self.endpoint.to_ascii_lowercase();
        lower.ends_with("/v1") || lower.contains("/v1/")
    }

    fn openai_base(&self) -> String {
        if self.uses_openai_api() {
            self.endpoint.clone()
        } else {
            format!("{}/v1", self.endpoint)
        }
    }

    fn native_base(&self) -> String {
        if self.endpoint.ends_with("/api") {
            self.endpoint.clone()
        } else {
            format!("{}/api", self.endpoint)
        }
    }

    fn chat_url(&self) -> String {
        if self.uses_openai_api() {
            format!("{}/chat/completions", self.openai_base())
        } else {
            format!("{}/chat", self.native_base())
        }
    }

    fn models_url(&self) -> String {
        if self.uses_openai_api() {
            format!("{}/models", self.openai_base())
        } else {
            format!("{}/tags", self.native_base())
        }
    }

    pub fn api_style(&self) -> &'static str {
        if self.uses_openai_api() {
            "openai-compatible"
        } else {
            "ollama-native"
        }
    }

    pub fn ping(&self) -> Result<OllamaStatus> {
        let models = self.list_models()?;
        Ok(OllamaStatus {
            reachable: true,
            endpoint: self.endpoint.clone(),
            api_style: self.api_style().to_string(),
            configured_model_present: models
                .iter()
                .any(|name| name == &self.model || name.starts_with(&format!("{}:", self.model))),
            models,
        })
    }

    fn get_json(&self, url: &str) -> Result<Value> {
        match self.agent.get(url).call() {
            Ok(response) => response.into_json::<Value>().map_err(|error| {
                PromptFilterError::Ollama(format!("could not decode response from {url}: {error}"))
            }),
            Err(error) => Err(request_error(url, error)),
        }
    }

    fn post_json(&self, url: &str, payload: &Value) -> Result<Value> {
        match self.agent.post(url).send_json(payload) {
            Ok(response) => response.into_json::<Value>().map_err(|error| {
                PromptFilterError::Ollama(format!("could not decode response from {url}: {error}"))
            }),
            Err(error) => Err(request_error(url, error)),
        }
    }
}

fn request_error(url: &str, error: ureq::Error) -> PromptFilterError {
    match error {
        ureq::Error::Status(status, response) => {
            let body = response
                .into_string()
                .unwrap_or_default()
                .replace(['\n', '\r'], " ");
            let body = truncate_chars(body.trim(), 400);
            PromptFilterError::Ollama(format!("{url} returned HTTP {status}: {body}"))
        }
        other => PromptFilterError::Ollama(format!("{url}: {other}")),
    }
}

impl OllamaClient {
    /// Send a full message array (system/user/assistant/tool).
    pub fn chat_messages(&self, messages: &[ChatMessage], options: ChatOptions) -> Result<String> {
        let model = options.model.clone().unwrap_or_else(|| self.model.clone());
        let url = self.chat_url();
        let messages_json: Vec<Value> = messages
            .iter()
            .map(|message| json!({"role": message.role, "content": message.content}))
            .collect();

        let payload = if self.uses_openai_api() {
            let mut body = json!({
                "model": model,
                "messages": messages_json,
                "temperature": options.temperature,
                "stream": false
            });
            if let Some(max_tokens) = options.max_tokens {
                body["max_tokens"] = json!(max_tokens);
            }
            body
        } else {
            let mut options_body = json!({ "temperature": options.temperature });
            if let Some(max_tokens) = options.max_tokens {
                options_body["num_predict"] = json!(max_tokens);
            }
            json!({
                "model": model,
                "messages": messages_json,
                "stream": false,
                // Prompt rewriting benefits more from latency than deliberation.
                // Ollama ignores this flag for non-thinking models.
                "think": false,
                "options": options_body
            })
        };

        let response = self.post_json(&url, &payload)?;
        extract_chat_content(&response).ok_or_else(|| {
            PromptFilterError::Ollama(format!(
                "response from {url} did not contain assistant content: {}",
                truncate_chars(&response.to_string(), 400)
            ))
        })
    }
}

impl ChatClient for OllamaClient {
    fn chat(&self, system: &str, user: &str, options: ChatOptions) -> Result<String> {
        self.chat_messages(
            &[
                ChatMessage::new("system", system),
                ChatMessage::new("user", user),
            ],
            options,
        )
    }

    fn list_models(&self) -> Result<Vec<String>> {
        let url = self.models_url();
        let response = self.get_json(&url)?;
        let mut models = Vec::new();

        if let Some(items) = response.get("models").and_then(Value::as_array) {
            for item in items {
                if let Some(name) = item.get("name").and_then(Value::as_str) {
                    models.push(name.to_string());
                } else if let Some(model) = item.get("model").and_then(Value::as_str) {
                    models.push(model.to_string());
                }
            }
        }
        if let Some(items) = response.get("data").and_then(Value::as_array) {
            for item in items {
                if let Some(id) = item.get("id").and_then(Value::as_str) {
                    models.push(id.to_string());
                }
            }
        }

        models.sort();
        models.dedup();
        Ok(models)
    }
}

fn extract_chat_content(response: &Value) -> Option<String> {
    // Prefer the final answer. Ollama reasoning models such as Qwen3 may emit
    // `message.thinking` while `message.content` is still empty when the
    // generation budget is exhausted. Falling back to the reasoning text keeps
    // the wrapper useful instead of failing with "no candidates".
    for pointer in ["/message/content", "/choices/0/message/content"] {
        if let Some(content) = response.pointer(pointer).and_then(Value::as_str) {
            if !content.trim().is_empty() {
                return Some(content.to_string());
            }
        }
    }
    for pointer in [
        "/message/thinking",
        "/choices/0/message/reasoning_content",
        "/choices/0/message/reasoning",
        "/choices/0/text",
        "/response",
    ] {
        if let Some(content) = response.pointer(pointer).and_then(Value::as_str) {
            if !content.trim().is_empty() {
                return Some(content.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_openai_style_endpoints() {
        let native = OllamaClient::new(
            "http://localhost:11434",
            "qwen3.5:9b",
            Duration::from_secs(1),
        );
        assert!(!native.uses_openai_api());
        assert_eq!(native.chat_url(), "http://localhost:11434/api/chat");

        let openai = OllamaClient::new(
            "http://localhost:11434/v1/",
            "qwen3.5:9b",
            Duration::from_secs(1),
        );
        assert!(openai.uses_openai_api());
        assert_eq!(
            openai.chat_url(),
            "http://localhost:11434/v1/chat/completions"
        );
    }

    #[test]
    fn extracts_native_content() {
        let value = json!({"message": {"role": "assistant", "content": "hello"}});
        assert_eq!(extract_chat_content(&value).as_deref(), Some("hello"));
    }

    #[test]
    fn extracts_openai_content() {
        let value = json!({"choices": [{"message": {"content": "hello"}}]});
        assert_eq!(extract_chat_content(&value).as_deref(), Some("hello"));
    }

    #[test]
    fn falls_back_to_thinking_when_content_is_empty() {
        let value = json!({"message": {"content": "", "thinking": "reasoning text"}});
        assert_eq!(
            extract_chat_content(&value).as_deref(),
            Some("reasoning text")
        );
    }
}
