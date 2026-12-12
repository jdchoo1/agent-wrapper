use crate::config::{Config, ModelProvider};
use crate::error::{AgentWrapperError, Result};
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
/// model endpoint.
pub trait ChatClient {
    fn chat(&self, system: &str, user: &str, options: ChatOptions) -> Result<String>;
    fn list_models(&self) -> Result<Vec<String>>;
}

/// A fully built chat request. Keeping this separate from the transport lets
/// the desktop app issue the request through a cancellable async client while
/// the core continues to use its blocking client for CLI/tests.
#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub url: String,
    pub api_key: Option<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModelStatus {
    pub reachable: bool,
    pub provider: ModelProvider,
    pub endpoint: String,
    pub api_style: String,
    pub models: Vec<String>,
    pub configured_model_present: bool,
}

pub struct ModelClient {
    provider: ModelProvider,
    endpoint: String,
    model: String,
    api_key: Option<String>,
    timeout: Duration,
    agent: ureq::Agent,
}

impl ModelClient {
    pub fn from_config(config: &Config) -> Self {
        Self::new(
            config.model.provider,
            &config.model.endpoint,
            &config.model.model,
            &config.model.api_key,
            Duration::from_secs(config.model.timeout_secs.max(1)),
        )
    }

    pub fn new(
        provider: ModelProvider,
        endpoint: &str,
        model: &str,
        api_key: &str,
        timeout: Duration,
    ) -> Self {
        let agent = ureq::AgentBuilder::new().timeout(timeout).build();
        let api_key = api_key.trim();
        Self {
            provider,
            endpoint: endpoint.trim().trim_end_matches('/').to_string(),
            model: model.trim().to_string(),
            api_key: (!api_key.is_empty()).then(|| api_key.to_string()),
            timeout,
            agent,
        }
    }

    pub fn provider(&self) -> ModelProvider {
        self.provider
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

    pub fn has_api_key(&self) -> bool {
        self.api_key.is_some()
    }

    pub fn uses_openai_api(&self) -> bool {
        match self.provider {
            ModelProvider::OpenAi => true,
            ModelProvider::Ollama => {
                let lower = self.endpoint.to_ascii_lowercase();
                lower.ends_with("/v1") || lower.contains("/v1/")
            }
        }
    }

    fn openai_base(&self) -> String {
        let mut base = self.endpoint.as_str();
        for suffix in ["/chat/completions", "/completions"] {
            if let Some(stripped) = base.strip_suffix(suffix) {
                base = stripped;
                break;
            }
        }
        let base = base.trim_end_matches('/');
        if base.ends_with("/v1") || base.contains("/v1/") {
            base.to_string()
        } else {
            format!("{base}/v1")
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

    pub fn ping(&self) -> Result<ModelStatus> {
        let models = self.list_models()?;
        Ok(ModelStatus {
            reachable: true,
            provider: self.provider,
            endpoint: self.endpoint.clone(),
            api_style: self.api_style().to_string(),
            configured_model_present: models
                .iter()
                .any(|name| name == &self.model || name.starts_with(&format!("{}:", self.model))),
            models,
        })
    }

    fn authorized_get(&self, url: &str) -> ureq::Request {
        let request = self.agent.get(url);
        match self.api_key.as_deref() {
            Some(key) => request.set("Authorization", &format!("Bearer {key}")),
            None => request,
        }
    }

    fn authorized_post(&self, url: &str) -> ureq::Request {
        let request = self.agent.post(url);
        match self.api_key.as_deref() {
            Some(key) => request.set("Authorization", &format!("Bearer {key}")),
            None => request,
        }
    }

    fn get_json(&self, url: &str) -> Result<Value> {
        match self.authorized_get(url).call() {
            Ok(response) => response.into_json::<Value>().map_err(|error| {
                AgentWrapperError::Model(format!("could not decode response from {url}: {error}"))
            }),
            Err(error) => Err(request_error(url, error)),
        }
    }

    fn post_json(&self, url: &str, payload: &Value) -> Result<Value> {
        match self.authorized_post(url).send_json(payload) {
            Ok(response) => response.into_json::<Value>().map_err(|error| {
                AgentWrapperError::Model(format!("could not decode response from {url}: {error}"))
            }),
            Err(error) => Err(request_error(url, error)),
        }
    }
}

fn request_error(url: &str, error: ureq::Error) -> AgentWrapperError {
    match error {
        ureq::Error::Status(status, response) => {
            let body = response
                .into_string()
                .unwrap_or_default()
                .replace(['\n', '\r'], " ");
            let body = truncate_chars(body.trim(), 400);
            AgentWrapperError::Model(format!("{url} returned HTTP {status}: {body}"))
        }
        other => AgentWrapperError::Model(format!("{url}: {other}")),
    }
}

impl ModelClient {
    /// Build the URL, auth token and JSON payload for a chat request.
    pub fn build_chat_request(
        &self,
        messages: &[ChatMessage],
        options: ChatOptions,
    ) -> ChatRequest {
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

        ChatRequest {
            url,
            api_key: self.api_key.clone(),
            payload,
        }
    }

    /// Send a full message array (system/user/assistant/tool).
    pub fn chat_messages(&self, messages: &[ChatMessage], options: ChatOptions) -> Result<String> {
        let request = self.build_chat_request(messages, options);
        let response = self.post_json(&request.url, &request.payload)?;
        extract_chat_content(&response).ok_or_else(|| {
            AgentWrapperError::Model(format!(
                "response from {} did not contain assistant content: {}",
                request.url,
                truncate_chars(&response.to_string(), 400)
            ))
        })
    }
}

impl ChatClient for ModelClient {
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

pub fn extract_chat_content(response: &Value) -> Option<String> {
    // Prefer the final answer. Ollama reasoning models such as Qwen3 may emit
    // `message.thinking` while `message.content` is still empty when the
    // generation budget is exhausted. Falling back to the reasoning text keeps
    // the enhancer useful instead of failing with "no candidates".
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
    fn builds_native_chat_request_payload() {
        let client = ModelClient::new(
            ModelProvider::Ollama,
            "http://localhost:11434",
            "qwen3.5:9b",
            "",
            Duration::from_secs(1),
        );
        let request = client.build_chat_request(
            &[ChatMessage::new("user", "hello")],
            ChatOptions {
                model: None,
                temperature: 0.2,
                max_tokens: Some(100),
            },
        );
        assert_eq!(request.url, "http://localhost:11434/api/chat");
        assert!(request.api_key.is_none());
        assert_eq!(request.payload["model"], "qwen3.5:9b");
        assert_eq!(request.payload["options"]["num_predict"], 100);
        assert_eq!(request.payload["messages"][0]["content"], "hello");
    }

    #[test]
    fn builds_openai_chat_request_with_auth_metadata() {
        let client = ModelClient::new(
            ModelProvider::OpenAi,
            "https://api.example.com",
            "test-model",
            "sk-test",
            Duration::from_secs(1),
        );
        let request = client.build_chat_request(
            &[ChatMessage::new("user", "hi")],
            ChatOptions {
                model: Some("other-model".into()),
                temperature: 0.5,
                max_tokens: Some(50),
            },
        );
        assert_eq!(request.url, "https://api.example.com/v1/chat/completions");
        assert_eq!(request.api_key.as_deref(), Some("sk-test"));
        assert_eq!(request.payload["model"], "other-model");
        assert_eq!(request.payload["max_tokens"], 50);
    }

    #[test]
    fn ollama_native_uses_native_urls() {
        let client = ModelClient::new(
            ModelProvider::Ollama,
            "http://localhost:11434",
            "qwen3.5:9b",
            "",
            Duration::from_secs(1),
        );
        assert!(!client.uses_openai_api());
        assert_eq!(client.chat_url(), "http://localhost:11434/api/chat");
        assert_eq!(client.models_url(), "http://localhost:11434/api/tags");
    }

    #[test]
    fn ollama_v1_endpoint_uses_openai_api() {
        let client = ModelClient::new(
            ModelProvider::Ollama,
            "http://localhost:11434/v1/",
            "qwen3.5:9b",
            "",
            Duration::from_secs(1),
        );
        assert!(client.uses_openai_api());
        assert_eq!(
            client.chat_url(),
            "http://localhost:11434/v1/chat/completions"
        );
    }

    #[test]
    fn openai_provider_appends_v1_when_missing() {
        let client = ModelClient::new(
            ModelProvider::OpenAi,
            "https://api.deepseek.com",
            "deepseek-chat",
            "sk-test",
            Duration::from_secs(1),
        );
        assert!(client.uses_openai_api());
        assert!(client.has_api_key());
        assert_eq!(
            client.chat_url(),
            "https://api.deepseek.com/v1/chat/completions"
        );
        assert_eq!(client.models_url(), "https://api.deepseek.com/v1/models");
    }

    #[test]
    fn openai_provider_strips_full_chat_path() {
        let client = ModelClient::new(
            ModelProvider::OpenAi,
            "https://api.openai.com/v1/chat/completions",
            "gpt-4o-mini",
            "",
            Duration::from_secs(1),
        );
        assert_eq!(
            client.chat_url(),
            "https://api.openai.com/v1/chat/completions"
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
