//! Installed Python package versions, read from the project's `.venv` with the embedded
//! `installed.py`; they become the starting point of a ladder when the manifest allows it.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::selection::Subject;
use crate::ecosystem::EcosystemKind;
use crate::version::SubjectKind;

#[derive(Deserialize)]
struct InstalledVersions {
    schema: String,
    versions: BTreeMap<String, String>,
}

pub(super) fn apply(repo: &Path, subjects: &mut [Subject]) -> Result<()> {
    let repo = std::path::absolute(repo).context("resolving installed-package repository")?;
    let python = crate::python_runtime::interpreter(&repo);
    let candidates: Vec<_> = subjects.iter_mut().filter(|s| needs_version(s)).collect();
    if candidates.is_empty() || !python.is_file() {
        return Ok(());
    }
    let output = crate::process::output(
        Command::new(&python)
            .args(["-I", "-c", include_str!("installed.py")])
            .args(candidates.iter().map(|s| &s.query.name))
            .current_dir(&repo),
        "reading installed Python package versions",
    )?;
    ensure!(
        output.status.success(),
        "reading installed Python package versions failed with {}",
        output.status
    );
    let installed: InstalledVersions = serde_json::from_slice(&output.stdout)
        .context("reading installed Python package version metadata")?;
    ensure!(
        installed.schema == "upgrade-anything/installed-python@1",
        "unsupported installed Python version schema"
    );
    for subject in candidates {
        subject.installed_version = installed.versions.get(&subject.query.name).cloned();
    }
    Ok(())
}

/// Every Python package: the installed version is what the baseline tests ran against, so it
/// is the starting point whenever it satisfies the manifest (ranges such as `>=4.9,<5`).
fn needs_version(subject: &Subject) -> bool {
    subject.query.ecosystem == EcosystemKind::Python && subject.query.kind == SubjectKind::Package
}
