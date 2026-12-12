# prompt-filter

> **Refine your prompt, before you press Enter.**

prompt-filter 是一个前置提示词增强器。你在 Claude、Codex、dsh 等 Agent 的输入框里写完口语化草稿后，不直接回车，而是按一个全局热键：

```text
输入草稿 → 按热键 → 模型 Provider 生成 N 个增强候选
→ 数字键选一个 → 写回剪贴板 → 粘贴后回车发送
```

模型 Provider 可以是本地 Ollama，也可以是任意 OpenAI-compatible 外部服务。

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
- 模型来源二选一：
  - 本地/自托管 [Ollama](https://ollama.com/)，并已拉取一个模型
  - 任意 OpenAI-compatible Provider（Base URL、模型名、API Key）

```bash
# 仅使用本地 Ollama 时
ollama pull qwen3:8b
```

prompt-filter 不打包模型，只通过 HTTP 调用你配置的 Provider。

## 开发与构建

```bash
scripts/build-app.sh   # 打包桌面应用
scripts/smoke-test.sh  # fmt + clippy + tests + 前端构建
scripts/generate-icon.py  # 重新生成像素猫头鹰应用图标（PNG/ICNS/ICO）
```

或手动：

```bash
cd app
pnpm install
pnpm tauri dev      # 开发
pnpm tauri build    # 打包
```

## 配置

配置写入 `~/.prompt-filter/config.toml`。使用 Ollama 时首次启动会自动选择一个可用的聊天模型（跳过 embedding 模型）；外部 Provider 需在设置页手动配置并测试连接：

```toml
[model]
provider = "ollama"   # ollama | openai
endpoint = "http://localhost:11434"
model = "qwen3:8b"
api_key = ""
timeout_secs = 120
temperature = 0.7

# 外部 Provider 示例（替换上面的 [model] 段）：
# [model]
# provider = "openai"
# endpoint = "https://api.openai.com/v1"
# model = "gpt-4o-mini"
# api_key = "sk-..."
# timeout_secs = 120
# temperature = 0.7

[general]
candidate_count = 3
mode = "dev"        # dev | image | general
auto_start = true

[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
```

设置页可切换 Provider、修改 Endpoint/Base URL、模型、API Key、候选数量和默认模式；选择或输入后自动保存，无需手动提交。全局热键是录制控件：点击后直接按下想要的组合键（无需输入字符），`Esc` 取消，自动保存后生效。

API Key 只保存在本地 `config.toml`，Unix 下文件权限为 `0600`，不会写入日志。

生成请求在后台线程执行，界面不会卡死；生成期间会显示计时和运行状态，完成或失败时会发送系统通知。

## 使用

> 重要：全局热键读取的是**剪贴板**，不是当前输入框里尚未发送的文字。Claude Code 是终端 TUI，除非接入 PTY wrapper，否则系统层面无法读取它的输入缓冲区；所以请先复制草稿。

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
  src/enhance.rs           # 模型调用 + N 候选解析
  src/model.rs             # Ollama / OpenAI-compatible Provider 客户端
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
- 候选质量依赖所用模型；本地 Ollama 建议 7B–9B 级别模型；
- 热键会读取当前剪贴板并发送给你配置的 Provider；如果切换到外部 Provider，剪贴板内容会发送到该外部服务，请只配置可信端点；
- 外部 Provider 的连通性需要点击「获取模型列表」；测试依赖 OpenAI-compatible `/models` 接口，部分 Provider 不提供。

## 鸣谢与许可证

- 主仓库代码：MIT。
- 结构化提示词模板（`core/templates/langgpt_dev.md`、`langgpt_image.md`）改编自 [LangGPT](https://github.com/langgptai/LangGPT)（作者：云中江树，Apache-2.0），感谢该项目对结构化提示词方法的贡献；许可证见 `core/templates/LICENSE-APACHE-2.0`。
- Meta-prompt 与候选解析为独立实现。
