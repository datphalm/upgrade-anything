//! Managed Git worktrees under `.upgrade/worktrees/` and their `upgrade-anything/<rung>`
//! branches: listing, validation, and status checks that ignore the tool's own state.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::process::{self, Cancellation};
use crate::state::runs::RunRecord;
use crate::state::safe_path;

pub(crate) struct ManagedWorktree {
    pub path: PathBuf,
    pub branch: String,
    pub id: String,
}

pub(crate) fn list(repo: &Path) -> Result<Vec<ManagedWorktree>> {
    let output = process::output(
        Command::new("git")
            .args(["worktree", "list", "--porcelain", "-z"])
            .current_dir(repo),
        "listing git worktrees",
    )?;
    crate::go::ensure_success(&output, "listing git worktrees")?;
    let text = String::from_utf8(output.stdout).context("reading git worktree paths")?;
    let root = repo.join(".upgrade/worktrees");
    let mut managed = Vec::new();
    for record in text.split("\0\0") {
        let path = record
            .split('\0')
            .find_map(|line| line.strip_prefix("worktree "));
        let branch = record
            .split('\0')
            .find_map(|line| line.strip_prefix("branch refs/heads/"));
        if let (Some(path), Some(branch)) = (path, branch)
            && let Ok(relative) = Path::new(path).strip_prefix(&root)
        {
            let id = relative.to_string_lossy().replace('\\', "/");
            crate::state::runs::validate_rung_id(&id)?;
            ensure!(
                branch == format!("upgrade-anything/{id}"),
                "worktree {} is on an unexpected branch; refusing cleanup",
                path
            );
            safe_path(repo, Path::new(path))?;
            managed.push(ManagedWorktree {
                path: path.into(),
                branch: branch.to_owned(),
                id,
            });
        }
    }
    managed.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(managed)
}

pub(crate) fn validate(repo: &Path, path: &Path, branch: &str) -> Result<()> {
    ensure!(
        list(repo)?
            .iter()
            .any(|tree| tree.path == path && tree.branch == branch),
        "{} is not the registered worktree for {branch}",
        path.display()
    );
    Ok(())
}

pub(crate) fn branch_exists(repo: &Path, branch: &str) -> Result<bool> {
    let reference = format!("refs/heads/{branch}");
    let output = process::output(
        Command::new("git")
            .args(["show-ref", "--quiet", "--verify", &reference])
            .current_dir(repo),
        "checking upgrade branch",
    )?;
    if output.status.code() == Some(1) {
        return Ok(false);
    }
    crate::go::ensure_success(&output, "checking upgrade branch")?;
    Ok(true)
}

pub(crate) fn head(repo: &Path) -> Result<String> {
    let output = process::output(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(repo),
        "reading repository HEAD",
    )?;
    crate::go::ensure_success(&output, "reading repository HEAD")?;
    Ok(String::from_utf8(output.stdout)
        .context("reading HEAD commit")?
        .trim()
        .to_owned())
}

/// HEAD when the checkout has no changes outside generated paths (`.venv`, `node_modules`,
/// caches and the tool's own state), which upgrade commits leave out as well.
pub(crate) fn clean_head(repo: &Path) -> Result<Option<String>> {
    let output = process::output(
        Command::new("git")
            .args([
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=all",
                "--",
                ".",
                ":(exclude).upgrade",
            ])
            .current_dir(repo),
        "checking for uncommitted changes",
    )?;
    crate::go::ensure_success(&output, "checking Git status")?;
    if changed_paths(&output.stdout).all(crate::go::generated_path) {
        Ok(Some(head(repo)?))
    } else {
        Ok(None)
    }
}

/// The paths in `git status --porcelain=v1 -z` output. A rename or copy entry is followed by
/// its original path, which is skipped.
fn changed_paths(status: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut entries = status
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty());
    std::iter::from_fn(move || {
        let entry = entries.next()?;
        if matches!(entry.first(), Some(b'R' | b'C')) {
            entries.next();
        }
        Some(entry.get(3..).unwrap_or_default())
    })
}

pub(crate) fn branch_head(repo: &Path, branch: &str) -> Result<String> {
    let reference = format!("refs/heads/{branch}");
    let output = process::output(
        Command::new("git")
            .args(["rev-parse", "--verify", &reference])
            .current_dir(repo),
        "reading verified upgrade branch",
    )?;
    crate::go::ensure_success(&output, "reading verified upgrade branch")?;
    Ok(String::from_utf8(output.stdout)
        .context("reading upgrade branch revision")?
        .trim()
        .to_owned())
}

pub(crate) fn isolate_lint_configuration(repo: &Path) -> Result<()> {
    let path = repo.join(".upgrade/worktrees/.eslintrc.json");
    safe_path(repo, &path)?;
    let parent = path.parent().context("lint boundary has no parent")?;
    fs::create_dir_all(parent).context("creating worktree configuration directory")?;
    // Nested worktrees must not inherit the original checkout's plugin installations.
    fs::write(&path, "{\"root\":true}\n").context("writing worktree ESLint configuration boundary")
}

pub(crate) fn create(repo: &Path, record: &RunRecord, cancellation: &Cancellation) -> Result<()> {
    safe_path(repo, &record.worktree)?;
    let parent = record.worktree.parent().context("worktree has no parent")?;
    fs::create_dir_all(parent).context("creating worktree parent directory")?;
    let mut command = Command::new("git");
    disable_checkout_hooks(repo, &mut command)?;
    command.args(["worktree", "add"]);
    if branch_exists(repo, &record.branch)? {
        command.arg(&record.worktree).arg(&record.branch);
    } else {
        command
            .args(["-b", &record.branch])
            .arg(&record.worktree)
            .arg(record.base_head.as_deref().unwrap_or("HEAD"));
    }
    let output = process::output_cancellable(
        command.current_dir(repo),
        None,
        "creating upgrade worktree",
        cancellation,
    )?;
    crate::go::ensure_success(&output, "creating upgrade worktree")
}

fn disable_checkout_hooks(repo: &Path, command: &mut Command) -> Result<()> {
    let path = repo.join(".upgrade/no-hooks");
    safe_path(repo, &path)?;
    fs::create_dir_all(&path).context("creating isolated Git hook directory")?;
    let path = fs::canonicalize(path).context("resolving isolated Git hook directory")?;
    command
        .arg("-c")
        .arg(format!("core.hooksPath={}", path.display()));
    Ok(())
}

pub(crate) fn remove(repo: &Path, path: &Path, branch: &str) -> Result<()> {
    validate(repo, path, branch)?;
    let output = process::output(
        Command::new("git")
            .args(["worktree", "remove", "--force"])
            .arg(path)
            .current_dir(repo),
        "removing upgrade worktree",
    )?;
    crate::go::ensure_success(&output, "removing upgrade worktree")
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::process::Command;

    fn git(repo: &Path, arguments: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(arguments)
            .current_dir(repo)
            .status()
            .unwrap();
        assert!(status.success(), "git {arguments:?}");
    }

    #[test]
    fn an_untracked_virtualenv_does_not_make_the_checkout_dirty() {
        let repo = tempfile::tempdir().unwrap();
        git(repo.path(), &["init", "-q"]);
        std::fs::write(repo.path().join("app.py"), "value = 1\n").unwrap();
        git(repo.path(), &["add", "app.py"]);
        git(repo.path(), &["commit", "-qm", "initial"]);
        std::fs::create_dir_all(repo.path().join(".venv/bin")).unwrap();
        std::fs::write(repo.path().join(".venv/bin/python"), "").unwrap();
        assert!(super::clean_head(repo.path()).unwrap().is_some());

        std::fs::write(repo.path().join("new.py"), "").unwrap();
        assert!(super::clean_head(repo.path()).unwrap().is_none());
    }

    #[test]
    fn a_renamed_entry_skips_its_original_path() {
        let status = b"R  new.py\0old.py\0?? .venv/x\0";
        let paths: Vec<_> = super::changed_paths(status).collect();
        assert_eq!(paths, [&b"new.py"[..], b".venv/x"]);
    }
}
