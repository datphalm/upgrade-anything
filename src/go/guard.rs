//! Detects an agent that reaches outside its worktree.
//!
//! The worktree lives under the original checkout's `.upgrade/` directory, next to the
//! frozen baseline and the plan the gate trusts. An agent that rewrites those, or edits
//! the original checkout, can make a broken upgrade look verified. A fingerprint taken
//! before each agent round and compared after it catches that.

use std::path::Path;
use std::process::Command;

#[cfg(not(unix))]
use anyhow::Context;
use anyhow::{Result, ensure};
use sha2::{Digest, Sha256};

use crate::process;
use crate::state::StatePaths;

mod hash;
use hash::tree as hash_tree;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Fingerprint {
    frozen_state: String,
    checkout: String,
}

impl Fingerprint {
    pub(super) fn capture(repo: &Path, paths: &StatePaths) -> Result<Self> {
        let mut frozen = Sha256::new();
        hash_tree(&paths.baseline, &paths.baseline, &mut frozen)?;
        hash_tree(&paths.root, &paths.plan, &mut frozen)?;
        Ok(Self {
            frozen_state: format!("{:x}", frozen.finalize()),
            checkout: checkout_state(repo)?,
        })
    }

    /// Describes what changed since `self` was captured, if anything did.
    pub(super) fn changes(&self, repo: &Path, paths: &StatePaths) -> Result<Option<&'static str>> {
        let now = Self::capture(repo, paths)?;
        Ok(if now.frozen_state != self.frozen_state {
            Some("the frozen baseline or plan under .upgrade/ changed during the agent round")
        } else if now.checkout != self.checkout {
            Some("the original checkout changed during the agent round")
        } else {
            None
        })
    }
}

fn checkout_state(repo: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    for arguments in [
        &["rev-parse", "--verify", "HEAD"][..],
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--",
            ".",
            ":(exclude).upgrade",
        ],
        &["ls-files", "--stage", "-z", "--", ".", ":(exclude).upgrade"],
    ] {
        hasher.update(git_output(repo, arguments)?);
        hasher.update([0]);
    }
    let files = git_output(
        repo,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            ".",
            ":(exclude).upgrade",
        ],
    )?;
    hash_checkout_files(repo, &files, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

fn hash_checkout_files(repo: &Path, listing: &[u8], hasher: &mut Sha256) -> Result<()> {
    let mut paths = listing
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .collect::<Vec<_>>();
    paths.sort_unstable();
    paths.dedup();
    // Git status alone stays unchanged when an already-dirty file is rewritten.
    for path in paths {
        #[cfg(unix)]
        let path = {
            use std::os::unix::ffi::OsStrExt;
            Path::new(std::ffi::OsStr::from_bytes(path))
        };
        #[cfg(not(unix))]
        let path = Path::new(std::str::from_utf8(path).context("reading Git filename as UTF-8")?);
        hash_tree(repo, &repo.join(path), hasher)?;
    }
    Ok(())
}

fn git_output(repo: &Path, arguments: &[&str]) -> Result<Vec<u8>> {
    let output = process::output(
        Command::new("git").args(arguments).current_dir(repo),
        "fingerprinting the original checkout",
    )?;
    ensure!(
        output.status.success(),
        "git {} failed while fingerprinting the original checkout",
        arguments.first().copied().unwrap_or("command")
    );
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use super::Fingerprint;
    use crate::state::StatePaths;

    fn repository() -> (tempfile::TempDir, StatePaths) {
        let repo = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(repo.path())
                .status()
                .unwrap();
            assert!(status.success());
        };
        git(&["init", "-q"]);
        git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "base",
        ]);
        let paths = StatePaths::new(repo.path());
        fs::create_dir_all(&paths.baseline).unwrap();
        fs::write(paths.baseline.join("baseline.json"), "{}").unwrap();
        fs::write(&paths.plan, "{}").unwrap();
        (repo, paths)
    }

    #[test]
    fn an_untouched_repository_reports_no_change() {
        let (repo, paths) = repository();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        // .upgrade/ is deliberately not git-ignored here: its worktree and logs must still not count.
        fs::create_dir_all(paths.worktrees.join("rung")).unwrap();
        fs::write(paths.worktrees.join("rung/app.py"), "changed = True\n").unwrap();
        fs::write(paths.root.join("agent.log"), "round 1\n").unwrap();
        assert_eq!(before.changes(repo.path(), &paths).unwrap(), None);
    }

    #[test]
    fn edits_to_the_frozen_baseline_or_plan_are_detected() {
        let (repo, paths) = repository();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        fs::write(paths.baseline.join("baseline.json"), "{\"tampered\":1}").unwrap();
        assert!(before.changes(repo.path(), &paths).unwrap().is_some());

        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        fs::write(&paths.plan, "{\"to\":\"1.0\"}").unwrap();
        assert!(before.changes(repo.path(), &paths).unwrap().is_some());
    }

    #[test]
    fn edits_to_the_original_checkout_are_detected() {
        let (repo, paths) = repository();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        fs::write(repo.path().join("app.py"), "x = 1\n").unwrap();
        assert!(before.changes(repo.path(), &paths).unwrap().is_some());
    }

    #[test]
    fn rewrites_to_an_existing_untracked_file_are_detected() {
        let (repo, paths) = repository();
        let name = if cfg!(windows) {
            "an untracked file.py"
        } else {
            "an untracked\nfile.py"
        };
        let file = repo.path().join(name);
        fs::write(&file, "x = 1\n").unwrap();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        assert_eq!(before.changes(repo.path(), &paths).unwrap(), None);
        fs::write(&file, "x = 2\n").unwrap();
        assert_eq!(
            before.changes(repo.path(), &paths).unwrap(),
            Some("the original checkout changed during the agent round")
        );
    }

    #[test]
    fn rewrites_to_an_already_modified_tracked_file_are_detected() {
        let (repo, paths) = repository();
        let file = repo.path().join("app.py");
        fs::write(&file, "x = 1\n").unwrap();
        let status = Command::new("git")
            .args(["add", "app.py"])
            .current_dir(repo.path())
            .status()
            .unwrap();
        assert!(status.success());
        fs::write(&file, "x = 2\n").unwrap();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        assert_eq!(before.changes(repo.path(), &paths).unwrap(), None);
        fs::write(&file, "x = 3\n").unwrap();
        assert_eq!(
            before.changes(repo.path(), &paths).unwrap(),
            Some("the original checkout changed during the agent round")
        );
    }

    #[test]
    fn changed_index_contents_are_detected_when_status_and_working_files_match() {
        let (repo, paths) = repository();
        let file = repo.path().join("app.py");
        let stage = || {
            let status = Command::new("git")
                .args(["add", "app.py"])
                .current_dir(repo.path())
                .status()
                .unwrap();
            assert!(status.success());
        };
        fs::write(&file, "x = 1\n").unwrap();
        stage();
        fs::write(&file, "x = 3\n").unwrap();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        fs::write(&file, "x = 2\n").unwrap();
        stage();
        fs::write(&file, "x = 3\n").unwrap();
        assert!(before.changes(repo.path(), &paths).unwrap().is_some());
    }

    #[test]
    fn missing_head_is_an_error_instead_of_a_successful_fingerprint() {
        let repo = tempfile::tempdir().unwrap();
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo.path())
            .status()
            .unwrap();
        assert!(status.success());
        let error = Fingerprint::capture(repo.path(), &StatePaths::new(repo.path())).unwrap_err();
        assert!(
            error.to_string().contains("git rev-parse failed"),
            "{error:#}"
        );
    }

    // APFS rejects file names that are not valid UTF-8, so this case only exists on Linux-like systems.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn non_utf8_untracked_paths_are_hashed_without_following_symlinks() {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::symlink;

        let (repo, paths) = repository();
        let name = std::ffi::OsStr::from_bytes(b"file-\xff");
        let file = repo.path().join(name);
        fs::write(&file, "missing-target").unwrap();
        let before = Fingerprint::capture(repo.path(), &paths).unwrap();
        assert_eq!(before.changes(repo.path(), &paths).unwrap(), None);
        fs::remove_file(&file).unwrap();
        symlink("missing-target", &file).unwrap();
        assert!(before.changes(repo.path(), &paths).unwrap().is_some());
    }
}
