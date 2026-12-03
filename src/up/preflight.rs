//! Checks before `up` changes anything: a clean Git working tree and a resolvable HEAD.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::process;
use crate::state::Canonical;
use crate::worktree;

pub(super) fn require_clean(repo: &Path) -> Result<()> {
    let output = process::output(
        Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(repo),
        "checking for uncommitted changes",
    )
    .context("checking the Git checkout; initialize Git and commit the project before upgrading")?;
    ensure!(
        output.status.success(),
        "could not check Git status; initialize Git and commit the project before upgrading"
    );
    ensure!(
        Path::new(String::from_utf8(output.stdout)?.trim()).canonical()? == repo.canonical()?,
        "up must run at the Git repository root; pass --repo <repository-root>"
    );
    ensure!(
        has_commits(repo)?,
        "the repository has no commits yet; commit the project, then rerun `upgrade-anything up`"
    );
    ensure!(
        worktree::clean_head(repo)?.is_some(),
        "working tree has uncommitted or untracked changes; commit or stash them, then rerun `upgrade-anything up`"
    );
    Ok(())
}

fn has_commits(repo: &Path) -> Result<bool> {
    let output = process::output(
        Command::new("git")
            .args(["rev-parse", "--verify", "--quiet", "HEAD"])
            .current_dir(repo),
        "checking for a first commit",
    )?;
    Ok(output.status.success())
}

pub(super) fn head(repo: &Path) -> Result<String> {
    worktree::head(repo).context("reading the clean checkout's HEAD commit")
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::require_clean;

    fn repository() -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        let repo = directory.path();
        for args in [
            vec!["init", "-q"],
            vec!["config", "user.name", "Fixture"],
            vec!["config", "user.email", "fixture@example.org"],
        ] {
            let output = Command::new("git")
                .args(args)
                .current_dir(repo)
                .output()
                .unwrap();
            assert!(output.status.success());
        }
        fs::write(repo.join("app.py"), "value = 1\n").unwrap();
        let output = Command::new("git")
            .args(["add", "app.py"])
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(output.status.success());
        let output = Command::new("git")
            .args(["commit", "-qm", "fixture"])
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(output.status.success());
        directory
    }

    #[test]
    fn a_repository_without_commits_asks_for_a_first_commit() {
        let directory = tempfile::tempdir().unwrap();
        let output = Command::new("git")
            .args(["init", "-q"])
            .current_dir(directory.path())
            .output()
            .unwrap();
        assert!(output.status.success());
        let error = require_clean(directory.path()).unwrap_err().to_string();
        assert!(error.contains("no commits yet"), "{error}");
    }

    #[test]
    fn clean_checkout_allows_upgrade_state_but_rejects_project_changes() {
        let directory = repository();
        fs::create_dir_all(directory.path().join(".upgrade")).unwrap();
        fs::write(directory.path().join(".upgrade/cache.json"), "cache").unwrap();
        assert!(require_clean(directory.path()).is_ok());
        fs::write(directory.path().join("app.py"), "value = 2\n").unwrap();
        let error = require_clean(directory.path()).unwrap_err().to_string();
        assert!(error.contains("commit or stash"));
    }

    #[test]
    fn refuses_untracked_staged_changes_and_a_project_subdirectory() {
        let directory = repository();
        let repo = directory.path();
        fs::write(repo.join("new.py"), "value = 2\n").unwrap();
        assert!(
            require_clean(repo)
                .unwrap_err()
                .to_string()
                .contains("commit or stash")
        );
        let output = Command::new("git")
            .args(["add", "new.py"])
            .current_dir(repo)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(
            require_clean(repo)
                .unwrap_err()
                .to_string()
                .contains("commit or stash")
        );
        fs::create_dir(repo.join("project")).unwrap();
        let error = require_clean(&repo.join("project"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("--repo <repository-root>"), "{error}");
    }
}
