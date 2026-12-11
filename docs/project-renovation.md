# Prompt-Filter 完整规格文档（Spec）

项目名称：**prompt-filter**
核心定位：

>
> 本地前置提示词增强代理，**在消息发送给 Agent 之前拦截、结合会话上下文、调用 Ollama 本地模型（Qwen3.5:9B 等）生成多条增强候选，用户选定后再转发给目标 Agent**。
> 不是 Agent 内部工具、不是发送后再改写；主流程：输入 → 回车拦截 → 增强 → 选候选 → 转发。
> 同时附带 MCP 辅助服务、独立 CLI、Tauri GUI 模板编辑器；支持多 Agent harness 兼容。

## 一、支持 Harness 兼容目标列表

兼容策略分两类：**会话读取方式 + 输入注入方式**

| Harness | 兼容方案 | 备注 |
| --- | --- | --- |
| Claude Code / Claude CLI | 终端 wrapper 接管 stdin/stdout；读取 Claude 会话日志文件获取上下文 | 第一优先级原生支持 |
| Codex（CLI 版） | 终端包装器透传；读取对应会话存储 | 依赖其会话持久化位置 |
| DeepSeek Harness / DeepSeek CLI | 同终端 wrapper 模式 |  |
| Cursor | 两种模式：① 内置终端使用 prompt-filter wrapper；② 剪贴板热键旁路（无法直接拦截 Cursor 内置输入框，IDE 限制） | IDE 输入框很难底层拦截，提供热键兜底 |
| Pi / Oh My Pi | 终端版用 wrapper；网页版使用剪贴板+热键旁路 | Web 端无标准 stdin，只能旁路 |
| Hermes（Agent harness） | 终端 wrapper；读取其会话 JSON | 优先读取官方会话文件 |

>
> 重要前提：
> 凡是**GUI / Web 应用（Cursor 主输入框、Pi 网页等）**，没有通用跨平台标准输入拦截，prompt-filter 不做系统级全局钩子（复杂度高、容易被杀毒/沙箱拦截），提供备选旁路：全局热键唤起增强，剪贴板回填。
> 凡是 **Terminal 原生 Agent CLI**，走主链路：wrapper 拦截回车、增强、选择、转发。

## 二、整体架构

```
prompt-filter
├── core/                # Rust 核心，所有入口复用（无业务 UI）
│   ├── ollama_client    # Ollama OpenAI 兼容调用
│   ├── context_engine   # 上下文读取、摘要、窗口裁剪
│   ├── template_store   # 提示词增强模板管理（内置+用户自定义）
│   └── candidate_gen    # 多候选生成、结果校验
├── terminal_wrapper/    # 主场景：终端前置代理（stdin/stdout 透传）
│   ├── input_intercept  # 回车拦截逻辑
│   ├── selector_ui      # 终端内候选选择交互
│   └── harness_adapter  # 各个 Agent 会话读取适配器
├── mcp_server/          # 辅助能力：MCP 工具（发送后优化、外部调用）
├── cli/                 # 独立一次性调用、批量测试、调试
├── tauri_app/           # TS+Rust GUI：模板编辑、预览、模型配置、热键设置
└── config/              # TOML 配置文件
```

### 数据流（主流程 · Terminal Wrapper）

```
User 输入原始草稿 → [ENTER]
        ↓
prompt-filter 拦截回车，不转发给 Agent
        ↓
harness_adapter 读取当前 Agent 会话历史
        ↓
context_engine：裁剪 + 摘要（控制送入 Ollama 的长度）
        ↓
core 调用 Ollama（本地 Qwen3.5:9B），使用增强模板输出 N 条候选
        ↓
终端渲染候选列表，等待用户选择
        ↓
分支：
  1. 用户输入数字 → 选中一条，转发给 Agent
  2. `raw` / `r` → 直接发送原始文本（跳过增强）
  3. `edit` / `e` → 在终端内编辑选中候选，再发送
  4. `cancel` / `c` → 放弃本次输入
```

## 三、Terminal Wrapper 交互伪代码

```
// 伪代码：terminal_wrapper 主循环
fn run_harness(harness_name: &str, agent_cmd: &[String]) -> Result<()> {
    // 1. 初始化对应 harness 适配器
    let adapter = HarnessAdapter::new(harness_name)?;
    // 2. 启动底层 Agent 进程（claude code / deepseek 等）
    let mut agent = Command::new(agent_cmd[0])
        .args(&agent_cmd[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .spawn()?;
    let agent_stdin = agent.stdin.as_mut().unwrap();

    loop {
        // 3. 读取用户一行输入（在 wrapper 的终端里）
        let raw_input = read_line_from_user()?;
        let trimmed = raw_input.trim();

        // 内置命令旁路
        if trimmed == "c" || trimmed == "cancel" {
            println!("[prompt-filter] 已取消本次输入");
            continue;
        }
        if trimmed == "r" || trimmed == "raw" {
            // 直接透传原始文本，不增强
            writeln!(agent_stdin, "{}", raw_input)?;
            continue;
        }
        if trimmed == "e" || trimmed == "edit" {
            // 进入编辑模式
            let edited = inline_edit(&raw_input)?;
            writeln!(agent_stdin, "{}", edited)?;
            continue;
        }

        // 4. 读取当前 Agent 会话历史
        let full_history = adapter.read_current_session()?;
        // 5. 上下文引擎：裁剪 + 摘要
        let context_summary = context_engine.summarize(full_history, 4096)?;
        // 6. 调用 core，生成多条候选（默认 3 条，可配置）
        let candidates = core.generate_candidates(
            raw_input,
            &context_summary,
            &config.active_template,
            &config.ollama_endpoint,
            &config.ollama_model
        )?;

        // 7. 终端展示候选列表
        println!("\n===== prompt-filter 候选提示词 =====");
        for (idx, candidate) in candidates.iter().enumerate() {
            println!("[{}] {}", idx + 1, candidate);
        }
        println!("-----------------------------------");
        println!("输入数字选择 | r=直接发原始 | c=取消 | e=编辑");

        // 8. 用户选择
        let selection = read_line_from_user()?;
        if let Ok(num) = selection.parse::<usize>() {
            if num >= 1 && num <= candidates.len() {
                let selected = &candidates[num - 1];
                writeln!(agent_stdin, "{}", selected)?;
            } else {
                println!("无效序号，取消");
                continue;
            }
        } else {
            // 复用上面的 r/c/e 逻辑
            handle_shortcut(selection, raw_input, agent_stdin)?;
        }
    }
}
```

## 四、终端选择交互逻辑（规范）

### 输出样式规范

```
===== prompt-filter 候选提示词 =====
[1] 【严谨开发版】...
[2] 【简洁直接版】...
[3] 【细节交付版】...
-----------------------------------
输入数字选择 | r=直接发原始 | c=取消 | e=编辑
>
```

### 快捷键定义（全局统一）

| 输入 | 行为 |
| --- | --- |
| `1` `2` `3` … | 选中对应序号候选，转发给 Agent |
| `r` / `raw` | 发送原始输入，跳过增强 |
| `c` / `cancel` | 丢弃本次输入，回到等待输入 |
| `e` / `edit` | 拉起行内编辑，修改候选后发送 |
| `s` / `save` | 将当前候选保存到模板库（辅助） |

### 边界处理

- 模型返回候选数量不足：提示 `[warn] 模型只返回了 N 条`，正常展示已有结果
- Ollama 超时/连接失败：回退，自动询问是否发送原始文本
- 上下文读取失败（harness 不支持会话读取）：降级为**无上下文增强**，打印警告

## 五、上下文摘要模板（给 Qwen3.5:9B 使用）

>
> 这个是 `context_engine` 调用 Ollama 做摘要的系统提示词，专门控制会话历史压缩，避免塞满上下文窗口。
> 独立于提示词增强模板。

```
# 上下文摘要系统提示词
你是会话摘要工具，任务：压缩下面的 Agent 对话历史，保留对理解用户新需求最重要的信息。
规则：
1. 输出为精简文本，不要多余解释、不要markdown标题；
2. 保留：当前项目目标、技术栈、已经达成的共识、未解决问题、约定好的交付规范；
3. 删除：闲聊、重复内容、已经完成的细节、无关试错；
4. 控制长度，尽量紧凑，适合给后续提示词增强使用；
5. 如果历史为空，直接输出：无前置上下文。

下面是对话历史：
{{history_content}}
```

## 六、主提示词增强模板（内置默认，可在 Tauri App 修改）

>
> 这个模板接收：原始用户输入 + 摘要后的上下文，输出多条候选。适配 Qwen3.5:9B。

```
# 提示词增强主模板
你是提示词打磨专家，本地提示词增强器 prompt-filter。
已有上下文：
{{context_summary}}

用户原始粗略需求：
{{raw_prompt}}

任务：基于上下文和用户原始需求，生成 3 条不同侧重点、高质量的提示词，用于发给 Claude / DeepSeek / 绘图 Agent。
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
4. 不要额外解释、不要前言后语，只输出上面三条。
```

## 七、MCP Server 规格（辅助）

MCP 不是主链路，用途：

- 在已经发送消息之后，Agent 主动调用优化提示词
- 其他 MCP 客户端（如 Claude Desktop）独立调用增强能力
- 模板测试、批量评估

MCP 工具名称：`prompt_filter_optimize`
输入参数：

```
{
  "raw_prompt": "string",
  "context": "string | null",
  "variant_count": 3,
  "template_id": "default"
}
```

返回结果：

```
{
  "candidates": [
    {"index": 1, "label": "严谨开发版", "content": "xxx"},
    {"index": 2, "label": "简洁直接版", "content": "xxx"},
    {"index": 3, "label": "细节交付版", "content": "xxx"}
  ]
}
```

## 八、CLI 规格

命令：`prompt-filter`

```
# 一次性增强
prompt-filter "这里是粗略提示词" --context "可选上下文" --model qwen3.5:9b

# 启动 wrapper 模式（主入口）
prompt-filter run --harness claude-code --cmd "claude"

# 管理模板
prompt-filter template list
prompt-filter template edit default

# 测试连通性
prompt-filter ollama ping
```

## 九、Tauri App 功能清单（TS + Rust）

1. Ollama 端点、模型配置（默认 `http://localhost:11434`）
2. 模板管理：新增、编辑、删除、预览、导入导出
3. 实时测试面板：输入文本 + 上下文，预览增强结果
4. 热键配置（跨平台）：唤起增强，剪贴板回填（给 Cursor / Pi 等 GUI 兜底）
5. 查看历史增强记录
6. 导出配置文件给 wrapper / cli 复用

## 十、配置文件（`~/.prompt-filter/config.toml`）

```
[ollama]
endpoint = "http://localhost:11434"
model = "qwen3.5:9b"

[general]
default_variant_count = 3

[templates]
active_template = "default"

[harness]
# 各个 harness 会话文件路径，适配器读取
claude_code_session_path = "..."
deepseek_session_path = "..."
```

## 十一、兼容性风险清单（写在 README）

1. GUI Agent（Cursor、Pi 网页）无法原生拦截输入框，依靠热键+剪贴板旁路；
2. 不同版本 Agent 的会话存储路径会变，适配器需要版本适配；
3. 上下文摘要会消耗 Ollama 算力，长会话会增加延迟；
4. 依赖 Ollama 服务正常运行，prompt-filter 本身不打包任何模型；
5. 终端 wrapper 是透传 stdin/stdout，部分 Agent 自定义交互式终端（tui）可能出现渲染异常，此时降级为 CLI + 热键旁路。

## 十二、项目标语

`prompt-filter: refine your prompt locally, before it hits your agent.`
