mod daemon;
mod init;
mod model;
mod paths;
mod render;
mod snippet;
mod sync;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::env;
use std::path::PathBuf;

use model::Registry;

#[derive(Parser)]
#[command(
    name = "pman",
    version,
    about = "Global prompt & memory manager for AI coding agents"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold .agents/ in the current project and register it for auto-sync.
    Init,
    /// Re-render this project's CLAUDE.md/AGENTS.md from its current inputs.
    Render,
    /// Re-render every registered project whose inputs changed.
    Sync {
        /// Force re-render all registered projects, even if inputs haven't changed.
        #[arg(long)]
        force: bool,
    },
    /// List all registered projects.
    List,
    /// Stop tracking a project (does not delete its .agents/ directory).
    Rm {
        /// Project path; defaults to the current directory.
        path: Option<PathBuf>,
    },
    /// Manage global snippets for this project.
    Snippet {
        #[command(subcommand)]
        action: SnippetAction,
    },
    /// Manage the background sync schedule (cron, runs every minute).
    Daemon {
        #[command(subcommand)]
        action: DaemonAction,
    },
}

#[derive(Subcommand)]
enum SnippetAction {
    /// List global snippets and whether they're enabled for this project.
    List,
    /// Enable a snippet for this project.
    Enable { name: String },
    /// Disable a snippet for this project.
    Disable { name: String },
}

#[derive(Subcommand)]
enum DaemonAction {
    Install,
    Uninstall,
    Status,
}

fn cwd() -> Result<PathBuf> {
    Ok(env::current_dir()?)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Init => init::init_project(&cwd()?),
        Command::Render => render::render_and_track(&cwd()?),
        Command::Sync { force } => sync::sync_all(force),
        Command::List => list_projects(),
        Command::Rm { path } => remove_project(path.unwrap_or(cwd()?)),
        Command::Snippet { action } => match action {
            SnippetAction::List => snippet::list(&cwd()?),
            SnippetAction::Enable { name } => snippet::enable(&cwd()?, &name),
            SnippetAction::Disable { name } => snippet::disable(&cwd()?, &name),
        },
        Command::Daemon { action } => match action {
            DaemonAction::Install => daemon::install(),
            DaemonAction::Uninstall => daemon::uninstall(),
            DaemonAction::Status => daemon::status(),
        },
    }
}

fn list_projects() -> Result<()> {
    let registry = Registry::load()?;
    if registry.projects.is_empty() {
        println!("No projects registered yet — run `pman init` inside a project.");
        return Ok(());
    }
    let mut paths: Vec<&String> = registry.projects.keys().collect();
    paths.sort();
    for p in paths {
        println!("{}", p);
    }
    Ok(())
}

fn remove_project(path: PathBuf) -> Result<()> {
    let mut registry = Registry::load()?;
    let key = path.to_string_lossy().to_string();
    if registry.projects.remove(&key).is_some() {
        registry.save()?;
        println!("Unregistered {}", key);
    } else {
        println!("{} was not registered.", key);
    }
    Ok(())
}
