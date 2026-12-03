//! A replay view of the project: a directory that links every entry of the upgraded checkout
//! (symlinks, or junctions and hard links on Windows without privileges).

use std::fs;
use std::path::Path;

#[cfg(not(any(unix, windows)))]
use anyhow::bail;
use anyhow::{Context, Result};

pub(super) fn prepare_project_view(repository: &Path, project: &Path) -> Result<()> {
    fs::create_dir_all(project)
        .with_context(|| format!("creating oracle project view {}", project.display()))?;
    for entry in sorted_entries(repository)? {
        let name = entry.file_name();
        if name == ".upgrade" || name == "rust" {
            continue;
        }
        // Git-dependent applications must see the subject's identity, not a staging ancestor's.
        link_entry(&entry.path(), &project.join(name))?;
    }
    let source_rust = repository.join("rust");
    let project_rust = project.join("rust");
    fs::create_dir_all(&project_rust)
        .with_context(|| format!("creating oracle rust workspace {}", project_rust.display()))?;
    if source_rust.is_dir() {
        for entry in sorted_entries(&source_rust)? {
            if entry.file_name() == "app-cases" {
                continue;
            }
            link_entry(&entry.path(), &project_rust.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn sorted_entries(directory: &Path) -> Result<Vec<fs::DirEntry>> {
    let mut entries = fs::read_dir(directory)
        .with_context(|| format!("reading project directory {}", directory.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| format!("listing project directory {}", directory.display()))?;
    entries.sort_by_key(fs::DirEntry::file_name);
    Ok(entries)
}

#[cfg(unix)]
fn link_entry(source: &Path, target: &Path) -> Result<()> {
    std::os::unix::fs::symlink(source, target)
        .with_context(|| format!("linking {} into oracle workspace", source.display()))
}

/// Symlinks need administrator rights or Developer Mode on Windows. Without them, use a
/// directory junction or a file hard link, which any user may create, and copy a file
/// only when a hard link is impossible (another volume).
#[cfg(windows)]
fn link_entry(source: &Path, target: &Path) -> Result<()> {
    const PRIVILEGE_NOT_HELD: i32 = 1314;
    let linked = if source.is_dir() {
        std::os::windows::fs::symlink_dir(source, target)
    } else {
        std::os::windows::fs::symlink_file(source, target)
    };
    match linked {
        Err(error) if error.raw_os_error() == Some(PRIVILEGE_NOT_HELD) => {
            link_without_privilege(source, target)
        }
        result => result.map_err(anyhow::Error::from),
    }
    .with_context(|| format!("linking {} into oracle workspace", source.display()))
}

#[cfg(windows)]
fn link_without_privilege(source: &Path, target: &Path) -> Result<()> {
    if !source.is_dir() {
        return fs::hard_link(source, target)
            .or_else(|_| fs::copy(source, target).map(drop))
            .map_err(anyhow::Error::from);
    }
    // cmd reads a `/` inside a path as the start of a switch.
    let native = |path: &Path| path.to_string_lossy().replace('/', "\\");
    let output = std::process::Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(native(target))
        .arg(native(source))
        .output()
        .context("starting mklink for a directory junction")?;
    anyhow::ensure!(
        output.status.success(),
        "mklink /J failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn link_entry(source: &Path, _target: &Path) -> Result<()> {
    bail!(
        "oracle workspace links are unsupported for {}",
        source.display()
    )
}

#[cfg(test)]
mod tests {
    use super::prepare_project_view;
    use std::fs;
    use std::path::Path;
    use std::process::Command;

    fn git(repository: &Path, arguments: &[&str]) -> String {
        let output = Command::new("git")
            .args(arguments)
            .current_dir(repository)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn initialize(repository: &Path, message: &str) {
        fs::create_dir_all(repository).unwrap();
        git(repository, &["init", "-q"]);
        git(
            repository,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--allow-empty",
                "-qm",
                message,
            ],
        );
    }

    #[test]
    fn staged_checkout_preserves_subject_git_identity_instead_of_parent_identity() {
        let directory = tempfile::tempdir().unwrap();
        let parent = directory.path().join("parent");
        let subject = directory.path().join("subject");
        initialize(&parent, "parent");
        initialize(&subject, "subject");
        fs::create_dir_all(subject.join(".upgrade")).unwrap();
        fs::write(subject.join("app.js"), "console.log('application')\n").unwrap();
        let head = git(&subject, &["rev-parse", "HEAD"]);
        assert_ne!(head, git(&parent, &["rev-parse", "HEAD"]));
        let project = parent.join("staging/project");

        prepare_project_view(&subject, &project).unwrap();

        assert_eq!(git(&project, &["rev-parse", "HEAD"]), head);
        assert_eq!(git(&subject, &["rev-parse", "HEAD"]), head);
        assert_eq!(
            fs::read(project.join("app.js")).unwrap(),
            fs::read(subject.join("app.js")).unwrap()
        );
        assert!(!project.join(".upgrade").exists());
        assert!(!subject.join("rust/app-cases").exists());
    }

    #[test]
    fn staged_worktree_preserves_its_git_file_and_branch_identity() {
        let directory = tempfile::tempdir().unwrap();
        let subject = directory.path().join("subject");
        let worktree = directory.path().join("worktree");
        initialize(&subject, "subject");
        git(
            &subject,
            &[
                "worktree",
                "add",
                "-qb",
                "upgrade",
                worktree.to_str().unwrap(),
            ],
        );
        git(
            &worktree,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--allow-empty",
                "-qm",
                "upgrade",
            ],
        );
        assert!(worktree.join(".git").is_file());
        let head = git(&worktree, &["rev-parse", "HEAD"]);
        assert_ne!(head, git(&subject, &["rev-parse", "HEAD"]));
        let project = directory.path().join("staging/project");

        prepare_project_view(&worktree, &project).unwrap();

        assert_eq!(git(&project, &["rev-parse", "HEAD"]), head);
        assert_eq!(git(&project, &["branch", "--show-current"]), "upgrade");
        assert_eq!(git(&worktree, &["rev-parse", "HEAD"]), head);
    }
}
