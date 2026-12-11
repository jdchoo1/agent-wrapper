use crate::error::{PromptFilterError, Result};
use crate::util::{atomic_write, home_dir, read_optional};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_ENDPOINT: &str = "http://localhost:11434";
pub const DEFAULT_MODEL: &str = "qwen3:8b";
pub const DEFAULT_HOTKEY: &str = "CmdOrCtrl+Shift+Space";
pub const DEFAULT_CANDIDATE_COUNT: usize = 3;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub ollama: OllamaConfig,
    pub general: GeneralConfig,
    pub hotkey: HotkeyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OllamaConfig {
    pub endpoint: String,
    pub model: String,
    pub timeout_secs: u64,
    pub temperature: f32,
}

impl Default for OllamaConfig {
    fn default() -> Self {
        Self {
            endpoint: DEFAULT_ENDPOINT.to_string(),
            model: DEFAULT_MODEL.to_string(),
            timeout_secs: 120,
            temperature: 0.7,
        }
    }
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
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            candidate_count: DEFAULT_CANDIDATE_COUNT,
            mode: EnhanceMode::Dev,
            auto_start: true,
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
        std::fs::create_dir_all(&root).map_err(|error| PromptFilterError::io(&root, error))?;
        Ok(())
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
                self.general.candidate_count = count;
            }
        }
        if let Ok(value) = std::env::var("PROMPT_FILTER_MODE") {
            if let Some(mode) = EnhanceMode::from_key(&value) {
                self.general.mode = mode;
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
        if self.general.candidate_count == 0 || self.general.candidate_count > 9 {
            return Err(PromptFilterError::Config(
                "general.candidate_count must be between 1 and 9".into(),
            ));
        }
        if self.hotkey.enhance.trim().is_empty() {
            return Err(PromptFilterError::Config(
                "hotkey.enhance must not be empty".into(),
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

    #[test]
    fn defaults_are_valid() {
        let config = Config::default();
        config.validate().unwrap();
        assert_eq!(config.general.candidate_count, 3);
        assert_eq!(config.general.mode, EnhanceMode::Dev);
        assert!(config.hotkey.enabled);
    }

    #[test]
    fn toml_roundtrip() {
        let config = Config::default();
        let encoded = toml::to_string_pretty(&config).unwrap();
        let decoded: Config = toml::from_str(&encoded).unwrap();
        assert_eq!(config, decoded);
    }

    #[test]
    fn parses_mode_keys() {
        assert_eq!(EnhanceMode::from_key("dev"), Some(EnhanceMode::Dev));
        assert_eq!(EnhanceMode::from_key(" IMAGE "), Some(EnhanceMode::Image));
        assert_eq!(EnhanceMode::from_key("general"), Some(EnhanceMode::General));
        assert_eq!(EnhanceMode::from_key("unknown"), None);
    }

    #[test]
    fn legacy_fields_are_ignored() {
        let config: Config = toml::from_str(
            r#"
[ollama]
endpoint = "http://localhost:11434"
model = "qwen3:8b"
[general]
candidate_count = 3
[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
[integrations]
shell = true
"#,
        )
        .unwrap();
        config.validate().unwrap();
        assert_eq!(config.general.mode, EnhanceMode::Dev);
    }
}
