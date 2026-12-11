use crate::assets::{LibraryStore, SavedPrompt};
use crate::candidates::Candidate;
use crate::config::Config;
use crate::context::{summarize_history, ContextSummary, HistoryMessage};
use crate::error::{PromptFilterError, Result};
use crate::evaluation::{evaluate_candidates, test_candidate, EvaluationResult, TestResult};
use crate::generator::generate_candidates;
use crate::history::{HistoryEntry, HistoryStore};
use crate::ollama::{ChatClient, OllamaClient, OllamaStatus};
use crate::templates::{Template, TemplateStore};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub struct PromptFilterEngine {
    pub config: Config,
    pub client: OllamaClient,
    templates: TemplateStore,
    history: HistoryStore,
    library: LibraryStore,
}

#[derive(Debug, Clone)]
pub struct GenerateRequest<'a> {
    pub raw_prompt: &'a str,
    pub context_summary: &'a str,
    pub variant_count: usize,
    pub template_id: &'a str,
    pub model: Option<&'a str>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GenerateOutcome {
    pub candidates: Vec<Candidate>,
    pub context_summary: String,
    pub template_id: String,
    pub model: String,
}

impl PromptFilterEngine {
    pub fn load(config_path: Option<&Path>) -> Result<Self> {
        let config = Config::load(config_path)?;
        Self::from_config(config)
    }

    pub fn from_config(config: Config) -> Result<Self> {
        config.validate()?;
        config.ensure_dirs()?;
        let client = OllamaClient::from_config(&config);
        let templates = TemplateStore::from_config(&config)?;
        let history = HistoryStore::from_config(&config)?;
        let library = LibraryStore::from_config(&config)?;
        Ok(Self {
            config,
            client,
            templates,
            history,
            library,
        })
    }

    pub fn templates(&self) -> &TemplateStore {
        &self.templates
    }

    pub fn history(&self) -> &HistoryStore {
        &self.history
    }

    pub fn library(&self) -> &LibraryStore {
        &self.library
    }

    pub fn client(&self) -> &OllamaClient {
        &self.client
    }

    pub fn ping(&self) -> Result<OllamaStatus> {
        self.client.ping()
    }

    pub fn generate(&self, request: GenerateRequest<'_>) -> Result<GenerateOutcome> {
        let template = self.templates.get(request.template_id)?;
        let context = if request.context_summary.trim().is_empty() {
            "无前置上下文"
        } else {
            request.context_summary.trim()
        };
        let count = if request.variant_count == 0 {
            self.config.general.default_variant_count
        } else {
            request.variant_count
        };
        let candidates = generate_candidates(
            &self.client,
            request.raw_prompt,
            context,
            &template,
            count,
            request.model,
        )?;
        Ok(GenerateOutcome {
            candidates,
            context_summary: context.to_string(),
            template_id: template.id,
            model: request
                .model
                .unwrap_or(&self.config.ollama.model)
                .to_string(),
        })
    }

    pub fn summarize_session(&self, messages: &[HistoryMessage]) -> Result<ContextSummary> {
        summarize_history(
            &self.client,
            messages,
            self.config.general.context_max_tokens,
        )
    }

    pub fn generate_with_session(
        &self,
        raw_prompt: &str,
        messages: &[HistoryMessage],
        variant_count: usize,
        template_id: &str,
        model: Option<&str>,
    ) -> Result<(GenerateOutcome, ContextSummary)> {
        let summary = self.summarize_session(messages)?;
        let outcome = self.generate(GenerateRequest {
            raw_prompt,
            context_summary: &summary.text,
            variant_count,
            template_id,
            model,
        })?;
        Ok((outcome, summary))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_history(
        &self,
        source: &str,
        harness: Option<&str>,
        raw_prompt: &str,
        context_summary: &str,
        template_id: &str,
        candidates: &[Candidate],
        selected: Option<&Candidate>,
        model: &str,
    ) -> Result<HistoryEntry> {
        let entry = HistoryEntry::new(
            source,
            harness.map(ToOwned::to_owned),
            raw_prompt,
            context_summary,
            template_id,
            candidates.to_vec(),
            selected.cloned(),
            model,
        );
        self.history.append(&entry)?;
        Ok(entry)
    }

    pub fn test(
        &self,
        candidate: &str,
        test_input: &str,
        model: Option<&str>,
    ) -> Result<TestResult> {
        let output = test_candidate(&self.client, candidate, test_input, model)?;
        Ok(TestResult {
            candidate_index: 1,
            candidate_label: "candidate".to_string(),
            output,
        })
    }

    pub fn test_candidates(
        &self,
        candidates: &[(usize, String, String)],
        test_input: &str,
        model: Option<&str>,
    ) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();
        for (index, label, content) in candidates {
            let output = test_candidate(&self.client, content, test_input, model)?;
            results.push(TestResult {
                candidate_index: *index,
                candidate_label: label.clone(),
                output,
            });
        }
        Ok(results)
    }

    pub fn evaluate(
        &self,
        test_input: &str,
        results: &[TestResult],
        model: Option<&str>,
    ) -> Result<EvaluationResult> {
        let judge = model.unwrap_or_else(|| self.config.resolved_judge_model());
        evaluate_candidates(&self.client, test_input, results, Some(judge))
    }

    pub fn save(
        &self,
        title: &str,
        content: &str,
        tags: Vec<String>,
        source: &str,
        origin: Option<String>,
    ) -> Result<SavedPrompt> {
        self.library.save(title, content, tags, source, origin)
    }

    pub fn template(&self, id: &str) -> Result<Template> {
        self.templates.get(id)
    }

    pub fn templates_list(&self) -> Result<Vec<Template>> {
        self.templates.list()
    }

    pub fn save_template(&self, template: Template) -> Result<Template> {
        self.templates.save(template)
    }

    pub fn delete_template(&self, id: &str) -> Result<()> {
        self.templates.delete(id)
    }

    pub fn require_candidate(candidates: &[Candidate], selection: usize) -> Result<&Candidate> {
        if selection == 0 || selection > candidates.len() {
            return Err(PromptFilterError::InvalidInput(format!(
                "candidate index must be between 1 and {}",
                candidates.len()
            )));
        }
        Ok(&candidates[selection - 1])
    }
}

/// Convenience wrapper that uses a caller-provided chat client. Primarily useful
/// for tests and embedding prompt-filter in other tools.
pub fn generate_with_client<C: ChatClient>(
    client: &C,
    raw_prompt: &str,
    context_summary: &str,
    template: &Template,
    variant_count: usize,
    model: Option<&str>,
) -> Result<Vec<Candidate>> {
    generate_candidates(
        client,
        raw_prompt,
        context_summary,
        template,
        variant_count,
        model,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::new_id;

    fn temp_config() -> (Config, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("prompt-filter-engine-{}", new_id("test")));
        let mut config = Config::default();
        config.ollama.endpoint = "http://127.0.0.1:1".into();
        config.ollama.model = "test".into();
        (config, root)
    }

    #[test]
    fn require_candidate_bounds() {
        let candidates = vec![Candidate::new(1, "A", "x")];
        assert!(PromptFilterEngine::require_candidate(&candidates, 1).is_ok());
        assert!(PromptFilterEngine::require_candidate(&candidates, 0).is_err());
        assert!(PromptFilterEngine::require_candidate(&candidates, 2).is_err());
    }

    #[test]
    fn config_roundtrip_is_available() {
        let (config, root) = temp_config();
        let path = root.join("config.toml");
        config.save(Some(&path)).unwrap();
        let loaded = Config::load(Some(&path)).unwrap();
        assert_eq!(loaded.ollama.model, "test");
        std::fs::remove_dir_all(root).ok();
    }
}
