use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::model::ProjectSettings;
use crate::paths;
use crate::render;

pub fn list(project_root: &Path) -> Result<()> {
    let snippet_paths = render::sorted_snippet_paths();
    if snippet_paths.is_empty() {
        println!("No global snippets in {} — run `pman init` first.", paths::global_snippets_dir().display());
        return Ok(());
    }

    let settings = ProjectSettings::load_or_default(&paths::project_settings_path(project_root))?;

    for path in snippet_paths {
        let name = path.file_stem().unwrap().to_string_lossy().to_string();
        let raw = fs::read_to_string(&path)?;
        let default_enabled = render::snippet_default_enabled(&raw);
        let enabled = settings.snippet_enabled(&name, default_enabled);
        let state = match (enabled, default_enabled) {
            (true, _) => "enabled",
            (false, true) => "disabled",
            (false, false) => "disabled (opt-in)",
        };
        println!("{:<20} {}", name, state);
    }
    Ok(())
}

fn set_enabled(project_root: &Path, name: &str, enabled: bool) -> Result<()> {
    let settings_path = paths::project_settings_path(project_root);
    let mut settings = ProjectSettings::load_or_default(&settings_path)?;
    settings.snippets.insert(name.to_string(), enabled);
    settings.save(&settings_path)?;
    render::render_and_track(project_root)?;
    Ok(())
}

pub fn enable(project_root: &Path, name: &str) -> Result<()> {
    set_enabled(project_root, name, true)
}

pub fn disable(project_root: &Path, name: &str) -> Result<()> {
    set_enabled(project_root, name, false)
}
