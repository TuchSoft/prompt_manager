use anyhow::Result;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use crate::model::{ProjectSettings, Registry};
use crate::paths;

const MEMORY_FILES: [&str; 6] = [
    "filemap.md",
    "architecture.md",
    "patterns.md",
    "gotchas.md",
    "decisions.md",
    "volatile.md",
];

/// A snippet starting with this line defaults to OFF (opt-in per project)
/// instead of the normal ON-by-default (opt-out per project) behavior.
/// Meant for tech-specific snippets (e.g. moodle.md) that shouldn't show up
/// in every project just because they exist globally. The marker line is
/// stripped before the content is injected.
const DEFAULT_OFF_MARKER: &str = "<!-- pman-default: disabled -->";

pub fn snippet_default_enabled(raw: &str) -> bool {
    !raw.trim_start().starts_with(DEFAULT_OFF_MARKER)
}

fn strip_default_marker(raw: &str) -> &str {
    match raw.trim_start().strip_prefix(DEFAULT_OFF_MARKER) {
        Some(rest) => rest.trim_start_matches('\n'),
        None => raw,
    }
}

pub fn sorted_snippet_paths() -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(paths::global_snippets_dir()) else {
        return Vec::new();
    };
    let mut snippet_paths: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|ext| ext == "md").unwrap_or(false))
        .collect();
    snippet_paths.sort();
    snippet_paths
}

/// Snippet files enabled for this project, in render order, with their
/// marker line already stripped from the returned content.
pub fn active_snippets(settings: &ProjectSettings) -> Result<Vec<(PathBuf, String)>> {
    let mut active = Vec::new();
    for path in sorted_snippet_paths() {
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let raw = fs::read_to_string(&path)?;
        let default_enabled = snippet_default_enabled(&raw);
        if settings.snippet_enabled(&stem, default_enabled) {
            active.push((path, strip_default_marker(&raw).to_string()));
        }
    }
    Ok(active)
}

fn scale_headings(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.starts_with('#') {
                format!("#{}", line)
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn append_if_exists(out: &mut String, path: &Path, scale: bool) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let content = fs::read_to_string(path)?;
    if content.trim().is_empty() {
        return Ok(());
    }
    if scale {
        out.push_str(&scale_headings(&content));
    } else {
        out.push_str(&content);
    }
    out.push_str("\n\n");
    Ok(())
}

fn append_str(out: &mut String, content: &str) {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return;
    }
    out.push_str(trimmed);
    out.push_str("\n\n");
}

pub fn render_project(project_root: &Path) -> Result<()> {
    let settings = ProjectSettings::load_or_default(&paths::project_settings_path(project_root))?;
    let mut out = String::new();

    append_if_exists(&mut out, &paths::global_prompt_path(), false)?;

    for (_, content) in active_snippets(&settings)? {
        append_str(&mut out, &content);
    }

    append_if_exists(&mut out, &paths::project_prompt_path(project_root), false)?;

    let docs_dir = paths::project_docs_dir(project_root);
    let index_path = docs_dir.join("index.md");
    let todo_path = docs_dir.join("todo.md");
    if index_path.exists() || todo_path.exists() {
        out.push_str("# Project context\n\nOverview of the index of the human documentation, refer to it if necessary, read file when needed.\n\n");
        append_if_exists(&mut out, &index_path, true)?;
        append_if_exists(&mut out, &todo_path, true)?;
    }

    out.push_str("# Agent memory\n\n-----\n**From here down: memory files. These are effectively your memories; it's your responsibility to keep them up to date.**\n-----\n\n\n");
    let memory_dir = paths::project_memory_dir(project_root);
    for name in MEMORY_FILES {
        append_if_exists(&mut out, &memory_dir.join(name), true)?;
    }

    if settings.output.is_empty() {
        anyhow::bail!("settings.toml has an empty `output` list, nothing to write");
    }
    for target in &settings.output {
        let target_path = project_root.join(target);
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&target_path, &out)?;
    }
    Ok(())
}

/// Renders, then — if this project is registered — refreshes the registry's
/// stored signature so the next `pman sync` doesn't see a stale mismatch and
/// redundantly re-render a project that was just brought up to date by hand
/// (via `pman render` or `pman snippet enable/disable`).
pub fn render_and_track(project_root: &Path) -> Result<()> {
    render_project(project_root)?;
    let sig = signature(project_root)?;
    let mut registry = Registry::load()?;
    let key = project_root.to_string_lossy().to_string();
    if let Some(state) = registry.projects.get_mut(&key) {
        state.last_signature = sig;
        registry.save()?;
    }
    Ok(())
}

fn hash_mtime(hasher: &mut DefaultHasher, path: &Path) {
    path.to_string_lossy().hash(hasher);
    if let Ok(metadata) = fs::metadata(path) {
        if let Ok(modified) = metadata.modified() {
            if let Ok(since_epoch) = modified.duration_since(UNIX_EPOCH) {
                since_epoch.as_millis().hash(hasher);
            }
        }
    }
}

/// Cheap change-detection signature: hashes path + mtime of every file that
/// feeds the render (plus which snippets are currently active, since
/// enabling/disabling one changes the output without touching its mtime).
pub fn signature(project_root: &Path) -> Result<String> {
    let settings_path = paths::project_settings_path(project_root);
    let settings = ProjectSettings::load_or_default(&settings_path)?;
    let mut hasher = DefaultHasher::new();

    hash_mtime(&mut hasher, &paths::global_prompt_path());
    hash_mtime(&mut hasher, &settings_path);
    hash_mtime(&mut hasher, &paths::project_prompt_path(project_root));

    for (path, _) in active_snippets(&settings)? {
        hash_mtime(&mut hasher, &path);
    }
    // Snippets that exist globally but are disabled here still need to affect
    // the signature, otherwise toggling one off never triggers a re-render.
    for path in sorted_snippet_paths() {
        path.to_string_lossy().hash(&mut hasher);
    }

    let docs_dir = paths::project_docs_dir(project_root);
    hash_mtime(&mut hasher, &docs_dir.join("index.md"));
    hash_mtime(&mut hasher, &docs_dir.join("todo.md"));

    let memory_dir = paths::project_memory_dir(project_root);
    for name in MEMORY_FILES {
        hash_mtime(&mut hasher, &memory_dir.join(name));
    }

    Ok(format!("{:x}", hasher.finish()))
}
