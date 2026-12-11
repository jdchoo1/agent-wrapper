# prompt-filter

> **Refine your prompt locally, before you press Enter.**

prompt-filter 是一个本地前置提示词增强器。你在 Claude、Codex、dsh 等 Agent 的输入框里写完口语化草稿后，不直接回车，而是按一个全局热键：

```text
输入草稿 → 按热键 → 本地 Ollama 生成 N 个增强候选
→ 数字键选一个 → 写回剪贴板 → 粘贴后回车发送
```

它不会注入 Agent、不会包装终端、不会自动发送。选择权始终在你手里。

## 为什么不是“拦截回车”

在任意 App 的输入框里劫持 Enter 需要系统级键盘钩子或进程注入，脆弱且容易破坏正常输入；终端 wrapper 也会拖慢 Claude Code 的全屏 TUI。prompt-filter 选择更稳的方案：

- 用**全局热键代替回车**触发增强；
- 候选写入剪贴板，你确认后自己按回车发送；
- 对 Claude Desktop、Claude Code、Codex、dsh、Cursor、浏览器全部通用。

## 核心设计

### Meta-prompt

增强器本身不是任务执行者。它收到你的口语化草稿后，按固定原则改写：

- 保留原意、专有名词、变量占位符和已有硬约束；
- 不新增用户没有提出的需求或事实；
- 对未指定的信息，不强行假设唯一方案；
- 补全目标、约束、交付物、验收标准、边界与禁止项；
- 输出可直接发送的完整提示词，而不是修改建议。

### LangGPT 结构

增强后的提示词采用 LangGPT 风格的结构：

```markdown
# Role: ...
## Profile
## Goal
## Skills
## Rules
## Workflow
## Output
```

电商出图使用专用结构：`Subject / Scene / Style / Composition / Lighting / Materials / Details / Text / Layout / Aspect Ratio / Negative Prompt`。

### 候选模式

| 模式 | 候选侧重 |
| --- | --- |
| 开发 | 严谨开发版、工程简报版、边界与验收版 |
| 出图 | 产品主图版、场景氛围版、海报/文字版 |
| 通用 | LangGPT 结构化版、简洁直接版、细节补全版 |

候选数量可在设置中调整为 1–9。

## 环境要求

- Rust stable（1.82+）
- Node 24 + pnpm 12
- [Ollama](https://ollama.com/) 正在运行，并已拉取一个本地模型：

```bash
ollama pull qwen3:8b
```

prompt-filter 不打包模型，只通过 HTTP 调用你配置的端点。

## 开发与构建

```bash
scripts/build-app.sh   # 打包桌面应用
scripts/smoke-test.sh  # fmt + clippy + tests + 前端构建
```

或手动：

```bash
cd app
pnpm install
pnpm tauri dev      # 开发
pnpm tauri build    # 打包
```

## 配置

首次启动会检测 Ollama，自动选择一个可用的聊天模型（跳过 embedding 模型），并写入 `~/.prompt-filter/config.toml`：

```toml
[ollama]
endpoint = "http://localhost:11434"
model = "qwen3:8b"
timeout_secs = 120
temperature = 0.7

[general]
candidate_count = 3
mode = "dev"        # dev | image | general
auto_start = true

[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
```

设置页可直接修改 endpoint、模型、候选数量和默认模式。全局热键是录制控件：点击后直接按下想要的组合键（无需输入字符），`Esc` 取消，保存后生效。

## 使用

1. 在任意 Agent 输入框里写口语化草稿；
2. 复制草稿（或选中后复制），按全局热键；
3. App 自动生成候选；
4. 数字键 `1-9` 直接使用，`↑↓` 选择，`Enter` 使用，`Esc` 清空；
5. 回到输入框粘贴，确认后按回车发送。

也可以直接在 App 的文本框里输入草稿并点「生成方案」。

## 项目结构

```text
core/                      # MIT
  src/config.rs            # 配置与模式
  src/meta_prompt.rs       # meta-prompt + LangGPT 模板
  src/enhance.rs           # Ollama 调用 + N 候选解析
  src/ollama.rs            # Ollama / OpenAI-compatible 客户端
  templates/               # LangGPT 结构、meta-prompt、许可证
app/                       # Tauri 2 + React + Tailwind
  src-tauri/src/main.rs    # 热键、剪贴板、托盘、命令
  src/App.tsx              # 主界面
  src/pages/Picker.tsx     # 候选选择
  src/pages/Settings.tsx   # 设置
```

## 已知限制

- 目前是「复制草稿 → 热键 → 候选 → 手动粘贴」，不是系统级 Enter 劫持；
- 自动粘贴尚未实现；跨平台自动粘贴需要 Accessibility / UI Automation 权限；
- macOS 包默认未签名/未公证，首次打开会触发系统提示；
- 候选质量依赖本地模型；建议 7B–9B 级别模型；
- 热键会读取当前剪贴板并发送给你配置的 Ollama 端点；请只配置可信端点，敏感内容不要留在剪贴板里。

## 第三方与许可证

- 主仓库代码：MIT。
- `core/templates/langgpt_dev.md` 改编自 [LangGPT](https://github.com/langgptai/LangGPT)（Apache-2.0），许可证见 `core/templates/LICENSE-APACHE-2.0`。
- Meta-prompt 为独立编写，仅参考 prompt-optimizer 等工具的提示词优化原则，不包含其 AGPL-3.0 文本。
