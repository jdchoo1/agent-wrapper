use crate::error::{PromptFilterError, Result};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_and_marks() {
        let out = truncate_chars("abcdef", 3);
        assert!(out.starts_with("abc"));
        assert!(out.contains("truncated"));
    }
}
