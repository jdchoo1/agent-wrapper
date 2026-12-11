use crate::error::{PromptFilterError, Result};
use crate::util::{atomic_write, home_dir, read_optional};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_ENDPOINT: &str = "http://localhost:11434";
pub const DEFAULT_MODEL: &str = "qwen3.5:9b";
pub const DEFAULT_TEMPLATE_ID: &str = "default";
pub const DEFAULT_VARIANT_COUNT: usize = 3;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub ollama: OllamaConfig,
    pub general: GeneralConfig,
    pub templates: TemplatesConfig,
    pub harness: HarnessConfig,
    pub hotkey: HotkeyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OllamaConfig {
    pub endpoint: String,
    pub model: String,
    /// Optional separate model used for evaluation. Falls back to `model`.
    pub judge_model: Option<String>,
    pub timeout_secs: u64,
    pub temperature: f32,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            endpoint: DEFAULT_ENDPOINT.to_string(),
            model: DEFAULT_MODEL.to_string(),
            judge_model: None,
            timeout_secs: 120,
            temperature: 0.7,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GeneralConfig {
    pub default_variant_count: usize,
    pub context_max_tokens: usize,
    pub history_limit: usize,
    pub auto_save_history: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            default_variant_count: DEFAULT_VARIANT_COUNT,
            context_max_tokens: 4096,
            history_limit: 500,
            auto_save_history: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct TemplatesConfig {
    pub active_template: String,
}

impl Default for TemplatesConfig {
    fn default() -> Self {
        Self {
            active_template: DEFAULT_TEMPLATE_ID.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct HarnessConfig {
    pub claude_code_session_path: Option<String>,
    pub codex_session_path: Option<String>,
    pub deepseek_session_path: Option<String>,
    pub hermes_session_path: Option<String>,
    pub pi_session_path: Option<String>,
    pub cursor_session_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct HotkeyConfig {
    pub enabled: bool,
    /// Human-readable accelerator, e.g. `CmdOrCtrl+Shift+P`.
    pub enhance: String,
    /// When true the GUI fallback copies the selected text back to the clipboard.
    pub clipboard_paste: bool,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            enhance: "CmdOrCtrl+Shift+P".to_string(),
            clipboard_paste: true,
        }
    }
}

impl Config {
    pub fn data_dir() -> Result<PathBuf> {
        if let Ok(value) = std::env::var("PROMPT_FILTER_HOME") {
            if !value.trim().is_empty() {
                return Ok(PathBuf::from(value));
            }
        }
        Ok(home_dir()?.join(".prompt-filter"))
    }

    pub fn resolve_config_path(explicit: Option<&Path>) -> Result<PathBuf> {
        if let Some(path) = explicit {
            return Ok(path.to_path_buf());
        }
        if let Ok(value) = std::env::var("PROMPT_FILTER_CONFIG") {
            if !value.trim().is_empty() {
                return Ok(PathBuf::from(value));
            }
        }
        Ok(Self::data_dir()?.join("config.toml"))
    }

    pub fn load(explicit: Option<&Path>) -> Result<Self> {
        let path = Self::resolve_config_path(explicit)?;
        let mut config = match read_optional(&path)? {
            Some(contents) => toml::from_str(&contents).map_err(|error| {
                PromptFilterError::Config(format!("could not parse {}: {error}", path.display()))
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
        Ok(path)
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        let root = Self::data_dir()?;
        std::fs::create_dir_all(root.join("templates"))
            .map_err(|e| PromptFilterError::io(root.join("templates"), e))?;
        std::fs::create_dir_all(root.join("library"))
            .map_err(|e| PromptFilterError::io(root.join("library"), e))?;
        Ok(())
    }

    pub fn templates_dir(&self) -> Result<PathBuf> {
        Ok(Self::data_dir()?.join("templates"))
    }

    pub fn library_dir(&self) -> Result<PathBuf> {
        Ok(Self::data_dir()?.join("library"))
    }

    pub fn history_path(&self) -> Result<PathBuf> {
        Ok(Self::data_dir()?.join("history.jsonl"))
    }

    pub fn resolved_judge_model(&self) -> &str {
        self.ollama
            .judge_model
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(&self.ollama.model)
    }

    pub fn apply_env_overrides(&mut self) {
        if let Ok(value) = std::env::var("PROMPT_FILTER_OLLAMA_ENDPOINT") {
            if !value.trim().is_empty() {
                self.ollama.endpoint = value;
            }
        }
        if let Ok(value) = std::env::var("PROMPT_FILTER_OLLAMA_MODEL") {
            if !value.trim().is_empty() {
                self.ollama.model = value;
            }
        }
        if let Ok(value) = std::env::var("PROMPT_FILTER_VARIANT_COUNT") {
            if let Ok(count) = value.parse::<usize>() {
                self.general.default_variant_count = count;
            }
        }
        if let Ok(value) = std::env::var("PROMPT_FILTER_TEMPLATE") {
            if !value.trim().is_empty() {
                self.templates.active_template = value;
            }
        }
        if let Ok(value) = std::env::var("PROMPT_FILTER_TIMEOUT_SECS") {
            if let Ok(seconds) = value.parse::<u64>() {
                self.ollama.timeout_secs = seconds;
            }
        }
    }

    pub fn validate(&self) -> Result<()> {
        let endpoint = self.ollama.endpoint.trim();
        if endpoint.is_empty() {
            return Err(PromptFilterError::Config(
                "ollama.endpoint must not be empty".into(),
            ));
        }
        if !(endpoint.starts_with("http://") || endpoint.starts_with("https://")) {
            return Err(PromptFilterError::Config(
                "ollama.endpoint must start with http:// or https://".into(),
            ));
        }
        if self.ollama.model.trim().is_empty() {
            return Err(PromptFilterError::Config(
                "ollama.model must not be empty".into(),
            ));
        }
        if self.general.default_variant_count == 0 || self.general.default_variant_count > 5 {
            return Err(PromptFilterError::Config(
                "general.default_variant_count must be between 1 and 5".into(),
            ));
        }
        if self.general.context_max_tokens == 0 {
            return Err(PromptFilterError::Config(
                "general.context_max_tokens must be greater than 0".into(),
            ));
        }
        if self.templates.active_template.trim().is_empty() {
            return Err(PromptFilterError::Config(
                "templates.active_template must not be empty".into(),
            ));
        }
        if self.ollama.timeout_secs == 0 {
            return Err(PromptFilterError::Config(
                "ollama.timeout_secs must be greater than 0".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::new_id;

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!("prompt-filter-config-{}", new_id("test")))
    }

    #[test]
    fn default_config_is_valid() {
        Config::default().validate().unwrap();
    }

    #[test]
    fn toml_roundtrip() {
        let config = Config::default();
        let encoded = toml::to_string_pretty(&config).unwrap();
        let decoded: Config = toml::from_str(&encoded).unwrap();
        assert_eq!(config, decoded);
    }

    #[test]
    fn rejects_bad_endpoint() {
        let mut config = Config::default();
        config.ollama.endpoint = "localhost:11434".into();
        assert!(config.validate().is_err());
    }

    #[test]
    fn saves_and_loads_custom_path() {
        let root = temp_root();
        let path = root.join("config.toml");
        let mut config = Config::default();
        config.ollama.model = "test-model".into();
        config.save(Some(&path)).unwrap();
        let loaded = Config::load(Some(&path)).unwrap();
        assert_eq!(loaded.ollama.model, "test-model");
        std::fs::remove_dir_all(root).ok();
    }
}
