//! prompt-filter core
//!
//! Local-first prompt refinement primitives shared by the terminal wrapper,
//! CLI, MCP server and Tauri app:
//!
//! - Ollama / OpenAI-compatible client
//! - session context summarization
//! - enhancement templates and candidate parsing
//! - history, saved prompt library and evaluation

pub mod assets;
pub mod candidates;
pub mod config;
pub mod context;
pub mod engine;
pub mod error;
pub mod evaluation;
pub mod generator;
pub mod history;
pub mod ollama;
pub mod templates;
pub mod util;

pub use assets::{LibraryStore, SavedPrompt};
pub use candidates::{format_candidates, parse_candidates, Candidate};
pub use config::{
    Config, GeneralConfig, HarnessConfig, HotkeyConfig, OllamaConfig, TemplatesConfig,
};
pub use context::{summarize_history, ContextEngine, ContextSummary, HistoryMessage};
pub use engine::{generate_with_client, GenerateOutcome, GenerateRequest, PromptFilterEngine};
pub use error::{PromptFilterError, Result};
pub use evaluation::{
    evaluate_candidates, parse_evaluation, test_candidate, EvaluationResult, EvaluationScore,
    TestResult,
};
pub use generator::{generate_candidates, CandidateGenerator};
pub use history::{HistoryEntry, HistoryStore};
pub use ollama::{ChatClient, ChatOptions, OllamaClient, OllamaStatus};
pub use templates::{
    Template, TemplateStore, CONTEXT_SUMMARY_SYSTEM_PROMPT, DEFAULT_ENHANCE_TEMPLATE,
    EVALUATION_SYSTEM_PROMPT,
};
pub use util::{estimate_tokens, new_id, now_millis, now_rfc3339, slugify, truncate_chars};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
