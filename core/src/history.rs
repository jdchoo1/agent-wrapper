use crate::candidates::Candidate;
use crate::config::Config;
use crate::error::{PromptFilterError, Result};
use crate::util::{new_id, now_rfc3339};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp: String,
    pub source: String,
    pub harness: Option<String>,
    pub raw_prompt: String,
    pub context_summary: String,
    pub template_id: String,
    pub candidates: Vec<Candidate>,
    pub selected: Option<Candidate>,
    pub model: String,
}

impl HistoryEntry {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source: impl Into<String>,
        harness: Option<String>,
        raw_prompt: impl Into<String>,
        context_summary: impl Into<String>,
        template_id: impl Into<String>,
        candidates: Vec<Candidate>,
        selected: Option<Candidate>,
        model: impl Into<String>,
    ) -> Self {
        Self {
            id: new_id("run"),
            timestamp: now_rfc3339(),
            source: source.into(),
            harness,
            raw_prompt: raw_prompt.into(),
            context_summary: context_summary.into(),
            template_id: template_id.into(),
            candidates,
            selected,
            model: model.into(),
        }
    }
}

pub struct HistoryStore {
    path: PathBuf,
    limit: usize,
}

impl HistoryStore {
    pub fn new(path: impl Into<PathBuf>, limit: usize) -> Self {
        Self {
            path: path.into(),
            limit: limit.max(1),
        }
    }

    pub fn from_config(config: &Config) -> Result<Self> {
        Ok(Self::new(
            config.history_path()?,
            config.general.history_limit,
        ))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn append(&self, entry: &HistoryEntry) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| PromptFilterError::io(parent, e))?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|e| PromptFilterError::io(&self.path, e))?;
        let line = serde_json::to_string(entry)?;
        file.write_all(line.as_bytes())
            .and_then(|_| file.write_all(b"\n"))
            .and_then(|_| file.flush())
            .map_err(|e| PromptFilterError::io(&self.path, e))?;
        Ok(())
    }

    pub fn list(&self, limit: usize) -> Result<Vec<HistoryEntry>> {
        let contents = match fs::read_to_string(&self.path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(PromptFilterError::io(&self.path, error)),
        };
        let mut entries = Vec::new();
        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // Keep the history readable even if one line was partially written.
            if let Ok(entry) = serde_json::from_str::<HistoryEntry>(line) {
                entries.push(entry);
            }
        }
        entries.reverse();
        entries.truncate(limit.min(self.limit));
        Ok(entries)
    }

    pub fn get(&self, id: &str) -> Result<Option<HistoryEntry>> {
        Ok(self
            .list(self.limit)?
            .into_iter()
            .find(|entry| entry.id == id))
    }

    pub fn clear(&self) -> Result<()> {
        match fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(PromptFilterError::io(&self.path, error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::new_id;

    fn temp_path() -> PathBuf {
        std::env::temp_dir()
            .join(format!("prompt-filter-history-{}", new_id("test")))
            .join("history.jsonl")
    }

    fn entry(raw: &str) -> HistoryEntry {
        HistoryEntry::new(
            "test",
            None,
            raw,
            "ctx",
            "default",
            vec![Candidate::new(1, "A", "candidate")],
            None,
            "qwen3.5:9b",
        )
    }

    #[test]
    fn appends_and_lists_newest_first() {
        let path = temp_path();
        let store = HistoryStore::new(&path, 100);
        store.append(&entry("one")).unwrap();
        store.append(&entry("two")).unwrap();
        let entries = store.list(10).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].raw_prompt, "two");
        fs::remove_dir_all(path.parent().unwrap()).ok();
    }

    #[test]
    fn gets_by_id_and_clears() {
        let path = temp_path();
        let store = HistoryStore::new(&path, 100);
        let item = entry("one");
        store.append(&item).unwrap();
        assert!(store.get(&item.id).unwrap().is_some());
        store.clear().unwrap();
        assert!(store.list(10).unwrap().is_empty());
        fs::remove_dir_all(path.parent().unwrap()).ok();
    }
}
