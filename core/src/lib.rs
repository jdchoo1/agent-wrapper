//! prompt-filter core
//!
//! Minimal prompt-refinement engine:
//! - Ollama / OpenAI-compatible model client
//! - meta-prompt + LangGPT-style output structures
//! - N-candidate parsing

pub mod config;
pub mod enhance;
pub mod error;
pub mod meta_prompt;
pub mod model;
pub mod util;

pub use config::{
    Config, EnhanceMode, GeneralConfig, HotkeyConfig, ModelConfig, ModelProvider,
    DEFAULT_CANDIDATE_COUNT, DEFAULT_HOTKEY, DEFAULT_MODEL, DEFAULT_OLLAMA_ENDPOINT,
    DEFAULT_OPENAI_ENDPOINT,
};
pub use enhance::{enhance, parse_candidates, Candidate};
pub use error::{PromptFilterError, Result};
pub use meta_prompt::{build_system_prompt, build_user_prompt};
pub use model::{ChatClient, ChatMessage, ChatOptions, ModelClient, ModelStatus};
pub use util::{atomic_write, home_dir, truncate_chars};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
