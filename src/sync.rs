use anyhow::Result;
use std::path::PathBuf;

use crate::model::Registry;
use crate::paths;
use crate::render;

/// Re-renders every registered project whose inputs changed since the last
/// tick, and drops projects whose .agents dir has disappeared. Designed to
/// be cheap to call every minute from cron: unchanged projects cost one
/// stat() per input file and nothing else.
pub fn sync_all(force: bool) -> Result<()> {
    let mut registry = Registry::load()?;
    let mut dirty = false;
    let mut gone: Vec<String> = Vec::new();

    for (path_str, state) in registry.projects.iter_mut() {
        let project_root = PathBuf::from(path_str);
        if !paths::project_agents_dir(&project_root).is_dir() {
            gone.push(path_str.clone());
            continue;
        }

        match render::signature(&project_root) {
            Ok(sig) if force || sig != state.last_signature => {
                render::render_project(&project_root)?;
                state.last_signature = sig;
                dirty = true;
                println!("synced {}", path_str);
            }
            Ok(_) => {}
            Err(err) => {
                eprintln!("skipping {}: {}", path_str, err);
            }
        }
    }

    for path_str in gone {
        registry.projects.remove(&path_str);
        dirty = true;
        println!("deregistered {} (.agents no longer exists)", path_str);
    }

    if dirty {
        registry.save()?;
    }
    Ok(())
}
