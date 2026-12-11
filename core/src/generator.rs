use crate::candidates::{parse_candidates, Candidate};
use crate::error::{PromptFilterError, Result};
use crate::ollama::{ChatClient, ChatOptions};
use crate::templates::Template;

pub struct CandidateGenerator<'a, C: ChatClient> {
    client: &'a C,
}

impl<'a, C: ChatClient> CandidateGenerator<'a, C> {
    pub fn new(client: &'a C) -> Self {
        Self { client }
    }

    pub fn generate(
        &self,
        raw_prompt: &str,
        context_summary: &str,
        template: &Template,
        variant_count: usize,
        model: Option<&str>,
    ) -> Result<Vec<Candidate>> {
        if raw_prompt.trim().is_empty() {
            return Err(PromptFilterError::InvalidInput(
                "raw prompt must not be empty".to_string(),
            ));
        }
        let count = variant_count.clamp(1, 5);
        let rendered = template.render(context_summary, raw_prompt, count);
        let system = format!(
            "{rendered}\n\n只输出候选本身，不要解释、不要前言后语、不要使用 markdown 代码块。"
        );
        let user = format!(
            "请严格按系统提示中的格式输出 {count} 条候选。用户原始需求已经包含在系统提示中，请直接开始输出。"
        );
        let output = self.client.chat(
            &system,
            &user,
            ChatOptions {
                model: model.map(ToOwned::to_owned),
                temperature: 0.7,
                max_tokens: Some((2048 + count as u32 * 1024).min(8192)),
            },
        )?;

        let candidates = parse_candidates(&output, count)?;
        if candidates.is_empty() {
            return Err(PromptFilterError::NoCandidates);
        }
        Ok(candidates)
    }
}

pub fn generate_candidates<C: ChatClient>(
    client: &C,
    raw_prompt: &str,
    context_summary: &str,
    template: &Template,
    variant_count: usize,
    model: Option<&str>,
) -> Result<Vec<Candidate>> {
    CandidateGenerator::new(client).generate(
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
    use crate::error::Result;
    use crate::templates::TemplateStore;
    use crate::util::new_id;

    fn default_template() -> crate::templates::Template {
        let root = std::env::temp_dir().join(format!("prompt-filter-generator-{}", new_id("test")));
        TemplateStore::new(root)
            .get(crate::config::DEFAULT_TEMPLATE_ID)
            .unwrap()
    }

    struct FakeClient {
        reply: String,
        seen_system: std::cell::RefCell<String>,
    }

    impl ChatClient for FakeClient {
        fn chat(&self, system: &str, _user: &str, _options: ChatOptions) -> Result<String> {
            *self.seen_system.borrow_mut() = system.to_string();
            Ok(self.reply.clone())
        }

        fn list_models(&self) -> Result<Vec<String>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn renders_template_and_parses_candidates() {
        let client = FakeClient {
            reply: "[1]【A】：one\n[2]【B】：two".into(),
            seen_system: Default::default(),
        };
        let template = default_template();
        let candidates = generate_candidates(&client, "RAW", "CTX", &template, 2, None).unwrap();
        assert_eq!(candidates.len(), 2);
        let system = client.seen_system.borrow().clone();
        assert!(system.contains("RAW"));
        assert!(system.contains("CTX"));
    }

    #[test]
    fn rejects_empty_prompt() {
        let client = FakeClient {
            reply: "unused".into(),
            seen_system: Default::default(),
        };
        let template = default_template();
        assert!(generate_candidates(&client, "  ", "CTX", &template, 3, None).is_err());
    }
}
