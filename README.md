# prompt-filter

> **prompt-filter: refine your prompt locally, before it hits your agent.**

prompt-filter 是一个**本地前置提示词增强代理**。它在消息真正发送给 Agent 之前拦截输入，读取当前会话上下文，调用本地 Ollama 模型生成多条增强候选，用户选择后再把选中的提示词转发给目标 Agent。

它不是“发送后再改写”的 Agent 内部工具，也不是云端提示词服务。主流程是：

```text
输入 → 回车拦截 → 读取上下文 → 本地增强 → 选择候选 → 转发给 Agent
```

同时提供：

- **Terminal Wrapper**：Claude Code / Codex / DeepSeek CLI 等终端 Agent 的主链路。
- **CLI**：一次性增强、测试、评估、沉淀、复用。
- **MCP Server**：Claude Desktop / Codex / Cursor 等 MCP 客户端可主动调用增强能力。
- **Tauri App**：模板编辑、实时预览、模型配置、历史与模板库。
- **本地模板库 / 历史 / 评估**：保留“优化 → 测试 → 评估 → 沉淀 → 复用”闭环。
- **多 Harness 兼容**：Claude Code、Codex、DeepSeek CLI、Pi / Oh My Pi、Hermes；Cursor / Web GUI 使用剪贴板热键旁路。

---

## 为什么需要 prompt-filter

大多数提示词工具是“打开一个网页，输入草稿，复制结果，再回到 Agent”。prompt-filter 把这一步放到 Agent 前面：

- 不改变 Agent 的工作方式；
- 不把 API Key 或提示词发到第三方；
- 利用当前会话历史，而不是孤立地改写一句话；
- 一次生成多条不同侧重点的候选，由用户决定；
- 选中的结果可以测试、评估、保存并在下一次复用。

---

## 快速开始

### 前置条件

- Rust stable（建议 1.82+）
- [Ollama](https://ollama.com/) 正在运行
- 一个本地模型，例如：

```bash
ollama pull qwen3.5:9b
```

prompt-filter **不打包任何模型**，只通过 HTTP 调用你配置的 Ollama / OpenAI-compatible 端点。

### 构建

```bash
cargo build --release
```

产物：

```text
target/release/prompt-filter          # CLI / wrapper 入口
target/release/prompt-filter-wrapper  # 独立 wrapper
target/release/prompt-filter-mcp      # MCP stdio server
```

### 预编译产物

推送 `v*` 标签会触发 `.github/workflows/release.yml`，为 Linux x86_64、macOS Apple Silicon、Windows x86_64 构建上述三个二进制，并自动附加到 GitHub Release：

```bash
git tag v0.1.0
git push origin v0.1.0
```

已发布的版本可直接从 [Releases](https://github.com/jdchoo1/prompt-filter/releases) 下载。

### 初始化并检查连接

```bash
./target/release/prompt-filter config init
./target/release/prompt-filter ollama ping
```

默认配置写入 `~/.prompt-filter/config.toml`。

### 一次性增强

```bash
prompt-filter "帮我加一个登录接口"
prompt-filter "帮我加一个登录接口" --context "项目是 Rust + React，已有 JWT 中间件"
prompt-filter "帮我加一个登录接口" --count 3 --model qwen3.5:9b --json
```

### 启动终端 Wrapper（主入口）

```bash
# Claude Code
prompt-filter run --harness claude-code --cmd "claude"

# Codex
prompt-filter run --harness codex --cmd "codex"

# 任意命令行 Agent（不需要会话上下文）
prompt-filter run --harness none --cmd "my-agent --interactive"
```

进入 wrapper 后：

1. 输入原始草稿，按回车；
2. prompt-filter 读取当前 Agent 会话（如果支持），压缩上下文，调用 Ollama；
3. 终端展示候选；
4. 输入数字选择，或使用下面的快捷键；
5. 选中的内容会被转发给 Agent。

### 快捷键

| 输入 | 行为 |
| --- | --- |
| `1` `2` `3` … | 选择对应候选并转发 |
| `r` / `raw` | 直接发送原始输入，跳过增强 |
| `c` / `cancel` | 丢弃本次输入 |
| `e` / `edit` | 用 `$VISUAL` / `$EDITOR` 编辑选中候选后发送 |
| `s` / `save` | 把候选保存到本地模板库 |
| `:quit` / `:q` / `Ctrl-D` | 退出 wrapper |

增强失败、Ollama 超时或模型返回空内容时，wrapper 会询问是否直接发送原始文本；上下文读取失败时会降级为无上下文增强并打印警告。

---

## 闭环：优化 → 测试 → 评估 → 沉淀 → 复用

### 1. 优化

```bash
prompt-filter enhance "原始草稿" --context "会话摘要" --count 3
```

或直接使用 wrapper。默认模板会生成三条不同侧重点的候选：

- 严谨开发版
- 简洁直接版
- 细节交付版

内置模板还有 `rigorous`、`concise`、`delivery`，以及默认摘要模板和评估模板。

编辑内置模板会创建同名用户覆盖：

```bash
prompt-filter template edit default
prompt-filter template list          # default 现在显示为用户覆盖
prompt-filter template remove default # 删除覆盖，恢复内置默认
```

### 2. 测试

把一个候选放到测试输入上运行：

```bash
prompt-filter test \
  --candidate @candidate.md \
  --input "用户说：帮我加登录" \
  --json
```

### 3. 评估

同时运行多个候选，让评估模型比较输出：

```bash
prompt-filter evaluate \
  --input "用户说：帮我加登录" \
  --candidate @candidate-a.md \
  --candidate @candidate-b.md \
  --candidate @candidate-c.md
```

输出每个候选的 1–10 分、理由、winner 和总结。评估模板要求模型输出严格 JSON；解析失败时会保留原始文本。

### 4. 沉淀

保存一条提示词到本地模板库：

```bash
prompt-filter save \
  --content @candidate.md \
  --title "登录接口实现模板" \
  --tags "backend,auth"
```

也可以把候选保存为增强模板（携带固定正文，作为可复用资产）：

```bash
prompt-filter template save-candidate "登录接口实现模板" --file candidate.md
```

### 5. 复用

```bash
prompt-filter library list
prompt-filter library show <id>
prompt-filter library use <id>      # 打印内容并增加使用次数
prompt-filter library search "登录"
```

在 wrapper 中选择候选后按 `s`，也可以直接保存到模板库。

---

## 配置

默认路径：`~/.prompt-filter/config.toml`

```toml
[ollama]
endpoint = "http://localhost:11434"
model = "qwen3.5:9b"
# judge_model = "qwen3.5:9b"   # 可选；评估时使用
timeout_secs = 120
temperature = 0.7

[general]
default_variant_count = 3
context_max_tokens = 4096
history_limit = 500
auto_save_history = true

[templates]
active_template = "default"

[harness]
# 可选：显式指定会话文件或目录
# claude_code_session_path = "~/.claude/projects/..."
# codex_session_path = "~/.codex/sessions"
# deepseek_session_path = "..."
# hermes_session_path = "..."
# pi_session_path = "..."
# cursor_session_path = "..."

[hotkey]
enabled = false
enhance = "CmdOrCtrl+Shift+P"
clipboard_paste = true
```

环境变量覆盖：

```bash
PROMPT_FILTER_CONFIG=/path/to/config.toml
PROMPT_FILTER_HOME=/path/to/data-dir
PROMPT_FILTER_OLLAMA_ENDPOINT=http://localhost:11434
PROMPT_FILTER_OLLAMA_MODEL=qwen3.5:9b
PROMPT_FILTER_VARIANT_COUNT=3
PROMPT_FILTER_TEMPLATE=default
PROMPT_FILTER_TIMEOUT_SECS=120
```

常用命令：

```bash
prompt-filter config show
prompt-filter config path
prompt-filter config set ollama.model qwen3.5:9b
prompt-filter config set general.default_variant_count 3
```

### 推理模型

部分 Ollama 模型（例如 Qwen3 系列）会先输出 `message.thinking`，再输出最终 `message.content`。prompt-filter 优先使用最终内容；当最终内容为空时会回退到 thinking 文本，避免直接报“没有候选”。如果经常在思考阶段耗尽输出预算，可以：

- 提高 `ollama.timeout_secs`；
- 使用非思考模型；或
- 在 Ollama 侧关闭该模型的 thinking 模式。

---

## MCP Server

MCP 是辅助链路，不是主入口。它适合：

- Agent 已经发送消息后，主动调用增强；
- Claude Desktop / Codex / Cursor 等 MCP 客户端独立调用；
- 模板测试和批量评估。

在 MCP 客户端配置中加入：

```json
{
  "mcpServers": {
    "prompt-filter": {
      "command": "/absolute/path/to/prompt-filter-mcp",
      "env": {
        "PROMPT_FILTER_CONFIG": "/Users/you/.prompt-filter/config.toml"
      }
    }
  }
}
```

如果使用 `cargo run`：

```json
{
  "mcpServers": {
    "prompt-filter": {
      "command": "cargo",
      "args": ["run", "--release", "-p", "prompt-filter-mcp"]
    }
  }
}
```

工具：

| 工具 | 作用 |
| --- | --- |
| `prompt_filter_optimize` | 生成 1–5 条增强候选 |
| `prompt_filter_test` | 在测试输入上运行一个候选 |
| `prompt_filter_evaluate` | 运行多个候选并让评估模型打分 |
| `prompt_filter_save` | 保存到本地模板库 |
| `prompt_filter_library` | 列出 / 查看 / 搜索 / 复用 / 删除模板库 |
| `prompt_filter_templates` | 列出 / 查看增强模板 |
| `prompt_filter_history` | 查看 / 清空增强历史 |

MCP server 只通过 stdio 通信，日志写入 stderr，不会污染 JSON-RPC stdout。

---

## Tauri App

`tauri_app/` 提供模板编辑、预览、配置、历史和模板库界面。

```bash
cd tauri_app
pnpm install
pnpm tauri dev
```

构建：

```bash
pnpm tauri build
```

前端是 TypeScript + Vite，后端命令直接复用 `prompt-filter-core`。热键与剪贴板回填的配置已持久化；跨平台全局热键注册需要在桌面打包环境中接入 Tauri 的 global-shortcut 插件（见「已知限制」）。

---

## 支持的 Harness

| Harness | 会话读取 | 输入注入 | 说明 |
| --- | --- | --- | --- |
| Claude Code / Claude CLI | `~/.claude/projects/**/*.jsonl` | stdin wrapper | 第一优先级 |
| Codex CLI | `~/.codex/sessions/**/*.jsonl` | stdin wrapper | 依赖其会话持久化位置 |
| DeepSeek CLI / Harness | 可配置路径 / `~/.deepseek/**` | stdin wrapper | 版本差异需适配 |
| Cursor | 无通用会话文件 | 剪贴板 + 热键旁路 | IDE 输入框无法底层拦截 |
| Pi / Oh My Pi | 可配置路径 / `~/.pi/**` / `~/.oh-my-pi/**` | 终端版 wrapper；网页版旁路 | |
| Hermes | 可配置路径 / `~/.hermes/**` | stdin wrapper | 优先读取官方会话文件 |

会话解析是**尽力而为**的：不同版本 Agent 的 JSON 结构可能变化，无法识别时会降级为无上下文增强，并打印警告。

---

## 目录结构

```text
prompt-filter/
├── core/                # Rust 核心：Ollama、上下文、模板、候选、历史、评估
├── terminal_wrapper/    # 终端前置代理：输入拦截、选择器、harness 适配
├── mcp_server/          # MCP stdio server
├── cli/                 # prompt-filter CLI
├── tauri_app/           # TS + Rust 模板编辑 / 预览 GUI
├── config/              # 示例配置
├── docs/                # 规格与实现说明
└── .github/workflows/   # CI
```

数据目录：

```text
~/.prompt-filter/
├── config.toml
├── templates/           # 用户增强模板
├── library/             # 已沉淀提示词
└── history.jsonl        # 增强历史
```

---

## 已知限制与兼容性风险

1. **GUI / Web Agent 无法原生拦截输入框**：Cursor 主输入框、Pi 网页等没有通用跨平台 stdin 拦截；使用剪贴板热键旁路，不做系统级全局钩子。
2. **不同版本 Agent 的会话存储路径会变**：适配器需要版本适配，解析失败时降级为无上下文增强。
3. **上下文摘要会消耗本地算力**：长会话会增加延迟；超过 `context_max_tokens` 时才调用摘要模型，否则直接使用原文。
4. **依赖 Ollama 正常运行**：prompt-filter 不打包模型，也不会自动下载模型。
5. **终端 wrapper 是行级透传**：全屏 TUI Agent 可能出现渲染异常；此时降级为 CLI + 剪贴板/热键旁路。
6. **Tauri 全局热键**：配置已保存，跨平台全局热键注册仍需要在桌面打包环境中接入 Tauri global-shortcut 插件；当前版本不声称已完成系统级热键。
7. **评估是 LLM-as-judge**：评分不等于绝对质量，适合在多个候选之间做相对比较。

---

## 安全与隐私

- 提示词、上下文、历史、模板库都保存在本机 `~/.prompt-filter`。
- 模型请求只发往你配置的 Ollama / OpenAI-compatible endpoint。
- 不需要云端账号，不集成任何遥测。
- MCP server 不会把 API Key 或配置写入 stdout。
- 会话文件读取是只读的；prompt-filter 不会修改 Agent 的会话存储。

---

## 开发

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

Tauri app 位于 workspace 之外，需要单独安装前端依赖：

```bash
cd tauri_app
pnpm install
pnpm tauri dev
```

---

## License

MIT. See [LICENSE](LICENSE).
