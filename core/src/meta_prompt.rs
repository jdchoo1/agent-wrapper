//! Builds the enhancement prompt: an independently written meta-prompt plus
//! LangGPT-style output structures.

use crate::config::EnhanceMode;

const META_PROMPT: &str = include_str!("../templates/meta_prompt.md");
const LANGGPT_DEV: &str = include_str!("../templates/langgpt_dev.md");
const LANGGPT_IMAGE: &str = include_str!("../templates/langgpt_image.md");

pub fn build_system_prompt(mode: EnhanceMode, count: usize) -> String {
    let count = count.clamp(1, 9);
    let guidance = variant_guidance(mode, count);
    let structure = match mode {
        EnhanceMode::Image => LANGGPT_IMAGE,
        EnhanceMode::Dev | EnhanceMode::General => LANGGPT_DEV,
    };
    META_PROMPT
        .replace("{{mode_label}}", mode.label())
        .replace("{{count}}", &count.to_string())
        .replace("{{variant_guidance}}", &guidance)
        .replace("{{structure}}", structure)
}

pub fn build_user_prompt(draft: &str, context: Option<&str>) -> String {
    let mut prompt = format!("原始草稿：\n{}", draft.trim());
    if let Some(context) = context.map(str::trim).filter(|value| !value.is_empty()) {
        prompt.push_str("\n\n可选上下文：\n");
        prompt.push_str(context);
    }
    prompt
}

fn variant_guidance(mode: EnhanceMode, count: usize) -> String {
    let lines: &[&str] = match mode {
        EnhanceMode::Dev => &[
            "候选 1（严谨开发版）：完整 LangGPT 结构，补全目标、技术约束、交付物、验收标准、边界与禁止项。",
            "候选 2（工程简报版）：更短，保留目标、约束、交付物和验收标准，适合快速开发任务。",
            "候选 3（边界与验收版）：重点补错误处理、边界条件、非目标、测试用例和回滚方式。",
            "候选 4（最小改动版）：最大限度保留原草稿结构，只补必要约束和验收标准。",
            "候选 5（风险审查版）：强调安全、权限、兼容性、失败处理和禁止事项。",
        ],
        EnhanceMode::Image => &[
            "候选 1（产品主图版）：主体清晰、棚拍、干净背景、商业质感，适合电商主图。",
            "候选 2（场景氛围版）：生活方式场景、环境光、材质和氛围，适合种草图。",
            "候选 3（海报/文字版）：强调构图、留白、文字排版、比例和负面提示。",
            "候选 4（极简高级版）：更克制的元素、留白和高级质感，避免堆砌。",
            "候选 5（多图/参考图版）：补充参考图约束、主体一致性和多图关系。",
        ],
        EnhanceMode::General => &[
            "候选 1（LangGPT 结构化版）：用 Role/Profile/Goal/Skills/Rules/Workflow/Output 组织。",
            "候选 2（简洁直接版）：保留核心意图，减少冗余，适合轻量任务。",
            "候选 3（细节补全版）：补全上下文、约束、输出格式和验收标准。",
            "候选 4（反向约束版）：强调不要做什么、边界和失败处理。",
            "候选 5（示例驱动版）：在提示词中加入输入/输出示例或判断标准。",
        ],
    };

    let mut selected: Vec<String> = lines
        .iter()
        .take(count)
        .map(|line| format!("- {line}"))
        .collect();
    if count > lines.len() {
        for index in lines.len() + 1..=count {
            selected.push(format!(
                "- 候选 {index}：结合以上侧重点的另一种组合，保持与前面候选明显不同。"
            ));
        }
    }
    if count == 1 {
        selected.truncate(1);
        selected.push("- 只生成 1 个候选，优先保证完整、可直接使用。".to_string());
    }
    selected.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_prompt_has_langgpt_structure_and_marker_contract() {
        let prompt = build_system_prompt(EnhanceMode::Dev, 3);
        assert!(prompt.contains("## Profile"));
        assert!(prompt.contains("## Workflow"));
        assert!(prompt.contains("候选 3"));
        assert!(prompt.contains("@@CANDIDATE@@"));
        assert!(prompt.contains("@@END@@"));
    }

    #[test]
    fn image_prompt_has_image_structure() {
        let prompt = build_system_prompt(EnhanceMode::Image, 3);
        assert!(prompt.contains("## Composition"));
        assert!(prompt.contains("## Negative Prompt"));
    }

    #[test]
    fn user_prompt_includes_context_when_present() {
        let prompt = build_user_prompt("帮我加登录", Some("Rust + React"));
        assert!(prompt.contains("帮我加登录"));
        assert!(prompt.contains("Rust + React"));
    }
}
