use std::path::{Path, PathBuf};

pub fn global_dir() -> PathBuf {
    dirs::home_dir()
        .expect("could not determine home directory")
        .join(".agents")
        .join("pman")
}

pub fn global_templates_dir() -> PathBuf {
    global_dir().join("templates")
}

pub fn global_prompt_path() -> PathBuf {
    global_dir().join("global_prompt.md")
}

pub fn global_snippets_dir() -> PathBuf {
    global_dir().join("snippets")
}

pub fn global_registry_path() -> PathBuf {
    global_dir().join("registry.json")
}

pub fn global_sync_log_path() -> PathBuf {
    global_dir().join("sync.log")
}

pub fn project_agents_dir(project_root: &Path) -> PathBuf {
    project_root.join(".agents")
}

pub fn project_settings_path(project_root: &Path) -> PathBuf {
    project_agents_dir(project_root).join("settings.toml")
}

pub fn project_prompt_path(project_root: &Path) -> PathBuf {
    project_agents_dir(project_root).join("prompt.md")
}

pub fn project_memory_dir(project_root: &Path) -> PathBuf {
    project_agents_dir(project_root).join("memory")
}

pub fn project_docs_dir(project_root: &Path) -> PathBuf {
    project_root.join("docs")
}

pub fn project_docs_index_path(project_root: &Path) -> PathBuf {
    project_docs_dir(project_root).join("index.md")
}

pub fn project_docs_todo_path(project_root: &Path) -> PathBuf {
    project_docs_dir(project_root).join("todo.md")
}
