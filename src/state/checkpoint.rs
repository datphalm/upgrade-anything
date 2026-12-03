//! Checkpoints of a rung's worktree files: saved when an unverified worktree is removed or a
//! round is interrupted, restored when the rung is resumed in a new worktree.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::runs::RunRecord;
use super::{StatePaths, read_json, safe_path, write_json};
use crate::process;

#[derive(Deserialize, Serialize)]
struct Checkpoint {
    schema: String,
    files: Vec<Entry>,
}

#[derive(Deserialize, Serialize)]
struct Entry {
    path: PathBuf,
    missing: bool,
    link: Option<PathBuf>,
}

pub(crate) fn save(paths: &StatePaths, record: &RunRecord) -> Result<()> {
    let root = checkpoint_path(paths, record)?;
    safe_path(&paths.root, &root)?;
    let staging = root.with_extension("staging");
    safe_path(&paths.root, &staging)?;
    if staging.exists() {
        fs::remove_dir_all(&staging).context("removing incomplete checkpoint")?;
    }
    fs::create_dir_all(staging.join("files")).context("creating checkpoint files directory")?;
    let mut files = Vec::new();
    for path in project_paths(&record.worktree)? {
        files.push(save_file(&record.worktree, &staging, path)?);
    }
    write_json(
        staging.join("checkpoint.json"),
        &Checkpoint {
            schema: "upgrade-anything/checkpoint@1".to_owned(),
            files,
        },
    )?;
    if root.exists() {
        fs::remove_dir_all(&root).context("replacing previous checkpoint")?;
    }
    fs::rename(staging, &root).context("saving interruption checkpoint")
}

pub(crate) fn restore(paths: &StatePaths, record: &RunRecord) -> Result<()> {
    let root = checkpoint_path(paths, record)?;
    safe_path(&paths.root, &root)?;
    if !root.exists() {
        return Ok(());
    }
    let checkpoint: Checkpoint = read_json(root.join("checkpoint.json"))?;
    ensure!(
        checkpoint.schema == "upgrade-anything/checkpoint@1",
        "unsupported checkpoint schema"
    );
    for entry in checkpoint.files {
        restore_file(&record.worktree, &root, &entry)?;
    }
    fs::remove_dir_all(root).context("removing restored checkpoint")
}

fn checkpoint_path(paths: &StatePaths, record: &RunRecord) -> Result<PathBuf> {
    super::runs::validate_rung_id(&record.rung.id)?;
    Ok(paths.root.join("checkpoints").join(&record.rung.id))
}

fn project_paths(repo: &Path) -> Result<Vec<PathBuf>> {
    let output = process::output(
        Command::new("git")
            .args([
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ])
            .current_dir(repo),
        "listing files for interruption checkpoint",
    )?;
    crate::go::ensure_success(&output, "listing checkpoint files")?;
    let text = String::from_utf8(output.stdout).context("reading checkpoint file names")?;
    let mut paths = text
        .split('\0')
        .filter(|path| !path.is_empty())
        .filter(|path| !crate::go::generated_path(path.as_bytes()))
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

fn save_file(repo: &Path, root: &Path, path: PathBuf) -> Result<Entry> {
    let source = repo.join(&path);
    let metadata = match fs::symlink_metadata(&source) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Entry {
                path,
                missing: true,
                link: None,
            });
        }
        Err(error) => return Err(error).context("reading checkpoint source metadata"),
    };
    let link = if metadata.is_symlink() {
        Some(fs::read_link(&source).context("reading checkpoint symlink")?)
    } else {
        safe_path(repo, &source)?;
        ensure!(
            metadata.is_file(),
            "checkpoint cannot preserve non-file {}",
            source.display()
        );
        let target = root.join("files").join(&path);
        fs::create_dir_all(target.parent().context("checkpoint file has no parent")?)
            .context("creating checkpoint file parent")?;
        fs::copy(source, target).context("copying checkpoint file")?;
        None
    };
    Ok(Entry {
        path,
        missing: false,
        link,
    })
}

fn restore_file(repo: &Path, root: &Path, entry: &Entry) -> Result<()> {
    let target = repo.join(&entry.path);
    ensure!(
        !crate::go::generated_path(entry.path.to_string_lossy().as_bytes()),
        "generated path in checkpoint"
    );
    let parent = target.parent().context("checkpoint target has no parent")?;
    safe_path(repo, parent)?;
    let source = root.join("files").join(&entry.path);
    safe_path(root, &source)?;
    match fs::symlink_metadata(&target) {
        Ok(metadata) => {
            ensure!(!metadata.is_dir(), "checkpoint target is a directory");
            fs::remove_file(&target).context("replacing checkpoint target")?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(error) => return Err(error).context("checking checkpoint target"),
    }
    if entry.missing {
        return Ok(());
    }
    fs::create_dir_all(parent).context("creating restored file directory")?;
    if let Some(link) = &entry.link {
        restore_link(link, &target)
    } else {
        fs::copy(source, target).context("restoring checkpoint file")?;
        Ok(())
    }
}

#[cfg(unix)]
fn restore_link(link: &Path, target: &Path) -> Result<()> {
    std::os::unix::fs::symlink(link, target).context("restoring checkpoint symlink")
}

#[cfg(windows)]
fn restore_link(link: &Path, target: &Path) -> Result<()> {
    std::os::windows::fs::symlink_file(link, target).context("restoring checkpoint symlink")
}
