//! prompt-filter core
//!
//! Minimal local prompt-refinement engine:
//! - Ollama / OpenAI-compatible client
//! - meta-prompt + LangGPT-style output structures
//! - N-candidate parsing

pub mod config;
pub mod enhance;
pub mod error;
pub mod meta_prompt;
pub mod ollama;
pub mod util;

pub use config::{
    Config, EnhanceMode, GeneralConfig, HotkeyConfig, OllamaConfig, DEFAULT_CANDIDATE_COUNT,
    DEFAULT_ENDPOINT, DEFAULT_HOTKEY, DEFAULT_MODEL,
};
pub use enhance::{enhance, parse_candidates, Candidate};
pub use error::{PromptFilterError, Result};
pub use meta_prompt::{build_system_prompt, build_user_prompt};
pub use ollama::{ChatClient, ChatMessage, ChatOptions, OllamaClient, OllamaStatus};
pub use util::{atomic_write, home_dir, truncate_chars};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
