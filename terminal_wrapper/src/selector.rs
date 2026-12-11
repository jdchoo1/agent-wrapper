use prompt_filter_core::{Candidate, LibraryStore, PromptFilterError, Result};
use std::io::{self, IsTerminal, Write};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub enum Selection {
    Selected(Candidate),
    Raw,
    Edited(String),
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    Index(usize),
    Raw,
    Cancel,
    Edit,
    Save,
    Invalid,
}

pub fn parse_choice(input: &str, max: usize) -> Choice {
    let value = input.trim().to_ascii_lowercase();
    match value.as_str() {
        "r" | "raw" => Choice::Raw,
        "c" | "cancel" => Choice::Cancel,
        "e" | "edit" => Choice::Edit,
        "s" | "save" => Choice::Save,
        "" => Choice::Invalid,
        _ => match value.parse::<usize>() {
            Ok(index) if index >= 1 && index <= max => Choice::Index(index),
            _ => Choice::Invalid,
        },
    }
}

pub fn show_candidates(candidates: &[Candidate]) {
    println!("\n===== prompt-filter 候选提示词 =====");
    for candidate in candidates {
        println!("[{}] 【{}】", candidate.index, candidate.label);
        println!("{}", candidate.content);
        println!();
    }
    println!("-----------------------------------");
    println!("输入数字选择 | r=直接发原始 | c=取消 | e=编辑 | s=保存到模板库");
}

pub fn select(
    candidates: &[Candidate],
    raw_input: &str,
    library: &LibraryStore,
) -> Result<Selection> {
    show_candidates(candidates);

    loop {
        let Some(input) = prompt_line("> ")? else {
            return Ok(Selection::Cancelled);
        };

        match parse_choice(&input, candidates.len()) {
            Choice::Index(index) => {
                return Ok(Selection::Selected(candidates[index - 1].clone()));
            }
            Choice::Raw => return Ok(Selection::Raw),
            Choice::Cancel => return Ok(Selection::Cancelled),
            Choice::Edit => {
                let index = prompt_candidate_index(candidates.len())?;
                let edited = edit_text(&candidates[index - 1].content)?;
                return Ok(Selection::Edited(edited));
            }
            Choice::Save => {
                let index = prompt_candidate_index(candidates.len())?;
                let candidate = &candidates[index - 1];
                let default_title = default_title(&candidate.content);
                let title =
                    prompt_line(&format!("保存标题（回车使用 \"{default_title}\"）：\n> "))?
                        .filter(|value| !value.trim().is_empty())
                        .unwrap_or(default_title);
                match library.save(
                    &title,
                    &candidate.content,
                    vec!["candidate".to_string()],
                    "wrapper",
                    Some(raw_input.to_string()),
                ) {
                    Ok(saved) => println!(
                        "[prompt-filter] 已保存到模板库：{}（id={}）",
                        saved.title, saved.id
                    ),
                    Err(error) => eprintln!("[prompt-filter] 保存失败：{error}"),
                }
                println!("继续选择：");
            }
            Choice::Invalid => {
                println!("无效输入。请输入 1-{}，或 r/c/e/s。", candidates.len());
            }
        }
    }
}

fn prompt_candidate_index(max: usize) -> Result<usize> {
    loop {
        let Some(input) =
            prompt_line(&format!("选择要操作的候选序号 (1-{max}，回车默认 1)：\n> "))?
        else {
            return Ok(1);
        };
        if input.trim().is_empty() {
            return Ok(1);
        }
        match input.trim().parse::<usize>() {
            Ok(index) if index >= 1 && index <= max => return Ok(index),
            _ => println!("无效序号，请输入 1-{max}。"),
        }
    }
}

fn default_title(content: &str) -> String {
    let first_line = content.lines().next().unwrap_or("Saved prompt").trim();
    let mut title: String = first_line.chars().take(50).collect();
    if title.is_empty() {
        title = "Saved prompt".to_string();
    }
    title
}

pub fn edit_text(initial: &str) -> Result<String> {
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        if let Some(edited) = edit_with_editor(initial)? {
            return Ok(edited);
        }
    }
    inline_edit(initial)
}

fn edit_with_editor(initial: &str) -> Result<Option<String>> {
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".to_string());
    let mut parts = shlex::split(&editor).unwrap_or_else(|| vec![editor.clone()]);
    if parts.is_empty() {
        parts.push("vi".to_string());
    }

    let mut file = tempfile::Builder::new()
        .prefix("prompt-filter-edit-")
        .suffix(".md")
        .tempfile()
        .map_err(|error| {
            PromptFilterError::Other(format!("could not create temp file: {error}"))
        })?;
    file.write_all(initial.as_bytes())
        .and_then(|_| file.flush())
        .map_err(|error| PromptFilterError::Other(format!("could not write temp file: {error}")))?;

    let status = Command::new(&parts[0])
        .args(&parts[1..])
        .arg(file.path())
        .status();
    match status {
        Ok(status) if status.success() => {
            let edited = std::fs::read_to_string(file.path()).map_err(|error| {
                PromptFilterError::Other(format!("could not read edited file: {error}"))
            })?;
            Ok(Some(edited.trim().to_string()))
        }
        Ok(status) => {
            eprintln!("[prompt-filter] 编辑器退出码 {status}，改用行内编辑。");
            Ok(None)
        }
        Err(error) => {
            eprintln!("[prompt-filter] 无法启动编辑器（{error}），改用行内编辑。");
            Ok(None)
        }
    }
}

fn inline_edit(initial: &str) -> Result<String> {
    println!("\n当前内容：\n{initial}\n");
    println!("输入替换内容；单独一行输入 . 结束；直接回车保留当前内容。");
    let mut lines = Vec::new();
    loop {
        match prompt_line("| ")? {
            Some(line) if line == "." => break,
            Some(line) => lines.push(line),
            None => break,
        }
    }
    if lines.is_empty() {
        Ok(initial.to_string())
    } else {
        Ok(lines.join("\n"))
    }
}

pub fn prompt_line(prompt: &str) -> Result<Option<String>> {
    print!("{prompt}");
    io::stdout()
        .flush()
        .map_err(|error| PromptFilterError::Other(format!("could not flush stdout: {error}")))?;
    let mut buffer = String::new();
    let read = io::stdin()
        .read_line(&mut buffer)
        .map_err(|error| PromptFilterError::Other(format!("could not read stdin: {error}")))?;
    if read == 0 {
        return Ok(None);
    }
    Ok(Some(buffer.trim_end_matches(&['\r', '\n'][..]).to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_choices() {
        assert_eq!(parse_choice("1", 3), Choice::Index(1));
        assert_eq!(parse_choice("3", 3), Choice::Index(3));
        assert_eq!(parse_choice("4", 3), Choice::Invalid);
        assert_eq!(parse_choice("0", 3), Choice::Invalid);
        assert_eq!(parse_choice("r", 3), Choice::Raw);
        assert_eq!(parse_choice("RAW", 3), Choice::Raw);
        assert_eq!(parse_choice("c", 3), Choice::Cancel);
        assert_eq!(parse_choice("e", 3), Choice::Edit);
        assert_eq!(parse_choice("s", 3), Choice::Save);
        assert_eq!(parse_choice("", 3), Choice::Invalid);
    }
}
