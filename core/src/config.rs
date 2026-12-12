use crate::error::{AgentWrapperError, Result};
use crate::util::{atomic_write, home_dir, read_optional};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_OLLAMA_ENDPOINT: &str = "http://localhost:11434";
pub const DEFAULT_OPENAI_ENDPOINT: &str = "https://api.openai.com/v1";
pub const DEFAULT_MODEL: &str = "qwen3:8b";
pub const DEFAULT_HOTKEY: &str = "CmdOrCtrl+Shift+Space";
pub const DEFAULT_CANDIDATE_COUNT: usize = 3;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModelProvider {
    /// Ollama native API or its OpenAI-compatible endpoint.
    #[default]
    Ollama,
    /// Any OpenAI-compatible chat-completions provider.
    OpenAi,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Simplified Chinese interface.
    #[default]
    Zh,
    /// English interface.
    En,
}

impl Language {
    pub fn key(self) -> &'static str {
        match self {
            Self::Zh => "zh",
            Self::En => "en",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Zh => "中文",
            Self::En => "English",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "zh" | "zh-cn" | "zh_cn" | "chinese" => Some(Self::Zh),
            "en" | "en-us" | "en_us" | "english" => Some(Self::En),
            _ => None,
        }
    }

    /// Pick the matching string for the current interface language.
    pub fn pick<'a>(self, zh: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Zh => zh,
            Self::En => en,
        }
    }
}

impl ModelProvider {
    pub fn key(self) -> &'static str {
        match self {
            Self::Ollama => "ollama",
            Self::OpenAi => "openai",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama",
            Self::OpenAi => "OpenAI Compatible",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "ollama" => Some(Self::Ollama),
            "openai" | "openai-compatible" | "openai_compatible" => Some(Self::OpenAi),
            _ => None,
        }
    }

    pub fn default_endpoint(self) -> &'static str {
        match self {
            Self::Ollama => DEFAULT_OLLAMA_ENDPOINT,
            Self::OpenAi => DEFAULT_OPENAI_ENDPOINT,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ModelConfig {
    pub provider: ModelProvider,
    pub endpoint: String,
    pub model: String,
    pub api_key: String,
    pub timeout_secs: u64,
    pub temperature: f32,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            provider: ModelProvider::Ollama,
            endpoint: DEFAULT_OLLAMA_ENDPOINT.to_string(),
            model: DEFAULT_MODEL.to_string(),
            api_key: String::new(),
            timeout_secs: 120,
            temperature: 0.7,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub model: ModelConfig,
    pub general: GeneralConfig,
    pub hotkey: HotkeyConfig,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnhanceMode {
    /// System development / coding prompts.
    #[default]
    Dev,
    /// E-commerce image-generation prompts.
    Image,
    /// General structured prompts.
    General,
}

impl EnhanceMode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Image => "image",
            Self::General => "general",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dev => "开发",
            Self::Image => "出图",
            Self::General => "通用",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "dev" => Some(Self::Dev),
            "image" => Some(Self::Image),
            "general" => Some(Self::General),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GeneralConfig {
    pub candidate_count: usize,
    pub mode: EnhanceMode,
    pub auto_start: bool,
    pub include_agent_context: bool,
    pub language: Language,
    /// Intercept Enter in `aw` sessions and show candidates before sending.
    pub auto_enter: bool,
    /// Generate candidates after the user stops typing in an `aw` session.
    pub auto_idle: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            candidate_count: DEFAULT_CANDIDATE_COUNT,
            mode: EnhanceMode::Dev,
            auto_start: true,
            include_agent_context: true,
            language: Language::Zh,
            auto_enter: false,
            auto_idle: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HotkeyConfig {
    pub enabled: bool,
    pub enhance: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            enhance: DEFAULT_HOTKEY.to_string(),
        }
    }
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct StoredConfig {
    model: Option<ModelConfig>,
    ollama: Option<LegacyOllamaConfig>,
    general: GeneralConfig,
    hotkey: HotkeyConfig,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct LegacyOllamaConfig {
    endpoint: Option<String>,
    model: Option<String>,
    timeout_secs: Option<u64>,
    temperature: Option<f32>,
}

impl From<LegacyOllamaConfig> for ModelConfig {
    fn from(value: LegacyOllamaConfig) -> Self {
        let defaults = Self::default();
        Self {
            provider: ModelProvider::Ollama,
            endpoint: value.endpoint.unwrap_or(defaults.endpoint),
            model: value.model.unwrap_or(defaults.model),
            api_key: String::new(),
            timeout_secs: value.timeout_secs.unwrap_or(defaults.timeout_secs),
            temperature: value.temperature.unwrap_or(defaults.temperature),
        }
    }
}

fn env_first(keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Ok(value) = std::env::var(key) {
            if !value.trim().is_empty() {
                return Some(value);
            }
        }
    }
    None
}

fn migrate_legacy_data_dir() {
    if env_first(&["AGENT_WRAPPER_HOME", "PROMPT_FILTER_HOME"]).is_some() {
        return;
    }
    let Ok(home) = home_dir() else {
        return;
    };
    let legacy = home.join(".prompt-filter");
    let current = home.join(".agent-wrapper");
    if legacy.is_dir() && !current.exists() {
        let _ = std::fs::rename(&legacy, &current);
    }
}

impl Config {
    pub fn data_dir() -> Result<PathBuf> {
        migrate_legacy_data_dir();
        if let Some(value) = env_first(&["AGENT_WRAPPER_HOME", "PROMPT_FILTER_HOME"]) {
            return Ok(PathBuf::from(value));
        }
        Ok(home_dir()?.join(".agent-wrapper"))
    }

    pub fn resolve_config_path(explicit: Option<&Path>) -> Result<PathBuf> {
        if let Some(path) = explicit {
            return Ok(path.to_path_buf());
        }
        if let Some(value) = env_first(&["AGENT_WRAPPER_CONFIG", "PROMPT_FILTER_CONFIG"]) {
            return Ok(PathBuf::from(value));
        }
        Ok(Self::data_dir()?.join("config.toml"))
    }

    fn from_contents(contents: &str) -> Result<Self> {
        let stored: StoredConfig = toml::from_str(contents)?;
        let model = stored
            .model
            .unwrap_or_else(|| stored.ollama.map(ModelConfig::from).unwrap_or_default());
        Ok(Self {
            model,
            general: stored.general,
            hotkey: stored.hotkey,
        })
    }

    pub fn load(explicit: Option<&Path>) -> Result<Self> {
        let path = Self::resolve_config_path(explicit)?;
        let mut config = match read_optional(&path)? {
            Some(contents) => Self::from_contents(&contents).map_err(|error| {
                AgentWrapperError::Config(format!("could not parse {}: {error}", path.display()))
            })?,
            None => Self::default(),
        };
        config.apply_env_overrides();
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, explicit: Option<&Path>) -> Result<PathBuf> {
        self.validate()?;
        let path = Self::resolve_config_path(explicit)?;
        let contents = toml::to_string_pretty(self)?;
        atomic_write(&path, contents.as_bytes())?;
        // API keys live in this file; keep it private to the current user.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(path)
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        let root = Self::data_dir()?;
        std::fs::create_dir_all(&root).map_err(|error| AgentWrapperError::io(&root, error))?;
        Ok(())
    }

    pub fn apply_env_overrides(&mut self) {
        // The PROMPT_FILTER_* aliases keep existing shell setups working after
        // the project rename. New integrations should use AGENT_WRAPPER_*.
        if let Some(value) = env_first(&["AGENT_WRAPPER_PROVIDER", "PROMPT_FILTER_PROVIDER"]) {
            if let Some(provider) = ModelProvider::from_key(&value) {
                self.model.provider = provider;
            }
        }
        if let Some(value) = env_first(&[
            "AGENT_WRAPPER_MODEL_ENDPOINT",
            "AGENT_WRAPPER_OLLAMA_ENDPOINT",
            "PROMPT_FILTER_MODEL_ENDPOINT",
            "PROMPT_FILTER_OLLAMA_ENDPOINT",
        ]) {
            self.model.endpoint = value;
        }
        if let Some(value) = env_first(&[
            "AGENT_WRAPPER_MODEL",
            "AGENT_WRAPPER_OLLAMA_MODEL",
            "PROMPT_FILTER_MODEL",
            "PROMPT_FILTER_OLLAMA_MODEL",
        ]) {
            self.model.model = value;
        }
        if let Some(value) =
            env_first(&["AGENT_WRAPPER_MODEL_API_KEY", "PROMPT_FILTER_MODEL_API_KEY"])
        {
            self.model.api_key = value;
        }
        if let Some(value) =
            env_first(&["AGENT_WRAPPER_VARIANT_COUNT", "PROMPT_FILTER_VARIANT_COUNT"])
        {
            if let Ok(count) = value.parse::<usize>() {
                self.general.candidate_count = count;
            }
        }
        if let Some(value) = env_first(&["AGENT_WRAPPER_MODE", "PROMPT_FILTER_MODE"]) {
            if let Some(mode) = EnhanceMode::from_key(&value) {
                self.general.mode = mode;
            }
        }
    }

    pub fn validate(&self) -> Result<()> {
        let endpoint = self.model.endpoint.trim();
        if endpoint.is_empty() {
            return Err(AgentWrapperError::Config(
                "model.endpoint must not be empty".into(),
            ));
        }
        if !(endpoint.starts_with("http://") || endpoint.starts_with("https://")) {
            return Err(AgentWrapperError::Config(
                "model.endpoint must start with http:// or https://".into(),
            ));
        }
        if self.model.model.trim().is_empty() {
            return Err(AgentWrapperError::Config(
                "model.model must not be empty".into(),
            ));
        }
        if self.general.candidate_count == 0 || self.general.candidate_count > 9 {
            return Err(AgentWrapperError::Config(
                "general.candidate_count must be between 1 and 9".into(),
            ));
        }
        if self.hotkey.enhance.trim().is_empty() {
            return Err(AgentWrapperError::Config(
                "hotkey.enhance must not be empty".into(),
            ));
        }
        if self.model.timeout_secs == 0 {
            return Err(AgentWrapperError::Config(
                "model.timeout_secs must be greater than 0".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        let config = Config::default();
        config.validate().unwrap();
        assert_eq!(config.general.candidate_count, 3);
        assert_eq!(config.general.mode, EnhanceMode::Dev);
        assert_eq!(config.model.provider, ModelProvider::Ollama);
        assert!(config.general.include_agent_context);
        assert_eq!(config.general.language, Language::Zh);
        assert!(!config.general.auto_enter);
        assert!(!config.general.auto_idle);
        assert!(config.hotkey.enabled);
    }

    #[test]
    fn toml_roundtrip() {
        let mut config = Config::default();
        config.model.provider = ModelProvider::OpenAi;
        config.model.endpoint = DEFAULT_OPENAI_ENDPOINT.to_string();
        config.model.model = "gpt-4o-mini".to_string();
        config.model.api_key = "test-key".to_string();
        let encoded = toml::to_string_pretty(&config).unwrap();
        let decoded: Config = toml::from_str(&encoded).unwrap();
        assert_eq!(config, decoded);
    }

    #[test]
    fn migrates_legacy_ollama_config() {
        let config = Config::from_contents(
            r#"
[ollama]
endpoint = "http://127.0.0.1:11434"
model = "qwen3:8b"
timeout_secs = 90
temperature = 0.4
[general]
candidate_count = 5
mode = "image"
[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+P"
[integrations]
shell = true
"#,
        )
        .unwrap();
        config.validate().unwrap();
        assert_eq!(config.model.provider, ModelProvider::Ollama);
        assert_eq!(config.model.endpoint, "http://127.0.0.1:11434");
        assert_eq!(config.model.model, "qwen3:8b");
        assert_eq!(config.model.timeout_secs, 90);
        assert_eq!(config.model.temperature, 0.4);
        assert_eq!(config.general.candidate_count, 5);
        assert_eq!(config.general.mode, EnhanceMode::Image);
    }

    #[test]
    fn parses_external_provider_config() {
        let config = Config::from_contents(
            r#"
[model]
provider = "openai"
endpoint = "https://api.openai.com/v1"
model = "gpt-4o-mini"
api_key = "sk-test"
[general]
candidate_count = 3
mode = "dev"
[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
"#,
        )
        .unwrap();
        config.validate().unwrap();
        assert_eq!(config.model.provider, ModelProvider::OpenAi);
        assert_eq!(config.model.endpoint, DEFAULT_OPENAI_ENDPOINT);
        assert_eq!(config.model.api_key, "sk-test");
    }

    #[test]
    fn parses_mode_keys() {
        assert_eq!(EnhanceMode::from_key("dev"), Some(EnhanceMode::Dev));
        assert_eq!(EnhanceMode::from_key(" IMAGE "), Some(EnhanceMode::Image));
        assert_eq!(EnhanceMode::from_key("general"), Some(EnhanceMode::General));
        assert_eq!(EnhanceMode::from_key("unknown"), None);
    }

    #[test]
    fn parses_language_keys() {
        assert_eq!(Language::from_key("zh"), Some(Language::Zh));
        assert_eq!(Language::from_key(" EN "), Some(Language::En));
        assert_eq!(Language::from_key("zh-cn"), Some(Language::Zh));
        assert_eq!(Language::from_key("unknown"), None);
    }

    #[test]
    fn parses_language_from_toml() {
        let config = Config::from_contents(
            r#"
[model]
provider = "ollama"
endpoint = "http://localhost:11434"
model = "qwen3:8b"
[general]
language = "en"
"#,
        )
        .unwrap();
        assert_eq!(config.general.language, Language::En);
    }

    #[test]
    fn parses_provider_keys() {
        assert_eq!(
            ModelProvider::from_key("ollama"),
            Some(ModelProvider::Ollama)
        );
        assert_eq!(
            ModelProvider::from_key(" OPENAI "),
            Some(ModelProvider::OpenAi)
        );
        assert_eq!(
            ModelProvider::from_key("openai-compatible"),
            Some(ModelProvider::OpenAi)
        );
        assert_eq!(ModelProvider::from_key("unknown"), None);
    }
}
