use crate::error::{PromptFilterError, Result};
use chrono::Utc;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub fn now_millis() -> i64 {
    Utc::now().timestamp_millis()
}

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

pub fn new_id(prefix: &str) -> String {
    format!("{prefix}-{}", Uuid::new_v4())
}

pub fn home_dir() -> Result<PathBuf> {
    dirs::home_dir()
        .ok_or_else(|| PromptFilterError::Config("could not determine home directory".into()))
}

/// Write a file atomically by writing a sibling temporary file and renaming it.
pub fn atomic_write(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or_else(|| {
        PromptFilterError::InvalidInput(format!("path has no parent: {}", path.display()))
    })?;
    fs::create_dir_all(parent).map_err(|e| PromptFilterError::io(parent, e))?;

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("prompt-filter.tmp");
    let tmp = parent.join(format!(".{file_name}.{}.tmp", Uuid::new_v4()));
    {
        let mut file = fs::File::create(&tmp).map_err(|e| PromptFilterError::io(&tmp, e))?;
        file.write_all(contents)
            .map_err(|e| PromptFilterError::io(&tmp, e))?;
        file.sync_all()
            .map_err(|e| PromptFilterError::io(&tmp, e))?;
    }

    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(first_error) => {
            // Windows does not replace an existing target with rename. Retry once
            // after removing the target; a concurrent writer can still race, but
            // the temporary file prevents partial content.
            if path.exists() {
                fs::remove_file(path).map_err(|e| PromptFilterError::io(path, e))?;
                fs::rename(&tmp, path).map_err(|e| PromptFilterError::io(path, e))
            } else {
                let _ = fs::remove_file(&tmp);
                Err(PromptFilterError::io(path, first_error))
            }
        }
    }
}

pub fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(PromptFilterError::io(path, error)),
    }
}

pub fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    let mut out: String = value.chars().take(max_chars).collect();
    out.push_str("\n…[truncated]");
    out
}

/// Rough token estimate that is deliberately conservative for mixed CJK/Latin text.
pub fn estimate_tokens(value: &str) -> usize {
    let chars = value.chars().count();
    chars.div_ceil(3).max(1)
}

pub fn truncate_to_tokens(value: &str, max_tokens: usize) -> String {
    truncate_chars(value, max_tokens.saturating_mul(3))
}

pub fn slugify(value: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "item".to_string()
    } else {
        out.chars().take(60).collect()
    }
}

pub fn parse_boolish(value: &str, default: bool) -> bool {
    match value.trim().to_ascii_lowercase().as_str() {
        "" => default,
        "1" | "true" | "yes" | "y" | "on" => true,
        "0" | "false" | "no" | "n" | "off" => false,
        _ => default,
    }
}

/// Resolve `@file` / `-` command line text arguments.
pub fn read_text_argument(value: &str) -> Result<String> {
    if value == "-" {
        let mut buffer = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut buffer)
            .map_err(|e| PromptFilterError::io(PathBuf::from("<stdin>"), e))?;
        return Ok(buffer);
    }
    if let Some(path) = value.strip_prefix('@') {
        let path = PathBuf::from(path);
        return fs::read_to_string(&path).map_err(|e| PromptFilterError::io(&path, e));
    }
    Ok(value.to_string())
}

pub fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_and_marks() {
        let out = truncate_chars("abcdef", 3);
        assert!(out.starts_with("abc"));
        assert!(out.contains("truncated"));
    }

    #[test]
    fn slugifies_titles() {
        assert_eq!(slugify("  My Fancy Prompt!  "), "my-fancy-prompt");
        assert_eq!(slugify("中文 title"), "title");
    }

    #[test]
    fn parses_boolish_values() {
        assert!(parse_boolish("yes", false));
        assert!(!parse_boolish("off", true));
        assert!(parse_boolish("", true));
    }
}
