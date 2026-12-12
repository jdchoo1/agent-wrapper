use std::path::PathBuf;

/// Errors returned by the agent-wrapper core.
#[derive(Debug, thiserror::Error)]
pub enum AgentWrapperError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("I/O error while accessing {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("invalid TOML: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("could not serialize TOML: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("model request failed: {0}")]
    Model(String),

    #[error("the model did not return any candidates")]
    NoCandidates,

    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("session integration failed: {0}")]
    Session(String),

    #[error("{0}")]
    Other(String),
}

impl AgentWrapperError {
    pub fn io(path: impl AsRef<std::path::Path>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.as_ref().to_path_buf(),
            source,
        }
    }
}

pub type Result<T> = std::result::Result<T, AgentWrapperError>;
