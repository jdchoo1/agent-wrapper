<div align="center">
  <img src="docs/assets/logo.png" width="96" height="96" alt="agent-wrapper 像素猫头鹰图标" />
  <h1>agent-wrapper</h1>
  <p><strong>在按下回车之前，先把提示词改好。</strong></p>
  <p>
    面向终端 AI Agent 的本地优先前置提示词增强器。<br />
    把口语化草稿变成 1–9 个结构化候选，自行选择后再发送。
  </p>

  <p>
    <a href="https://github.com/jdchoo1/agent-wrapper/actions/workflows/ci.yml"><img src="https://github.com/jdchoo1/agent-wrapper/actions/workflows/ci.yml/badge.svg" alt="CI 状态" /></a>
    <a href="https://jdchoo1.github.io/agent-wrapper/"><img src="https://img.shields.io/badge/website-live-b05e20.svg" alt="项目网站" /></a>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-0.1.0-blue.svg" alt="版本 0.1.0" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="Apache-2.0 许可证" /></a>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-1.82%2B-orange.svg" alt="Rust 1.82+" /></a>
    <a href="#平台支持"><img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey.svg" alt="macOS、Windows 和 Linux" /></a>
    <a href="CONTRIBUTING.md"><img src="https://img.shields.io/badge/PRs-welcome-brightgreen.svg" alt="欢迎提交 Pull Request" /></a>
  </p>

  <p><a href="README.md">English</a> · <strong>简体中文</strong> · <a href="https://jdchoo1.github.io/agent-wrapper/">项目网站</a></p>
</div>

---

<p align="center">
  <a href="https://jdchoo1.github.io/agent-wrapper/">
    <img src="docs/assets/demo.zh-CN.gif" width="900" alt="演示：在 aw 启动的 Claude Code 中输入草稿，agent-wrapper 生成结构化候选；选中的候选回填到终端输入框，不会自动发送。" />
  </a>
  <br />
  <sub>aw 流程演示；App 界面为真实截图。</sub>
</p>

![agent-wrapper 中文桌面端展示速率限制接口的 3 个结构化提示词候选](docs/assets/screenshot-picker.zh-CN.png)

## 为什么用 agent-wrapper？

大多数提示词工具会再加一个聊天窗口、一个账号，或者一个需要反复粘贴的地方。
agent-wrapper 平时不打扰你，只有按下全局热键时才介入。它配合你已经在用的
Agent，把最终选择权留给你，并且不会替你发送任何内容。

- **发送前增强，不是发送后补救。** 在 Agent 看到提示词之前完成改写。
- **本地优先。** 默认使用本地 Ollama，也可以接入任意可信的
  OpenAI-compatible Provider。API Key 只保存在本地 `0600` 配置文件中。
- **Agent 无关。** 可选的 `aw` 终端包装器工作在终端层，Claude Code、
  OpenCode、pi 等 TUI 不需要各自安装插件。
- **始终由你确认。** 候选并排展示；选中后回填终端或复制到剪贴板，最后仍由你按
  回车发送。

## 功能

- **1–9 个候选**，针对开发、出图和通用场景提供不同侧重点。
- **终端集成 `aw`**：读取当前输入行，选中候选后回填到 Agent 输入框，不自动发送。
- **剪贴板模式**：适用于任何 GUI/CLI 应用，没有终端会话时自动回退。
- **Ollama 与 OpenAI-compatible Provider**：支持获取模型列表、API Key 和
  Base URL 规范化。
- **Agent 上下文**：Claude Code 会附带匹配的 transcript 和项目/git 状态；
  外部 Provider 可关闭上下文开关。
- **设置自动保存、热键录制、托盘常驻、可选开机自启、生成进度、系统通知，
  以及生成中断。**
- **中英文界面**：应用与托盘菜单可随时切换中英文，选择会自动保存。
- **可选空闲自动增强**：输入停顿后自动生成候选；注入候选后暂停，直到清空或发送。
- **Rust + Tauri + React**，无遥测，本地占用小。

## 工作方式

```text
终端流程（可选）
  aw claude → 输入草稿 → 全局热键 → agent-wrapper
  → 1–9 个候选 → 选中一个 → 回填 Agent 输入框
  → 你检查后按 Enter

剪贴板流程
  复制草稿 → 全局热键 → agent-wrapper → 选中一个
  → 复制到剪贴板 → 粘贴后按 Enter
```

不劫持 Enter、不自动发送、不做进程注入。

## 案例：从一句话到 LangGPT Prompt

通过 `aw` 输入的口语化草稿，可以变成一份可 review 的任务说明。下面是真实生成结果：
`qwen3.5:9b`，temperature `0.7`，候选数量 3。[完整案例库](https://jdchoo1.github.io/agent-wrapper/cases.html)
还包含电商出图和通用写作。

**之前** — 在终端输入：

> 给登录接口加个限流，别误伤正常用户，顺便补测试。

**之后** — 其中一条候选的节选：

```markdown
# Role: 质量保障与容错工程师

## Goal
- Outcome: 交付一个具备完善错误处理和边界防御的登录限流方案，并通过严格的测试验证。
- Done Criteria:
  - 明确了所有边界条件（如：新用户首次、IP 变更、短时间高频等）。
  - 定义了误伤场景下的降级或补偿策略。
  - 提供了详细的测试用例集（包含正常、异常、极限情况）。
  - 制定了若限流逻辑失效时的回滚方案。
- Non-Goals:
  - 仅实现功能而无容错机制。
  - 忽略对“误伤”场景的专项测试。

## Rules
1. **核心约束**：必须针对“误伤正常用户”这一风险点，设计具体的检测与缓解逻辑（如白名单、动态阈值调整）。
2. **禁止事项**：
   - 禁止在未定义回滚方案的情况下直接上线。
   - 禁止忽略测试用例中的失败场景描述。
3. **待确认项**：对于具体的限流数值、白名单规则等，必须标记为“待确认”，不得强行假设。
```

具体阈值、存储方式和响应契约仍然由人决定。App 只是把缺失的部分变得可见。

→ [完整原始输出](docs/CASES.zh-CN.md) ·
[Prompt 方法专题](https://jdchoo1.github.io/agent-wrapper/guides.html)

## 支持的 Agent

| Agent | 启动方式 | 输入读取 | 上下文 |
| --- | --- | --- | --- |
| Claude Code | `aw claude` | 标准终端行编辑 | 匹配 transcript + 项目状态 |
| OpenCode | `aw opencode` | 标准终端行编辑 | 项目状态，适配器规划中 |
| pi / oh-my-pi | `aw pi` / `aw <oh-my-pi command>` | 标准终端行编辑 | 项目状态，适配器规划中 |
| Hermes | `aw hermes` | 标准终端行编辑 | 项目状态，适配器规划中 |
| 任意 GUI / CLI | 剪贴板热键 | 剪贴板 | 仅草稿 |

终端层是通用的。如果某个 Agent 的输入框无法安全清空/粘贴，agent-wrapper 会把
候选复制到剪贴板，而不是冒险写错位置。详见
[docs/USAGE.md](docs/USAGE.md#terminal-integration-aw)。

## 快速开始

### 1. 安装 App

带版本标签的构建会发布到
[GitHub Releases](https://github.com/jdchoo1/agent-wrapper/releases)。如果还没有
对应平台的安装包，请按下方步骤从源码构建。

macOS 构建目前未签名、未公证。如果首次打开被 Gatekeeper 拦截，可在
**系统设置 → 隐私与安全性 → 仍要打开**，或者从源码构建。

### 2. 配置模型

打开 **设置 → 模型配置**：

- **Ollama：** 保持默认 `http://localhost:11434`，点击「获取模型列表」并选择模型。
- **OpenAI-compatible：** 填写 Base URL、模型名和 API Key；缺少 `/v1` 时会自动补齐。

配置文件位于 `~/.agent-wrapper/config.toml`，设置修改后自动保存。界面语言和托盘菜单可在
**设置 → 增强设置 → 界面语言** 中切换中英文。**设置 → 维护 → 清理缓存** 会删除本地历史/缓存并重置配置文件。

从旧版项目名升级时，首次启动会把 `~/.prompt-filter` 数据迁移到
`~/.agent-wrapper`；旧的 `PROMPT_FILTER_*` 环境变量仍然兼容。

### 3. 使用

**终端流程（推荐）：**

```bash
# 有源码时
cargo install --path wrapper

# 或者从 Releases 下载 aw-<target>，重命名为 aw（Windows 为 aw.exe）后加入 PATH
aw claude        # 也可以是 aw opencode / aw pi / aw hermes
```

在 Agent 里输入草稿，按设置中的全局热键，选中候选后会回填到输入框；确认后按
Enter。

**剪贴板流程：**

复制草稿，按同一个全局热键，选中候选后粘贴到目标应用。

### 从源码构建

要求：Rust stable 1.82+、Node 24、pnpm 12.18+。

```bash
git clone https://github.com/jdchoo1/agent-wrapper.git
cd agent-wrapper
./scripts/build-app.sh
```

App 产物在 `app/src-tauri/target/release/bundle`，终端包装器在
`target/release/aw`。开发环境见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 配置

```toml
[model]
provider = "ollama"   # ollama | openai
endpoint = "http://localhost:11434"
model = "qwen3:8b"
api_key = ""
timeout_secs = 120
temperature = 0.7

[general]
candidate_count = 3
mode = "dev"        # dev | image | general
auto_start = true
include_agent_context = true
language = "zh"     # zh | en
auto_idle = false   # 输入停顿后自动生成候选

[hotkey]
enabled = true
enhance = "CmdOrCtrl+Shift+Space"
```

完整 Provider 配置、终端集成、回退行为和隐私说明见
[docs/USAGE.md](docs/USAGE.md)。

<p align="center">
  <img src="docs/assets/screenshot-settings.zh-CN.png" width="820" alt="agent-wrapper 中文设置页：模型 Provider、候选数量、默认模式、界面语言、全局热键、Agent 上下文、开机自启、自动增强和缓存清理" />
</p>

## 上下文与隐私

- 使用 `aw` 时，只有按下热键才会把当前草稿发送给你配置的模型。
- **上下文联想** 会附带最近对话和 git 状态。Claude Code 使用匹配的
  transcript；其他 Agent 目前只有项目级上下文。每次生成后，App 会显示实际
  发送给模型的上下文内容。
- 上下文可以关闭。使用外部 Provider 前，如果代码或对话不能离开本机，请关闭该开关。
- API Key 只保存在本地 `0600` 配置文件，不写入日志，也不会作为 Agent 上下文
  发送给模型。
- `aw` 只监听 `127.0.0.1`，并使用私有会话 token。

## 平台支持

| 平台 | App | `aw` | 说明 |
| --- | --- | --- | --- |
| macOS (Apple Silicon) | 支持 | 支持 | 构建未签名、未公证 |
| Linux (x86_64) | 支持 | 支持 | 需要 Tauri/WebKitGTK 依赖 |
| Windows (x86_64) | 支持 | 支持 | 使用 ConPTY；各 Agent 输入行为仍在验证 |

## 文档

- [项目网站](https://jdchoo1.github.io/agent-wrapper/) — 在线演示、案例库、专题与贡献入口。
- [案例库](docs/CASES.zh-CN.md) — 三个真实的 LangGPT 前后对比案例。
- [Prompt 方法专题](https://jdchoo1.github.io/agent-wrapper/guides.html) —
  Prompt 缺失项、代码验收、出图模板、模型对比、本地模型可靠性与真实案例。
- [内容日历](docs/CONTENT.md) — 接下来写什么，以及如何提议选题。
- [使用指南](docs/USAGE.md) — 安装、Provider、终端集成、隐私和回退行为。
- [架构](docs/ARCHITECTURE.md) — 模型 Provider、提示词组装、终端会话桥和非目标。
- [故障排查](docs/TROUBLESHOOTING.md) — Ollama、Provider、热键和 wrapper 问题。
- [路线图](ROADMAP.md)
- [更新日志](CHANGELOG.md)
- [贡献指南](CONTRIBUTING.md) · [行为准则](CODE_OF_CONDUCT.md) ·
  [安全策略](SECURITY.md) · [支持](SUPPORT.md)
- [第三方声明](THIRD_PARTY_NOTICES.md)
- [GitHub 仓库 SEO 设置](docs/GITHUB_SETTINGS.md)（维护者）

## 常见问题

**会自动发送吗？**
不会。回填输入框或复制剪贴板后，仍由你按 Enter。

**必须使用 `aw` 吗？**
不必须。剪贴板模式对任何应用都可用；只有读取终端当前输入并回填候选时才需要
`aw`。

**为什么不能只用 Claude Code hook？**
`UserPromptSubmit` hook 只能添加上下文或拦截提交，不能替换用户 prompt 文本。
`aw` 在终端输入层做通用处理，可以同时支持多个 Agent。

**没有 Ollama 能用吗？**
可以。任何 OpenAI-compatible chat-completions 端点都可以。

**代码会上传到云端吗？**
只会发送给你配置的 Provider。本地 Ollama 不会离开本机；Agent 上下文是可选的。

**macOS 为什么提示未公证？**
签名和公证需要 Apple Developer 账号，已列入[路线图](ROADMAP.md)。也可以直接从
源码构建。

## 贡献

欢迎提交真实 Agent 的兼容性报告、上下文适配器和文档改进。开始前请阅读
[CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。

想找第一个任务？[入门任务](CONTRIBUTING.md#starter-tasks)包括行业 Prompt 模板、
Ollama / LM Studio 配置、快捷键修复、Demo、README 翻译和测试案例。我们会在 3 个
工作日内回应新 Issue 与 PR，在 Release 中致谢，并把贡献者列入
[CONTRIBUTORS.md](CONTRIBUTORS.md)。

如果 agent-wrapper 对你有帮助，点一个 Star 可以让更多 Agent 用户发现它。

## 许可证

[Apache License 2.0](LICENSE)。版权与第三方归属见 [NOTICE](NOTICE)。

## 鸣谢

- `core/templates/langgpt_dev.md` 与 `langgpt_image.md` 中的结构化提示词模板改编自
  [LangGPT](https://github.com/langgptai/LangGPT)（作者：云中江树，
  Apache-2.0）。详见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
- Meta-prompt 与候选解析为本项目独立实现。
- 感谢 Ollama、Tauri、React 以及所有推动本地优先 Agent 工作流的项目。
