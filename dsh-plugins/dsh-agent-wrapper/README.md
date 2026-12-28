# dsh-agent-wrapper — Prompt enhancer for DeepSeek Harness

发送前打磨提示词：把输入框里的口语化草稿改写为 1–9 个结构化提示词候选，
审阅后选一个回填到草稿中。**不会自动发送**，按 Send 仍由你决定。

这是 [agent-wrapper](../../README.md) 的 DeepSeek Harness 插件复刻版：
保留原项目的多候选策略、Ollama / OpenAI 兼容端点、开发/出图/通用模式与
上下文关联，交互入口改为 Harness 输入框。

## 使用

1. 在输入框写一个草稿。
2. 点击输入框工具行右侧的星芒按钮（**增强提示词**）。没有草稿时点击它会直接打开设置。
3. 输入框上方出现候选面板：每个候选有标签、字符数和完整正文。
4. 点击 **使用** 将草稿替换为该候选；点击 **复制** 只写剪贴板。
5. 自己检查后按 Send。

面板头部可以临时切换模式（开发 / 出图 / 通用）与候选数（1–9），以及是否
携带会话上下文；**设置** 中修改并保存插件默认配置。请求进行中可以 **取消**。
若生成后你继续修改了草稿，面板会提示；此时“使用”需要再点一次 **确认覆盖**。

启用 **输入停顿后自动增强** 后，草稿停止变化 1.5 秒会自动生成候选（默认关闭）；
开启时星芒按钮右下角会显示一个圆点，面板设置页不会自动触发。

### 智能体工具

插件同时注册模型工具 `enhance_prompt`，与面板复用同一套增强逻辑：

| 参数 | 说明 |
| --- | --- |
| `draft`（必填） | 要改写的草稿 |
| `mode` | `dev`（默认）、`image`、`general` |
| `count` | 1–9，默认取配置中的候选数 |
| `include_context` | 是否附带当前会话上下文，默认取配置 |
| `context` | 额外附带的文本 |

工具返回候选正文，不会发送消息。适合用户直接要求“帮我润色/结构化这段提示词”。

## 配置

配置保存在当前 profile 的插件条目中：插件面板右上角的 **设置** 可修改并保存，
也可直接编辑 profile 的 `cordis.patch.yml`。插件带上下文预览与错误详情，
但未导出 Cordis Config schema，因此这些字段不会出现在 DSH 自身的 Settings
表单里。

| 字段 | 默认值 | 说明 |
| --- | --- | --- |
| `provider` | `ollama` | `ollama` 或 `openai`（OpenAI 兼容端点） |
| `endpoint` | `http://localhost:11434` | 服务地址 |
| `model` | `qwen3.5:9b` | 模型名 |
| `apiKey` | 空 | OpenAI 兼容端点的可选 Bearer 密钥，保存在 profile 配置中 |
| `timeoutSecs` | `120` | 模型请求超时 |
| `temperature` | `0.7` | 采样温度 |
| `candidateCount` | `3` | 默认候选数（1–9） |
| `mode` | `dev` | 默认模式：`dev` / `image` / `general` |
| `includeAgentContext` | `true` | 是否默认附带当前会话上下文 |
| `autoIdle` | `false` | 输入停顿后自动增强 |

端点行为与原项目一致：

- Ollama 使用原生 `/api/chat`；地址以 `/v1` 结尾或包含 `/v1/` 时改用
  OpenAI 兼容的 `/v1/chat/completions`。
- OpenAI 兼容端点自动补 `/v1`，并剥离结尾的 `/chat/completions`。
- **获取模型列表** 会探测 `/api/tags` 或 `/v1/models`。

## 上下文与隐私

- 只有你触发增强（或开启自动增强且停顿发生）时，草稿与可选上下文才会发送到
  你配置的模型端点。
- 上下文包括当前 DSH 会话的近期用户/助手消息、会话工作目录的绝对路径、
  Git 分支与 `git status` 变更明细；模型始终只收到配置端点，不会收到 API 密钥。
- 候选面板的 **发送给模型的上下文** 可展开查看本次实际发送的上下文文本
  （增强失败时不会展示已收集的上下文，只显示错误与技术详情）。
- 关闭 **携带会话上下文** 后只发送草稿本身。
- API 密钥只保存在 profile 配置中，界面永远不会回显；设置中的
  **清除已保存的密钥** 可将其移除，也可在 `cordis.patch.yml` 中将 `apiKey` 置空。

## 限制

- 交互 UI 只在 DSH Web 界面中提供；其他表面使用 `enhance_prompt` 工具。
- 插件不包含原桌面应用的全局快捷键、托盘、剪贴板热键与 `aw` PTY 包装器；
  Harness 输入框与 Send 按钮承担了“回填但不发送”的职责。
- 插件通过 Harness Host 发起 HTTP 请求，端点必须能从 Host 访问。
- 候选质量取决于所配置的模型；解析失败时会报错并允许重试/换模型。
- 回填使用 Harness 的“替换整段草稿为纯文本”接口；原草稿里的 `@` 引用 chip
  会变成纯文本（面板会提示）。提交/发送阶段会禁用增强与回填操作。

## 文件

- `index.js` — Host 入口：可选 webServer/tools 注入（不依赖 DSH 安装作用域的包）。
- `client.js` — 自包含的浏览器模块：触发按钮、候选面板、设置面板。
- `lib/` — 提示词模板、候选解析、模型客户端、上下文收集、增强、配置与路由。
- `templates/` — 与上游一致的 LangGPT / meta-prompt 模板（Apache-2.0）。
- `locale/` — 插件列表与详情页的中英文标题/描述。

## 开发与测试

```bash
# 纯 Node 核心测试（不启动 Harness）
node --test test/*.test.mjs

# 语法检查
node --check index.js && node --check client.js
```

修改文件后，在 **插件** 页对已安装的 `@local/dsh-agent-wrapper` 行执行一次启用
（`enabled: true`）即可触发 profile 重组与 Client HMR。

## 许可

Apache-2.0。版权与第三方归属见 `LICENSE` 与 `NOTICE`。
提示词结构沿用上游 agent-wrapper 的 LangGPT 模板与原创 meta-prompt。
