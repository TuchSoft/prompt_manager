use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use crate::model::Registry;
use crate::paths;
use crate::render;

const MEMORY_STUB_FILES: [&str; 8] = [
    "architecture.md",
    "patterns.md",
    "decisions.md",
    "gotchas.md",
    "filemap.md",
    "volatile.md",
    "index.md",
    "todo.md",
];

/// Reads a file from the global template directory (~/.agents/pman/templates).
fn read_template(name: &str) -> Result<String> {
    let path = paths::global_templates_dir().join(name);
    fs::read_to_string(&path).with_context(|| {
        format!(
            "failed to read template {} — is ~/.agents/pman/templates set up?",
            path.display()
        )
    })
}

/// Copies a template file into the global pman directory if the destination
/// does not already exist. Never overwrites files a user may have edited.
fn install_global_template(template_name: &str, dest_name: &str) -> Result<()> {
    let dest = paths::global_dir().join(dest_name);
    if dest.exists() {
        return Ok(());
    }
    let content = read_template(template_name)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&dest, content)?;
    Ok(())
}

/// Creates ~/.agents/pman defaults from the templates directory, if they
/// don't already exist. Never overwrites files a user may have edited.
pub fn ensure_global_scaffold() -> Result<()> {
    install_global_template("global_prompt.md", "global_prompt.md")?;

    let snippets_template_dir = paths::global_templates_dir().join("snippets");
    if snippets_template_dir.is_dir() {
        for entry in fs::read_dir(&snippets_template_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|ext| ext == "md").unwrap_or(false) {
                let file_name = path.file_name().unwrap().to_string_lossy();
                install_global_template(
                    &format!("snippets/{}", file_name),
                    &format!("snippets/{}", file_name),
                )?;
            }
        }
    }

    Ok(())
}

pub fn init_project(project_root: &Path) -> Result<()> {
    ensure_global_scaffold()?;

    let memory_dir = paths::project_memory_dir(project_root);
    fs::create_dir_all(&memory_dir)?;

    let prompt_path = paths::project_prompt_path(project_root);
    if !prompt_path.exists() {
        fs::write(&prompt_path, read_template("local_prompt.md")?)?;
    }

    let settings_path = paths::project_settings_path(project_root);
    if !settings_path.exists() {
        fs::write(&settings_path, read_template("settings.toml")?)?;
    }

    for name in MEMORY_STUB_FILES {
        let file_path = memory_dir.join(name);
        if !file_path.exists() {
            fs::write(&file_path, "")?;
        }
    }

    fs::create_dir_all(paths::project_docs_dir(project_root))?;

    let docs_index_path = paths::project_docs_index_path(project_root);
    if !docs_index_path.exists() {
        fs::write(&docs_index_path, read_template("docs_index.md")?)?;
    }

    let docs_todo_path = paths::project_docs_todo_path(project_root);
    if !docs_todo_path.exists() {
        fs::write(&docs_todo_path, read_template("docs_todo.md")?)?;
    }

    let mut registry = Registry::load()?;
    registry.register(project_root);
    registry.save()?;

    render::render_and_track(project_root)?;

    Ok(())
}
