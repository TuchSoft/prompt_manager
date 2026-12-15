use anyhow::{Context, Result};
use std::io::Write;
use std::process::{Command, Stdio};

use crate::paths;

const MARKER: &str = "# pman-managed-sync";

fn current_crontab_lines() -> Result<Vec<String>> {
    let output = Command::new("crontab").arg("-l").output();
    match output {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|s| s.to_string())
            .collect()),
        // `crontab -l` exits non-zero (with "no crontab for user") when none exists yet.
        Ok(_) => Ok(Vec::new()),
        Err(err) => Err(err).context("failed to run `crontab -l` — is cron available?"),
    }
}

fn write_crontab(lines: &[String]) -> Result<()> {
    let mut child = Command::new("crontab")
        .arg("-")
        .stdin(Stdio::piped())
        .spawn()
        .context("failed to run `crontab -`")?;
    {
        let stdin = child.stdin.as_mut().expect("piped stdin");
        for line in lines {
            writeln!(stdin, "{}", line)?;
        }
    }
    let status = child.wait()?;
    if !status.success() {
        anyhow::bail!("`crontab -` exited with {}", status);
    }
    Ok(())
}

pub fn install() -> Result<()> {
    let exe = std::env::current_exe().context("failed to resolve pman's own executable path")?;
    let log_path = paths::global_sync_log_path();
    let line = format!(
        "* * * * * {} sync >> {} 2>&1 {}",
        exe.display(),
        log_path.display(),
        MARKER
    );

    let mut lines = current_crontab_lines()?;
    lines.retain(|l| !l.contains(MARKER));
    lines.push(line);
    write_crontab(&lines)?;
    println!("Installed: pman sync will run every minute via cron.");
    println!("Logs: {}", log_path.display());
    Ok(())
}

pub fn uninstall() -> Result<()> {
    let mut lines = current_crontab_lines()?;
    let before = lines.len();
    lines.retain(|l| !l.contains(MARKER));
    let removed = lines.len() < before;
    write_crontab(&lines)?;
    if removed {
        println!("Removed pman's cron job.");
    } else {
        println!("No pman cron job was installed.");
    }
    Ok(())
}

pub fn status() -> Result<()> {
    let lines = current_crontab_lines()?;
    if lines.iter().any(|l| l.contains(MARKER)) {
        println!("pman sync cron job: installed (runs every minute).");
    } else {
        println!("pman sync cron job: not installed. Run `pman daemon install`.");
    }
    Ok(())
}
