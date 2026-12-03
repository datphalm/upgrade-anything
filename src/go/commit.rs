//! Commit a rung's worktree on its branch, leaving out the tool's state and generated files.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::Result;

use super::ensure_success;
use crate::plan::Rung;
use crate::process::{self, Cancellation};

pub(super) fn worktree(worktree: &Path, rung: &Rung, cancellation: &Cancellation) -> Result<()> {
    stage_upgrade_inner(worktree, cancellation)?;
    let message = format!("upgrade-anything: {}", rung.id);
    if already_committed(worktree, &message)? {
        return Ok(());
    }
    let output = process::output_cancellable(
        Command::new("git")
            .args(["commit", "-m", &message])
            .current_dir(worktree),
        None,
        "committing verified upgrade worktree",
        cancellation,
    )?;
    ensure_success(&output, "committing verified upgrade worktree")
}

fn already_committed(worktree: &Path, message: &str) -> Result<bool> {
    let output = process::output(
        Command::new("git")
            .args(["diff", "--cached", "--quiet", "HEAD", "--"])
            .current_dir(worktree),
        "checking verified upgrade changes",
    )?;
    if output.status.success() {
        let commit = process::output(
            Command::new("git")
                .args(["log", "-1", "--format=%s"])
                .current_dir(worktree),
            "checking verified upgrade commit",
        )?;
        ensure_success(&commit, "checking verified upgrade commit")?;
        return Ok(String::from_utf8_lossy(&commit.stdout).trim() == message);
    }
    if output.status.code() == Some(1) {
        return Ok(false);
    }
    ensure_success(&output, "checking verified upgrade changes")?;
    Ok(false)
}

#[cfg(test)]
pub(super) fn stage_upgrade(worktree: &Path) -> Result<()> {
    stage_upgrade_inner(worktree, &Cancellation::default())
}

fn stage_upgrade_inner(worktree: &Path, cancellation: &Cancellation) -> Result<()> {
    let paths = project_paths(worktree)?;
    if !paths.is_empty() {
        stage_paths(worktree, &paths, cancellation)?;
    }
    let output = process::output(
        Command::new("git")
            .args([
                "reset",
                "--quiet",
                "HEAD",
                "--",
                ".upgrade",
                ".venv",
                ".systemvenv",
                ".pytest_cache",
                "node_modules",
                "TASK.md",
                ":(glob)**/__pycache__/**",
                ":(glob)**/.coverage",
                ":(glob)**/.coverage.*",
            ])
            .current_dir(worktree),
        "excluding generated upgrade files from the index",
    )?;
    ensure_success(&output, "excluding generated upgrade files")
}

fn project_paths(worktree: &Path) -> Result<Vec<u8>> {
    let output = process::output(
        Command::new("git")
            .args([
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ])
            .current_dir(worktree),
        "listing upgrade files to stage",
    )?;
    ensure_success(&output, "listing upgrade files")?;
    let paths = output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty() && !is_generated(path))
        .collect::<BTreeSet<_>>();
    Ok(paths
        .into_iter()
        .flat_map(|path| path.iter().copied().chain([0]))
        .collect())
}

pub(crate) fn is_generated(path: &[u8]) -> bool {
    path == b"TASK.md"
        || path.split(|byte| *byte == b'/').any(|component| {
            matches!(component, b"__pycache__" | b".coverage")
                || component.starts_with(b".coverage.")
        })
        || matches!(
            path.split(|byte| *byte == b'/').next(),
            Some(
                b".git"
                    | b".upgrade"
                    | b".venv"
                    | b".systemvenv"
                    | b".pytest_cache"
                    | b"node_modules"
            )
        )
}

fn stage_paths(worktree: &Path, paths: &[u8], cancellation: &Cancellation) -> Result<()> {
    let output = process::output_cancellable(
        Command::new("git")
            .args([
                "--literal-pathspecs",
                "add",
                "-A",
                "--pathspec-from-file=-",
                "--pathspec-file-nul",
            ])
            .current_dir(worktree),
        Some(paths),
        "staging upgrade files",
        cancellation,
    )?;
    ensure_success(&output, "staging upgrade files")
}
