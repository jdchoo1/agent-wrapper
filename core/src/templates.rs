use crate::config::DEFAULT_TEMPLATE_ID;
use crate::error::{PromptFilterError, Result};
use crate::util::{atomic_write, now_millis, slugify};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const CONTEXT_SUMMARY_SYSTEM_PROMPT: &str = r#"# 上下文摘要系统提示词
你是会话摘要工具，任务：压缩下面的 Agent 对话历史，保留对理解用户新需求最重要的信息。
规则：
1. 输出为精简文本，不要多余解释、不要markdown标题；
2. 保留：当前项目目标、技术栈、已经达成的共识、未解决问题、约定好的交付规范；
3. 删除：闲聊、重复内容、已经完成的细节、无关试错；
4. 控制长度，尽量紧凑，适合给后续提示词增强使用；
5. 如果历史为空，直接输出：无前置上下文。

下面是对话历史：
{{history_content}}"#;

pub const DEFAULT_ENHANCE_TEMPLATE: &str = r#"# 提示词增强主模板
你是提示词打磨专家，本地提示词增强器 prompt-filter。
已有上下文：
{{context_summary}}

用户原始粗略需求：
{{raw_prompt}}

任务：基于上下文和用户原始需求，生成 {{variant_count}} 条不同侧重点、高质量的提示词，用于发给 Claude / DeepSeek / 绘图 Agent。
要求：
1. 不篡改用户本意，不额外增加不存在的需求；
2. 三条分别是：
   - 版本1【严谨开发版】：适合系统开发、代码、架构，补全约束、交付物、验收标准、边界条件；
   - 版本2【简洁直接版】：精简、少冗余，适合快速询问、确认、轻量任务；
   - 版本3【细节交付版】：适合电商出图、产品描述、交付规范，补充输出格式、风格、约束；
3. 输出格式严格：
[1]【严谨开发版】：xxx
[2]【简洁直接版】：xxx
[3]【细节交付版】：xxx
4. 不要额外解释、不要前言后语，只输出上面三条。"#;

pub const EVALUATION_SYSTEM_PROMPT: &str = r#"# 提示词评估专家
你是严格的提示词评估专家。用户会给出一个测试输入，以及若干候选提示词在本地模型上的实际输出。
请从以下维度评估每个候选：
- 是否准确理解用户意图；
- 指令是否可执行、边界是否清楚；
- 输出是否完整、可交付；
- 是否存在过度约束、臆造需求或遗漏关键信息。

严格输出 JSON，不要使用 markdown 代码块：
{
  "scores": [
    {"index": 1, "score": 1-10, "reason": "简短理由"}
  ],
  "winner": 1,
  "summary": "一句话总结"
}
index 必须与候选序号一致；winner 必须是 1 到候选数量之间的整数；如果无法判断，winner 填 0。"#;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Template {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub content: String,
    #[serde(default)]
    pub builtin: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "now_millis")]
    pub created_at: i64,
    #[serde(default = "now_millis")]
    pub updated_at: i64,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

impl Template {
    pub fn render(&self, context: &str, raw_prompt: &str, variant_count: usize) -> String {
        let context = if context.trim().is_empty() {
            "无前置上下文"
        } else {
            context.trim()
        };
        let mut rendered = self
            .content
            .replace("{{context_summary}}", context)
            .replace("{{context}}", context)
            .replace("{{raw_prompt}}", raw_prompt)
            .replace("{{prompt}}", raw_prompt)
            .replace("{{variant_count}}", &variant_count.to_string())
            .replace("{{count}}", &variant_count.to_string());

        // A user template may only contain instructions. Keep the raw prompt visible
        // so the model always has the text it is supposed to refine.
        if !self.content.contains("{{raw_prompt}}") && !self.content.contains("{{prompt}}") {
            rendered.push_str("\n\n用户原始需求：\n");
            rendered.push_str(raw_prompt);
        }
        rendered
    }
}

fn builtin_templates() -> Vec<Template> {
    vec![
        Template {
            id: DEFAULT_TEMPLATE_ID.to_string(),
            name: "默认增强模板".to_string(),
            description: "生成严谨开发版、简洁直接版、细节交付版三条候选。".to_string(),
            content: DEFAULT_ENHANCE_TEMPLATE.to_string(),
            builtin: true,
            tags: vec!["default".to_string(), "general".to_string()],
            created_at: 0,
            updated_at: 0,
            metadata: BTreeMap::new(),
        },
        Template {
            id: "rigorous".to_string(),
            name: "严谨开发版".to_string(),
            description: "只生成一条偏工程实现、强调约束与验收标准的候选。".to_string(),
            content: r#"你是严谨的软件工程提示词专家。已有上下文：
{{context_summary}}

用户原始需求：
{{raw_prompt}}

请把它改写为一条可直接交给开发 Agent 的提示词，必须包含：目标、技术约束、交付物、验收标准、边界条件、禁止事项。直接输出提示词正文，不要解释。"#
                .to_string(),
            builtin: true,
            tags: vec!["development".to_string()],
            created_at: 0,
            updated_at: 0,
            metadata: BTreeMap::new(),
        },
        Template {
            id: "concise".to_string(),
            name: "简洁直接版".to_string(),
            description: "只生成一条精简、低冗余的候选。".to_string(),
            content: r#"你是简洁提示词专家。已有上下文：
{{context_summary}}

用户原始需求：
{{raw_prompt}}

请改写成一条简明、直接、可执行的提示词，删除闲聊和冗余，只保留必要信息。直接输出提示词正文，不要解释。"#
                .to_string(),
            builtin: true,
            tags: vec!["concise".to_string()],
            created_at: 0,
            updated_at: 0,
            metadata: BTreeMap::new(),
        },
        Template {
            id: "delivery".to_string(),
            name: "细节交付版".to_string(),
            description: "只生成一条补充输出格式、风格和交付约束的候选。".to_string(),
            content: r#"你是交付规范提示词专家。已有上下文：
{{context_summary}}

用户原始需求：
{{raw_prompt}}

请改写成一条偏交付的提示词，补充输出格式、风格、受众、质量标准和验收方式；不要臆造用户没有提出的业务需求。直接输出提示词正文，不要解释。"#
                .to_string(),
            builtin: true,
            tags: vec!["delivery".to_string()],
            created_at: 0,
            updated_at: 0,
            metadata: BTreeMap::new(),
        },
    ]
}

pub struct TemplateStore {
    root: PathBuf,
}

impl TemplateStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn from_config(config: &crate::config::Config) -> Result<Self> {
        Ok(Self::new(config.templates_dir()?))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn list(&self) -> Result<Vec<Template>> {
        // A user template with the same id overrides the built-in entry while it
        // exists. Deleting the override restores the built-in.
        let mut by_id: BTreeMap<String, Template> = builtin_templates()
            .into_iter()
            .map(|template| (template.id.clone(), template))
            .collect();
        for template in self.list_user()? {
            by_id.insert(template.id.clone(), template);
        }
        let mut templates: Vec<Template> = by_id.into_values().collect();
        templates.sort_by(|left, right| {
            right
                .builtin
                .cmp(&left.builtin)
                .then_with(|| left.name.cmp(&right.name))
        });
        Ok(templates)
    }

    fn list_user(&self) -> Result<Vec<Template>> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let mut templates = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(|e| PromptFilterError::io(&self.root, e))? {
            let entry = entry.map_err(|e| PromptFilterError::io(&self.root, e))?;
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("toml") {
                continue;
            }
            let contents =
                fs::read_to_string(&path).map_err(|e| PromptFilterError::io(&path, e))?;
            let template: Template = toml::from_str(&contents).map_err(|error| {
                PromptFilterError::Config(format!(
                    "could not parse template {}: {error}",
                    path.display()
                ))
            })?;
            templates.push(template);
        }
        templates.sort_by(|left, right| left.name.cmp(&right.name));
        Ok(templates)
    }

    pub fn get(&self, id: &str) -> Result<Template> {
        let path = self.path_for(id)?;
        if let Some(contents) = crate::util::read_optional(&path)? {
            return toml::from_str(&contents).map_err(|error| {
                PromptFilterError::Config(format!(
                    "could not parse template {}: {error}",
                    path.display()
                ))
            });
        }
        if let Some(template) = builtin_templates().into_iter().find(|item| item.id == id) {
            return Ok(template);
        }
        Err(PromptFilterError::NotFound(format!("template '{id}'")))
    }

    pub fn save(&self, mut template: Template) -> Result<Template> {
        validate_id(&template.id)?;
        let overrides_builtin = builtin_templates()
            .iter()
            .any(|item| item.id == template.id);
        if overrides_builtin {
            template
                .metadata
                .insert("overrides_builtin".to_string(), "true".to_string());
        }
        template.builtin = false;
        template.updated_at = now_millis();
        if template.created_at <= 0 {
            template.created_at = template.updated_at;
        }
        let path = self.path_for(&template.id)?;
        let contents = toml::to_string_pretty(&template)?;
        atomic_write(&path, contents.as_bytes())?;
        Ok(template)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        let path = self.path_for(id)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if builtin_templates().iter().any(|item| item.id == id) {
                    Err(PromptFilterError::InvalidInput(format!(
                        "built-in template '{id}' has no user override to delete"
                    )))
                } else {
                    Err(PromptFilterError::NotFound(format!("template '{id}'")))
                }
            }
            Err(error) => Err(PromptFilterError::io(&path, error)),
        }
    }

    pub fn export(&self, id: &str, destination: &Path) -> Result<()> {
        let template = self.get(id)?;
        let contents = toml::to_string_pretty(&template)?;
        atomic_write(destination, contents.as_bytes())
    }

    pub fn import(&self, source: &Path) -> Result<Template> {
        let contents = fs::read_to_string(source).map_err(|e| PromptFilterError::io(source, e))?;
        let mut template: Template = toml::from_str(&contents).map_err(|error| {
            PromptFilterError::Config(format!("could not parse {}: {error}", source.display()))
        })?;
        if template.id.trim().is_empty() {
            template.id = slugify(&template.name);
        }
        self.save(template)
    }

    pub fn save_candidate(&self, title: &str, content: &str) -> Result<Template> {
        let id = format!("saved-{}-{}", slugify(title), now_millis());
        self.save(Template {
            id,
            name: title.to_string(),
            description: "Saved from a prompt-filter candidate".to_string(),
            content: content.to_string(),
            builtin: false,
            tags: vec!["saved".to_string(), "candidate".to_string()],
            created_at: now_millis(),
            updated_at: now_millis(),
            metadata: BTreeMap::from([("kind".to_string(), "candidate".to_string())]),
        })
    }

    fn path_for(&self, id: &str) -> Result<PathBuf> {
        validate_id(id)?;
        Ok(self.root.join(format!("{id}.toml")))
    }
}

fn validate_id(id: &str) -> Result<()> {
    let valid = !id.trim().is_empty()
        && id.len() <= 80
        && id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
    if valid {
        Ok(())
    } else {
        Err(PromptFilterError::InvalidInput(format!(
            "template id must contain only letters, digits, '-' or '_': '{id}'"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::new_id;

    fn temp_store() -> (TemplateStore, PathBuf) {
        let root = std::env::temp_dir().join(format!("prompt-filter-templates-{}", new_id("test")));
        fs::create_dir_all(&root).unwrap();
        (TemplateStore::new(&root), root)
    }

    #[test]
    fn builtin_list_contains_default() {
        let (store, root) = temp_store();
        let templates = store.list().unwrap();
        assert!(templates.iter().any(|item| item.id == DEFAULT_TEMPLATE_ID));
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn renders_placeholders() {
        let (store, root) = temp_store();
        let template = store.get(DEFAULT_TEMPLATE_ID).unwrap();
        let rendered = template.render("CTX", "RAW", 3);
        assert!(rendered.contains("CTX"));
        assert!(rendered.contains("RAW"));
        assert!(rendered.contains("3"));
        assert!(!rendered.contains("{{context_summary}}"));
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn saves_and_deletes_user_template() {
        let (store, root) = temp_store();
        let template = Template {
            id: "my-template".into(),
            name: "Mine".into(),
            description: String::new(),
            content: "hello {{raw_prompt}}".into(),
            builtin: false,
            tags: vec![],
            created_at: 0,
            updated_at: 0,
            metadata: BTreeMap::new(),
        };
        store.save(template).unwrap();
        assert_eq!(store.get("my-template").unwrap().name, "Mine");
        store.delete("my-template").unwrap();
        assert!(store.get("my-template").is_err());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn user_override_replaces_builtin_until_deleted() {
        let (store, root) = temp_store();
        let original = store.get(DEFAULT_TEMPLATE_ID).unwrap();
        assert!(original.builtin);

        let template = Template {
            id: DEFAULT_TEMPLATE_ID.into(),
            name: "Custom default".into(),
            description: String::new(),
            content: "custom {{raw_prompt}}".into(),
            builtin: false,
            tags: vec![],
            created_at: 0,
            updated_at: 0,
            metadata: BTreeMap::new(),
        };
        let saved = store.save(template).unwrap();
        assert!(!saved.builtin);
        assert_eq!(
            store.get(DEFAULT_TEMPLATE_ID).unwrap().name,
            "Custom default"
        );

        let listed = store.list().unwrap();
        let matches: Vec<_> = listed
            .iter()
            .filter(|item| item.id == DEFAULT_TEMPLATE_ID)
            .collect();
        assert_eq!(matches.len(), 1);
        assert!(!matches[0].builtin);

        store.delete(DEFAULT_TEMPLATE_ID).unwrap();
        let restored = store.get(DEFAULT_TEMPLATE_ID).unwrap();
        assert!(restored.builtin);
        assert_eq!(restored.name, "默认增强模板");
        assert!(store.delete(DEFAULT_TEMPLATE_ID).is_err());
        std::fs::remove_dir_all(root).ok();
    }

    #[test]
    fn rejects_path_traversal_ids() {
        let (store, root) = temp_store();
        assert!(store.get("../evil").is_err());
        std::fs::remove_dir_all(root).ok();
    }
}
