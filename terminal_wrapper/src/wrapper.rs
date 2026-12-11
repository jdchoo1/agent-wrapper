use crate::harness::{self, HarnessKind};
use crate::selector::{self, Selection};
use prompt_filter_core::{
    Candidate, Config, GenerateRequest, PromptFilterEngine, PromptFilterError, Result,
};
use std::io::Write;
use std::path::PathBuf;
use std::process::{ChildStdin, Command, Stdio};

#[derive(Debug, Clone)]
pub struct WrapperOptions {
    pub harness: String,
    pub command: Vec<String>,
    pub no_context: bool,
    pub variant_count: Option<usize>,
    pub template_id: Option<String>,
    pub model: Option<String>,
    pub endpoint: Option<String>,
    pub no_history: bool,
    pub config_path: Option<PathBuf>,
}

pub fn run(options: WrapperOptions) -> Result<()> {
    if options.command.is_empty() {
        return Err(PromptFilterError::InvalidInput(
            "an agent command is required, e.g. --cmd \"claude\"".to_string(),
        ));
    }

    let mut config = Config::load(options.config_path.as_deref())?;
    if let Some(endpoint) = options.endpoint.as_deref() {
        config.ollama.endpoint = endpoint.to_string();
    }
    if let Some(model) = options.model.as_deref() {
        config.ollama.model = model.to_string();
    }
    if let Some(count) = options.variant_count {
        config.general.default_variant_count = count;
    }
    if let Some(template) = options.template_id.as_deref() {
        config.templates.active_template = template.to_string();
    }
    config.validate()?;
    let engine = PromptFilterEngine::from_config(config)?;
    let harness = HarnessKind::parse(&options.harness)?;
    let cwd = std::env::current_dir()
        .map_err(|error| PromptFilterError::Other(format!("could not read cwd: {error}")))?;

    let mut child = Command::new(&options.command[0])
        .args(&options.command[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|error| {
            PromptFilterError::Other(format!(
                "could not start '{}': {error}",
                options.command.join(" ")
            ))
        })?;
    let mut child_stdin = child
        .stdin
        .take()
        .ok_or_else(|| PromptFilterError::Other("agent stdin was not available".to_string()))?;

    eprintln!("\n[prompt-filter] refine your prompt locally, before it hits your agent.");
    eprintln!(
        "[prompt-filter] harness={} model={} endpoint={}",
        harness.as_str(),
        engine.config.ollama.model,
        engine.config.ollama.endpoint
    );
    eprintln!("[prompt-filter] 输入草稿后回车开始增强；输入 :quit 或 Ctrl-D 退出。\n");

    let mut quit_requested = false;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            eprintln!("[prompt-filter] agent 已退出（{status}）。");
            break;
        }

        let Some(raw_input) = selector::prompt_line(
            "\n[prompt-filter] 原始草稿（回车增强，空行直接转发，Ctrl-D 退出）：\n> ",
        )?
        else {
            break;
        };

        if raw_input.trim() == ":quit" || raw_input.trim() == ":q" {
            quit_requested = true;
            break;
        }

        if raw_input.trim().is_empty() {
            write_to_agent(&mut child_stdin, "")?;
            continue;
        }

        let context = if options.no_context || harness == HarnessKind::None {
            None
        } else {
            match harness::read_session(harness, &engine.config, &cwd) {
                Ok(context) => Some(context),
                Err(error) => {
                    eprintln!("[prompt-filter] 读取会话失败：{error}；将使用无上下文增强。");
                    None
                }
            }
        };

        let mut context_summary = "无前置上下文".to_string();
        if let Some(context) = &context {
            if let Some(warning) = &context.warning {
                eprintln!("[prompt-filter] {warning}");
            }
            if !context.messages.is_empty() {
                match engine.summarize_session(&context.messages) {
                    Ok(summary) => {
                        if let Some(warning) = &summary.warning {
                            eprintln!("[prompt-filter] {warning}");
                        }
                        context_summary = summary.text;
                    }
                    Err(error) => {
                        eprintln!("[prompt-filter] 上下文摘要失败：{error}；继续无上下文增强。");
                    }
                }
            }
        }

        let count = options
            .variant_count
            .unwrap_or(engine.config.general.default_variant_count);
        let template_id = options
            .template_id
            .as_deref()
            .unwrap_or(&engine.config.templates.active_template);
        let model = options
            .model
            .as_deref()
            .unwrap_or(&engine.config.ollama.model);

        let outcome = match engine.generate(GenerateRequest {
            raw_prompt: &raw_input,
            context_summary: &context_summary,
            variant_count: count,
            template_id,
            model: Some(model),
        }) {
            Ok(outcome) => outcome,
            Err(error) => {
                eprintln!("[prompt-filter] 增强失败：{error}");
                match selector::prompt_line("直接发送原始文本？[Y/n] ")? {
                    Some(answer)
                        if !matches!(answer.trim().to_ascii_lowercase().as_str(), "n" | "no") =>
                    {
                        write_to_agent(&mut child_stdin, &raw_input)?;
                    }
                    _ => {
                        eprintln!("[prompt-filter] 已取消本次输入。");
                    }
                }
                continue;
            }
        };

        if outcome.candidates.len() < count {
            eprintln!(
                "[warn] 模型只返回了 {} 条候选（期望 {} 条）。",
                outcome.candidates.len(),
                count
            );
        }

        let selection = selector::select(&outcome.candidates, &raw_input, engine.library())?;
        let (text, selected) = match selection {
            Selection::Selected(candidate) => {
                println!(
                    "[prompt-filter] 已选择候选 [{}]【{}】。",
                    candidate.index, candidate.label
                );
                (candidate.content.clone(), Some(candidate))
            }
            Selection::Raw => {
                println!("[prompt-filter] 使用原始文本。");
                (raw_input.clone(), None)
            }
            Selection::Edited(text) => {
                println!("[prompt-filter] 使用编辑后的内容。");
                let candidate = Candidate::new(1, "edited", text.clone());
                (text, Some(candidate))
            }
            Selection::Cancelled => {
                println!("[prompt-filter] 已取消本次输入。");
                continue;
            }
        };

        write_to_agent(&mut child_stdin, &text)?;

        if !options.no_history && engine.config.general.auto_save_history {
            if let Err(error) = engine.record_history(
                "wrapper",
                Some(harness.as_str()),
                &raw_input,
                &outcome.context_summary,
                &outcome.template_id,
                &outcome.candidates,
                selected.as_ref(),
                &outcome.model,
            ) {
                eprintln!("[prompt-filter] 写入历史失败：{error}");
            }
        }
    }

    if quit_requested {
        let _ = child.kill();
    }
    drop(child_stdin);
    match child.wait() {
        Ok(status) => eprintln!("[prompt-filter] agent 结束（{status}）。"),
        Err(error) => eprintln!("[prompt-filter] 等待 agent 退出失败：{error}"),
    }
    Ok(())
}

fn write_to_agent(stdin: &mut ChildStdin, text: &str) -> Result<()> {
    stdin
        .write_all(text.as_bytes())
        .and_then(|_| stdin.write_all(b"\n"))
        .and_then(|_| stdin.flush())
        .map_err(|error| {
            PromptFilterError::Other(format!("could not forward input to the agent: {error}"))
        })
}
