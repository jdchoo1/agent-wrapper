use crate::config::Config;
use crate::error::{PromptFilterError, Result};
use crate::util::{atomic_write, new_id, now_millis, slugify};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SavedPrompt {
    pub id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub origin: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub use_count: u64,
}

pub struct LibraryStore {
    root: PathBuf,
}

impl LibraryStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn from_config(config: &Config) -> Result<Self> {
        Ok(Self::new(config.library_dir()?))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn save(
        &self,
        title: &str,
        content: &str,
        tags: Vec<String>,
        source: impl Into<String>,
        origin: Option<String>,
    ) -> Result<SavedPrompt> {
        let title = title.trim();
        if title.is_empty() {
            return Err(PromptFilterError::InvalidInput(
                "title must not be empty".to_string(),
            ));
        }
        if content.trim().is_empty() {
            return Err(PromptFilterError::InvalidInput(
                "content must not be empty".to_string(),
            ));
        }
        let timestamp = now_millis();
        let id = format!("{}-{}-{}", slugify(title), timestamp, &new_id("p")[2..8]);
        let saved = SavedPrompt {
            id,
            title: title.to_string(),
            content: content.to_string(),
            tags,
            source: source.into(),
            origin,
            created_at: timestamp,
            updated_at: timestamp,
            use_count: 0,
        };
        self.write(&saved)?;
        Ok(saved)
    }

    pub fn list(&self) -> Result<Vec<SavedPrompt>> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        for entry in fs::read_dir(&self.root).map_err(|e| PromptFilterError::io(&self.root, e))? {
            let entry = entry.map_err(|e| PromptFilterError::io(&self.root, e))?;
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("toml") {
                continue;
            }
            let contents =
                fs::read_to_string(&path).map_err(|e| PromptFilterError::io(&path, e))?;
            let saved: SavedPrompt = toml::from_str(&contents).map_err(|error| {
                PromptFilterError::Config(format!(
                    "could not parse saved prompt {}: {error}",
                    path.display()
                ))
            })?;
            items.push(saved);
        }
        items.sort_by_key(|left| std::cmp::Reverse(left.updated_at));
        Ok(items)
    }

    pub fn get(&self, id: &str) -> Result<SavedPrompt> {
        let path = self.path_for(id)?;
        let contents = fs::read_to_string(&path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                PromptFilterError::NotFound(format!("saved prompt '{id}'"))
            } else {
                PromptFilterError::io(&path, error)
            }
        })?;
        toml::from_str(&contents).map_err(|error| {
            PromptFilterError::Config(format!(
                "could not parse saved prompt {}: {error}",
                path.display()
            ))
        })
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        let path = self.path_for(id)?;
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Err(PromptFilterError::NotFound(format!("saved prompt '{id}'")))
            }
            Err(error) => Err(PromptFilterError::io(&path, error)),
        }
    }

    pub fn touch(&self, id: &str) -> Result<SavedPrompt> {
        let mut saved = self.get(id)?;
        saved.use_count = saved.use_count.saturating_add(1);
        saved.updated_at = now_millis();
        self.write(&saved)?;
        Ok(saved)
    }

    pub fn search(&self, query: &str) -> Result<Vec<SavedPrompt>> {
        let query = query.trim().to_ascii_lowercase();
        if query.is_empty() {
            return self.list();
        }
        Ok(self
            .list()?
            .into_iter()
            .filter(|item| {
                item.title.to_ascii_lowercase().contains(&query)
                    || item.content.to_ascii_lowercase().contains(&query)
                    || item
                        .tags
                        .iter()
                        .any(|tag| tag.to_ascii_lowercase().contains(&query))
            })
            .collect())
    }

    pub fn export_all(&self, destination: &Path) -> Result<usize> {
        let items = self.list()?;
        let contents = serde_json::to_string_pretty(&items)?;
        atomic_write(destination, contents.as_bytes())?;
        Ok(items.len())
    }

    pub fn import_all(&self, source: &Path) -> Result<usize> {
        let contents = fs::read_to_string(source).map_err(|e| PromptFilterError::io(source, e))?;
        let items: Vec<SavedPrompt> = serde_json::from_str(&contents)?;
        for item in &items {
            self.write(item)?;
        }
        Ok(items.len())
    }

    fn write(&self, saved: &SavedPrompt) -> Result<()> {
        let path = self.path_for(&saved.id)?;
        let contents = toml::to_string_pretty(saved)?;
        atomic_write(&path, contents.as_bytes())
    }

    fn path_for(&self, id: &str) -> Result<PathBuf> {
        let valid = !id.trim().is_empty()
            && id.len() <= 120
            && id
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
        if !valid {
            return Err(PromptFilterError::InvalidInput(format!(
                "invalid saved prompt id: '{id}'"
            )));
        }
        Ok(self.root.join(format!("{id}.toml")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::new_id;

    fn temp_store() -> (LibraryStore, PathBuf) {
        let root = std::env::temp_dir().join(format!("prompt-filter-library-{}", new_id("test")));
        fs::create_dir_all(&root).unwrap();
        (LibraryStore::new(&root), root)
    }

    #[test]
    fn saves_lists_searches_and_deletes() {
        let (store, root) = temp_store();
        let saved = store
            .save(
                "Login prompt",
                "Implement login with JWT",
                vec!["backend".into()],
                "test",
                None,
            )
            .unwrap();
        assert_eq!(store.list().unwrap().len(), 1);
        assert_eq!(store.search("jwt").unwrap().len(), 1);
        assert_eq!(store.touch(&saved.id).unwrap().use_count, 1);
        store.delete(&saved.id).unwrap();
        assert!(store.list().unwrap().is_empty());
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn rejects_empty_content() {
        let (store, root) = temp_store();
        assert!(store.save("title", " ", vec![], "test", None).is_err());
        fs::remove_dir_all(root).ok();
    }

    #[test]
    fn exports_and_imports() {
        let (store, root) = temp_store();
        store.save("A", "content A", vec![], "test", None).unwrap();
        let export = root.join("export.json");
        assert_eq!(store.export_all(&export).unwrap(), 1);

        let (other, other_root) = temp_store();
        assert_eq!(other.import_all(&export).unwrap(), 1);
        assert_eq!(other.list().unwrap().len(), 1);
        fs::remove_dir_all(root).ok();
        fs::remove_dir_all(other_root).ok();
    }
}
