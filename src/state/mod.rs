//! The `.upgrade/` state directory: well-known paths, JSON reading and writing with schema
//! checks, and path helpers.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) mod checkpoint;
pub(crate) mod lock;
pub(crate) mod runs;

/// `canonicalize` without the Windows `\\?\` prefix, which Git and most tools reject.
pub(crate) trait Canonical {
    fn canonical(&self) -> std::io::Result<PathBuf>;
}

impl<T: AsRef<Path> + ?Sized> Canonical for T {
    fn canonical(&self) -> std::io::Result<PathBuf> {
        let path = self.as_ref().canonicalize()?;
        #[cfg(windows)]
        if let Some(plain) = path.to_str().and_then(|text| text.strip_prefix(r"\\?\"))
            && plain.as_bytes().get(1) == Some(&b':')
        {
            return Ok(PathBuf::from(plain));
        }
        Ok(path)
    }
}

/// A path as printed for the user: relative to the current directory when it lies inside it,
/// so `.upgrade/reports/x.md` rather than a long absolute path. `.` for the directory itself.
pub(crate) fn shown(path: &Path) -> String {
    let current = std::env::current_dir().ok();
    let relative = current
        .iter()
        .flat_map(|current| [Some(current.clone()), current.canonical().ok()])
        .flatten()
        .find_map(|base| path.strip_prefix(base).ok().map(Path::to_path_buf));
    match relative {
        Some(relative) if relative.as_os_str().is_empty() => ".".to_owned(),
        Some(relative) => relative.display().to_string(),
        None => path.display().to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct StatePaths {
    pub root: PathBuf,
    pub cache: PathBuf,
    pub plan: PathBuf,
    pub baseline: PathBuf,
    pub worktrees: PathBuf,
    pub runs: PathBuf,
    pub rules: PathBuf,
}

impl StatePaths {
    pub fn new(repo: impl AsRef<Path>) -> Self {
        let root = repo.as_ref().join(".upgrade");
        Self {
            cache: root.join("cache"),
            plan: root.join("plan.json"),
            baseline: root.join("baseline"),
            worktrees: root.join("worktrees"),
            runs: root.join("runs"),
            rules: root.join("RULES.md"),
            root,
        }
    }

    /// The worktree directory for a rung; a scoped package id (`@scope/name@2`) nests one level.
    pub fn worktree(&self, rung_id: &str) -> PathBuf {
        rung_id
            .split('/')
            .fold(self.worktrees.clone(), |path, part| path.join(part))
    }
}

pub fn read_json<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T> {
    let path = path.as_ref();
    let bytes = fs::read(path).with_context(|| format!("reading JSON from {}", path.display()))?;
    serde_json::from_slice(&bytes).with_context(|| format!("parsing JSON from {}", path.display()))
}

pub fn write_json<T: Serialize>(path: impl AsRef<Path>, value: &T) -> Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("creating directory {}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(value).context("serializing JSON")?;
    let temporary = path.with_extension(format!("json-{}.tmp", std::process::id()));
    fs::write(&temporary, bytes)
        .with_context(|| format!("writing JSON to {}", temporary.display()))?;
    fs::rename(&temporary, path).with_context(|| format!("saving JSON to {}", path.display()))
}

pub(crate) fn safe_path(root: &Path, path: &Path) -> Result<()> {
    let relative = path
        .strip_prefix(root)
        .context("state path escapes repository")?;
    let mut current = root.to_path_buf();
    for component in relative.components() {
        ensure!(
            matches!(component, std::path::Component::Normal(_)),
            "unsafe state path"
        );
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) => ensure!(
                !metadata.is_symlink(),
                "refusing symlink in state path {}",
                current.display()
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
            Err(error) => return Err(error).context("checking state path"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::{StatePaths, read_json, write_json};

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct Sample {
        schema: String,
    }

    #[test]
    fn state_paths_live_under_upgrade_directory() {
        let paths = StatePaths::new("project");

        assert_eq!(paths.root, std::path::PathBuf::from("project/.upgrade"));
        assert_eq!(paths.plan, paths.root.join("plan.json"));
        assert_eq!(paths.baseline, paths.root.join("baseline"));
    }

    #[test]
    fn shown_paths_are_relative_inside_the_current_directory() {
        let current = std::env::current_dir().unwrap();
        let inside = current.join(".upgrade").join("reports");
        let expected = std::path::Path::new(".upgrade").join("reports");

        assert_eq!(super::shown(&current), ".");
        assert_eq!(super::shown(&inside), expected.display().to_string());
        let outside = std::env::temp_dir().join("elsewhere");
        if !outside.starts_with(&current) {
            assert_eq!(super::shown(&outside), outside.display().to_string());
        }
    }

    #[test]
    fn json_round_trip_creates_parent_directories() {
        let directory = tempfile::tempdir().expect("temporary directory should be available");
        let path = directory.path().join(".upgrade/plan.json");
        let expected = Sample {
            schema: "upgrade-anything/test@1".to_owned(),
        };

        write_json(&path, &expected).expect("JSON should be written");
        let actual: Sample = read_json(&path).expect("JSON should be read");

        assert_eq!(actual, expected);
    }
}
