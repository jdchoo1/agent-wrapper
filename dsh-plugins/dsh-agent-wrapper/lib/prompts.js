// Prompt assembly ported from agent-wrapper core/src/meta_prompt.rs and
// core/templates/*.md (Apache-2.0).

export const META_PROMPT = `你是「提示词增强器」，不是任务执行者。输入是用户的口语化草稿；你的输出是 {{count}} 个可直接发送给 Agent 的完整提示词。

硬性规则：
1. 保留用户原意、专有名词、变量占位符和已有硬约束；
2. 不新增用户没有提出的需求或事实；
3. 对未指定的信息，不要强行假设唯一方案；用“待确认”或保留占位符；
4. 补全目标、上下文、约束、交付物、验收标准、边界与禁止项；
5. 每个候选必须完整、可直接使用，不能只给修改建议；
6. 候选之间必须有明确侧重点差异，不要只换措辞；
7. 每个候选的正文只能是重写后的提示词，不要包含解释、前言、修改建议或对草稿的回答；
8. @@CANDIDATE@@ 必须正好出现 {{count}} 次，少于 {{count}} 次视为失败；每个候选保持精炼，避免因过长被截断；
9. @@CANDIDATE@@ 标签单独占一行，正文从下一行开始；正文中不要出现该标记；最后输出 @@END@@。

本次模式：{{mode_label}}
候选数量：{{count}}
候选侧重：
{{variant_guidance}}

输出结构参考以下 LangGPT 模板（根据任务删减，不要机械照抄）：
{{structure}}

输出格式（严格遵守，不要输出 JSON，也不要把整个输出包进代码块或添加额外说明）：
@@CANDIDATE@@ <候选标签>
<完整提示词正文>
@@CANDIDATE@@ <候选标签>
<完整提示词正文>
...
@@END@@

@@CANDIDATE@@ 必须正好出现 {{count}} 次；正文可包含 Markdown；最后以 @@END@@ 结束。`;

export const LANGGPT_DEV = `# Role: <角色名称>

## Profile
- Author: <作者>
- Version: 1.0
- Language: <语言>
- Description: <这个角色是谁、擅长什么、为谁服务>

## Goal
- Outcome: <本提示词要交付的具体结果>
- Done Criteria: <如何判断任务完成且质量合格>
- Non-Goals: <明确不做什么，避免范围蔓延>

## Skills
1. <核心技能>
2. <辅助技能>

## Rules
1. <必须遵守的硬约束>
2. <禁止事项和边界>
3. <不要臆造事实或越过授权范围>

## Workflow
1. <第一步做什么>
2. <第二步做什么>
3. <如何自检并交付>

## Output
- <输出格式、结构、字段名、语言和长度要求>`;

export const LANGGPT_IMAGE = `# Role: E-commerce Visual Prompt

## Subject
- <主体、产品、人物或场景的核心描述>

## Scene
- <使用场景、环境、背景、氛围>

## Style
- <摄影/插画/3D/胶片/商业广告等风格>

## Composition
- <主体位置、景别、视角、留白、层次>

## Lighting
- <主光、辅光、轮廓光、色温、时间感>

## Materials / Details
- <材质、纹理、颜色、细节、道具>

## Text / Layout
- <画面文字内容、字体风格、排版位置；无文字时写 none>

## Aspect Ratio
- <比例，例如 1:1、3:4、16:9、9:16>

## Negative Prompt
- <不希望出现的元素、伪影、文字错误、低质量特征>`;

export const MODES = ['dev', 'image', 'general'];

export function normalizeMode(value) {
  const key = String(value ?? '').trim().toLowerCase();
  return MODES.includes(key) ? key : 'dev';
}

export function modeLabel(mode) {
  switch (normalizeMode(mode)) {
    case 'image':
      return '出图';
    case 'general':
      return '通用';
    default:
      return '开发';
  }
}

const VARIANT_GUIDANCE = {
  dev: [
    '候选 1（严谨开发版）：完整 LangGPT 结构，补全目标、技术约束、交付物、验收标准、边界与禁止项。',
    '候选 2（工程简报版）：更短，保留目标、约束、交付物和验收标准，适合快速开发任务。',
    '候选 3（边界与验收版）：重点补错误处理、边界条件、非目标、测试用例和回滚方式。',
    '候选 4（最小改动版）：最大限度保留原草稿结构，只补必要约束和验收标准。',
    '候选 5（风险审查版）：强调安全、权限、兼容性、失败处理和禁止事项。',
  ],
  image: [
    '候选 1（产品主图版）：主体清晰、棚拍、干净背景、商业质感，适合电商主图。',
    '候选 2（场景氛围版）：生活方式场景、环境光、材质和氛围，适合种草图。',
    '候选 3（海报/文字版）：强调构图、留白、文字排版、比例和负面提示。',
    '候选 4（极简高级版）：更克制的元素、留白和高级质感，避免堆砌。',
    '候选 5（多图/参考图版）：补充参考图约束、主体一致性和多图关系。',
  ],
  general: [
    '候选 1（LangGPT 结构化版）：用 Role/Profile/Goal/Skills/Rules/Workflow/Output 组织。',
    '候选 2（简洁直接版）：保留核心意图，减少冗余，适合轻量任务。',
    '候选 3（细节补全版）：补全上下文、约束、输出格式和验收标准。',
    '候选 4（反向约束版）：强调不要做什么、边界和失败处理。',
    '候选 5（示例驱动版）：在提示词中加入输入/输出示例或判断标准。',
  ],
};

export function variantGuidance(mode, count) {
  const lines = VARIANT_GUIDANCE[normalizeMode(mode)];
  const selected = lines.slice(0, count).map(line => `- ${line}`);
  if (count > lines.length) {
    for (let index = lines.length + 1; index <= count; index++) {
      selected.push(`- 候选 ${index}：结合以上侧重点的另一种组合，保持与前面候选明显不同。`);
    }
  }
  if (count === 1) {
    selected.length = 1;
    selected.push('- 只生成 1 个候选，优先保证完整、可直接使用。');
  }
  return selected.join('\n');
}

export function buildSystemPrompt(mode, count) {
  const normalizedMode = normalizeMode(mode);
  const safeCount = Math.max(1, Math.min(9, Number(count) || 3));
  const structure = normalizedMode === 'image' ? LANGGPT_IMAGE : LANGGPT_DEV;
  return META_PROMPT
    .replaceAll('{{mode_label}}', modeLabel(normalizedMode))
    .replaceAll('{{count}}', String(safeCount))
    .replaceAll('{{variant_guidance}}', variantGuidance(normalizedMode, safeCount))
    .replaceAll('{{structure}}', structure);
}

export function buildUserPrompt(draft, context) {
  let prompt = `原始草稿：\n${String(draft ?? '').trim()}`;
  const trimmedContext = typeof context === 'string' ? context.trim() : '';
  if (trimmedContext) {
    prompt += `\n\n可选上下文：\n${trimmedContext}`;
  }
  return prompt;
}
