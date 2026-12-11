use std::path::PathBuf;

/// Errors returned by the prompt-filter core.
#[derive(Debug, thiserror::Error)]
pub enum PromptFilterError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("I/O error while accessing {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("invalid TOML: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("could not serialize TOML: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("Ollama request failed: {0}")]
    Ollama(String),

    #[error("the model did not return any candidates")]
    NoCandidates,

    #[error("not found: {0}")]
    NotFound(String),

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("{0}")]
    Other(String),
}

impl PromptFilterError {
    pub fn io(path: impl AsRef<std::path::Path>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.as_ref().to_path_buf(),
            source,
        }
    }
}

pub type Result<T> = std::result::Result<T, PromptFilterError>;
