use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::paths;

fn default_output() -> Vec<String> {
    vec!["CLAUDE.md".to_string()]
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectSettings {
    #[serde(default = "default_output")]
    pub output: Vec<String>,
    #[serde(default)]
    pub snippets: HashMap<String, bool>,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            output: default_output(),
            snippets: HashMap::new(),
        }
    }
}

impl ProjectSettings {
    pub fn load_or_default(path: &Path) -> Result<Self> {
        if path.exists() {
            let text = fs::read_to_string(path)?;
            Ok(toml::from_str(&text)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }

    /// Whether a snippet is active for this project. `default_enabled` comes
    /// from the snippet file itself (see render::snippet_default_enabled) —
    /// most snippets default to on (opt-out per project), but tech-specific
    /// ones can default to off (opt-in per project). An explicit entry in
    /// this project's settings.toml always wins.
    pub fn snippet_enabled(&self, name: &str, default_enabled: bool) -> bool {
        *self.snippets.get(name).unwrap_or(&default_enabled)
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ProjectState {
    pub last_signature: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registry {
    pub projects: HashMap<String, ProjectState>,
}

impl Registry {
    pub fn load() -> Result<Self> {
        let path = paths::global_registry_path();
        if path.exists() {
            let text = fs::read_to_string(&path)?;
            if text.trim().is_empty() {
                return Ok(Self::default());
            }
            Ok(serde_json::from_str(&text)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = paths::global_registry_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn register(&mut self, project_root: &Path) {
        let key = project_root.to_string_lossy().to_string();
        self.projects.entry(key).or_insert_with(ProjectState::default);
    }
}
