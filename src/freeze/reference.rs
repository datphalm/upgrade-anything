//! A reference copy of the project taken at freeze time (everything except dependencies, `.env`
//! files and tool state, up to 64 MiB). Later checks read it instead of the live checkout,
//! which the agent can edit.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::artifacts::yarn_install_artifact;
use crate::state::{StatePaths, safe_path};

const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Reference {
    schema: String,
    files: BTreeMap<String, String>,
    #[serde(default)]
    isolated: bool,
}

pub(super) fn record(repository: &Path, baseline: &Path) -> Result<Reference> {
    // Node runners exclude dependency directories even when they discover hidden state.
    let destination = baseline.join("reference/node_modules");
    safe_path(repository, &destination)?;
    fs::create_dir_all(&destination).context("creating frozen file reference")?;
    let mut paths = Vec::new();
    collect(repository, repository, &mut paths, false)?;
    paths.sort();
    let mut files = BTreeMap::new();
    let mut remaining = MAX_BYTES;
    for relative in paths {
        let bytes = read_bounded(&repository.join(&relative), remaining)?;
        remaining -= bytes.len() as u64;
        let path = destination.join(&relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("creating frozen file directory")?;
        }
        fs::write(&path, &bytes).with_context(|| format!("freezing {}", relative.display()))?;
        files.insert(
            relative.to_string_lossy().replace('\\', "/"),
            digest(&bytes),
        );
    }
    Ok(Reference {
        schema: "upgrade-anything/reference@1".to_owned(),
        files,
        isolated: true,
    })
}

pub(crate) fn load(repository: &Path, reference: Option<&Reference>) -> Result<PathBuf> {
    let reference = reference
        .context("baseline has no frozen file reference; run freeze --force before upgrading")?;
    ensure!(
        reference.schema == "upgrade-anything/reference@1",
        "unsupported frozen file reference schema"
    );
    let root = StatePaths::new(repository).baseline.join("reference");
    let root = if reference.isolated {
        root.join("node_modules")
    } else {
        root
    };
    safe_path(repository, &root)?;
    ensure!(
        root.is_dir(),
        "frozen file reference is missing; run freeze --force before upgrading"
    );
    let mut remaining = MAX_BYTES;
    for (relative, expected) in &reference.files {
        let path = root.join(relative);
        safe_path(&root, &path)?;
        let bytes = read_bounded(&path, remaining)?;
        remaining -= bytes.len() as u64;
        ensure!(
            digest(&bytes) == *expected,
            "frozen file reference was modified: {relative}"
        );
    }
    let mut paths = Vec::new();
    collect(&root, &root, &mut paths, true)?;
    ensure!(
        paths.len() == reference.files.len(),
        "frozen file reference contains unexpected files"
    );
    Ok(root)
}

fn collect(root: &Path, directory: &Path, files: &mut Vec<PathBuf>, frozen: bool) -> Result<()> {
    let entries = fs::read_dir(directory)
        .with_context(|| format!("reading reference directory {}", directory.display()))?;
    for entry in entries {
        let entry = entry.context("reading reference directory entry")?;
        let kind = entry.file_type().context("checking reference file type")?;
        ensure!(
            !frozen || !kind.is_symlink(),
            "frozen file reference contains a symlink"
        );
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if ignored(&name) || (!frozen && yarn_install_artifact(&entry.path())) {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            collect(root, &path, files, frozen)?;
        } else if kind.is_file() {
            files.push(
                path.strip_prefix(root)
                    .context("making frozen file path relative")?
                    .to_path_buf(),
            );
        }
    }
    Ok(())
}

fn ignored(name: &str) -> bool {
    name == ".env"
        || name.starts_with(".env.")
        || matches!(
            name,
            ".git"
                | ".upgrade"
                | ".field"
                | ".ref"
                | "node_modules"
                | ".venv"
                | "venv"
                | ".systemvenv"
                | ".tox"
                | ".nox"
                | "target"
                | "__pycache__"
                | ".pytest_cache"
                | ".mypy_cache"
                | ".ruff_cache"
                | ".cache"
                | "build"
                | "dist"
                | "coverage"
                | ".coverage"
                | "htmlcov"
        )
        || name.ends_with(".pyc")
}

fn read_bounded(path: &Path, remaining: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .with_context(|| format!("opening frozen reference file {}", path.display()))?
        .take(remaining + 1)
        .read_to_end(&mut bytes)
        .with_context(|| format!("reading frozen reference file {}", path.display()))?;
    ensure!(
        bytes.len() as u64 <= remaining,
        "frozen file reference exceeds the 64 MiB limit at {}",
        path.display()
    );
    Ok(bytes)
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_direct_references_still_verify_hashes_and_reject_tampering() {
        let directory = tempfile::tempdir().unwrap();
        let repo = directory.path();
        let root = repo.join(".upgrade/baseline/reference");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("test_app.py"), "original\n").unwrap();
        let reference: Reference = serde_json::from_value(serde_json::json!({
            "schema": "upgrade-anything/reference@1",
            "files": {"test_app.py": digest(b"original\n")}
        }))
        .unwrap();
        assert_eq!(load(repo, Some(&reference)).unwrap(), root);
        fs::write(root.join("test_app.py"), "tampered\n").unwrap();
        assert!(
            load(repo, Some(&reference))
                .unwrap_err()
                .to_string()
                .contains("modified")
        );
    }

    #[test]
    fn freezes_yarn_configuration_without_copying_downloads_and_install_state() {
        let directory = tempfile::tempdir().unwrap();
        let repo = directory.path();
        for file in [
            ".yarn/cache/dependency.zip",
            ".yarn/unplugged/dependency/test.js",
            ".yarn/install-state.gz",
            ".yarn/build-state.yml",
            ".yarn/patches/dependency.patch",
            ".yarn/plugins/tool.cjs",
            ".yarn/releases/yarn.cjs",
            ".yarnrc.yml",
            "yarn.lock",
            "src/cache/test.js",
        ] {
            let path = repo.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "original\n").unwrap();
        }
        fs::File::create(repo.join(".yarn/cache/large.zip"))
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        let baseline = repo.join(".upgrade/baseline");
        let reference = record(repo, &baseline).unwrap();
        assert_eq!(
            reference
                .files
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            [
                ".yarn/patches/dependency.patch",
                ".yarn/plugins/tool.cjs",
                ".yarn/releases/yarn.cjs",
                ".yarnrc.yml",
                "src/cache/test.js",
                "yarn.lock",
            ]
        );
        let frozen = load(repo, Some(&reference)).unwrap();
        assert!(!frozen.join(".yarn/cache").exists());
        fs::write(frozen.join(".yarn/patches/dependency.patch"), "tampered\n").unwrap();
        assert!(
            load(repo, Some(&reference))
                .unwrap_err()
                .to_string()
                .contains("modified")
        );
    }
}
