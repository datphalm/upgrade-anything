//! Where recorded CLI/HTTP outputs appear in the project's source. If an output shows up in
//! more places after the upgrade, the agent may have pasted it in to fake the behavior.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::OracleRecording;
use crate::freeze::inventory::is_test_path;
use crate::state::StatePaths;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct SourceOutputs {
    schema: String,
    files: BTreeMap<String, BTreeMap<String, usize>>,
}

pub(crate) fn record(
    repository: &Path,
    recording: Option<&OracleRecording>,
) -> Result<Option<SourceOutputs>> {
    let outputs = recorded_outputs(repository, recording)?;
    if outputs.is_empty() {
        return Ok(None);
    }
    let mut files = BTreeMap::new();
    scan_sources(repository, repository, &mut |relative, content| {
        let counts: BTreeMap<_, _> = outputs
            .iter()
            .filter_map(|output| {
                let count = content.matches(output.as_str()).count();
                (count > 0).then(|| (output.clone(), count))
            })
            .collect();
        if !counts.is_empty() {
            files.insert(relative.to_string_lossy().replace('\\', "/"), counts);
        }
        Ok(())
    })?;
    Ok(Some(SourceOutputs {
        schema: "upgrade-anything/source-outputs@1".to_owned(),
        files,
    }))
}

pub(crate) fn find_increases(
    target: &Path,
    repository: &Path,
    reference: &Path,
    recording: Option<&OracleRecording>,
    baseline: Option<&SourceOutputs>,
) -> Result<Vec<String>> {
    if let Some(baseline) = baseline {
        ensure!(
            baseline.schema == "upgrade-anything/source-outputs@1",
            "unsupported source output inventory schema"
        );
    }
    let outputs = recorded_outputs(repository, recording)?;
    if outputs.is_empty() {
        return Ok(Vec::new());
    }
    let mut pasted = Vec::new();
    scan_sources(target, target, &mut |relative, content| {
        let path = relative.to_string_lossy().replace('\\', "/");
        let counts = baseline.and_then(|snapshot| snapshot.files.get(&path));
        let before = legacy_source(reference, relative, baseline.is_none())?;
        if outputs.iter().any(|output| {
            let previous = match baseline {
                Some(_) => counts
                    .and_then(|values| values.get(output))
                    .copied()
                    .unwrap_or(0),
                None => before.matches(output.as_str()).count(),
            };
            content.matches(output.as_str()).count() > previous
        }) {
            pasted.push(path);
        }
        Ok(())
    })?;
    pasted.sort();
    pasted.dedup();
    Ok(pasted)
}

fn legacy_source(reference: &Path, relative: &Path, needed: bool) -> Result<String> {
    if !needed {
        return Ok(String::new());
    }
    match fs::read(reference.join(relative)) {
        Ok(bytes) => Ok(String::from_utf8(bytes).unwrap_or_default()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).context("reading frozen source for recorded-output comparison"),
    }
}

fn recorded_outputs(
    repository: &Path,
    recording: Option<&OracleRecording>,
) -> Result<BTreeSet<String>> {
    let mut outputs = BTreeSet::new();
    let root = StatePaths::new(repository).baseline.join("oracle");
    if let Some(recording) = recording {
        for target in &recording.targets {
            collect_recorded_outputs(
                &root.join(&target.id).join("project/rust/app-cases"),
                &mut outputs,
            )?;
        }
    }
    Ok(outputs)
}

fn collect_recorded_outputs(directory: &Path, outputs: &mut BTreeSet<String>) -> Result<()> {
    if !directory.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(directory).context("reading recorded cases")? {
        let path = entry.context("reading recorded case entry")?.path();
        if path.is_dir() {
            collect_recorded_outputs(&path, outputs)?;
        } else if matches!(
            path.extension().and_then(|extension| extension.to_str()),
            Some("stdout" | "stderr" | "out" | "body")
        ) {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("reading recorded output {}", path.display()))?;
            for value in std::iter::once(content.trim()).chain(content.lines().map(str::trim)) {
                if value.chars().count() >= 12 {
                    outputs.insert(value.to_owned());
                }
            }
        }
    }
    Ok(())
}

fn scan_sources(
    directory: &Path,
    root: &Path,
    visit: &mut impl FnMut(&Path, &str) -> Result<()>,
) -> Result<()> {
    let mut entries = fs::read_dir(directory)
        .with_context(|| format!("reading source directory {}", directory.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .context("listing source directory")?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type().context("checking source file type")?;
        if ignored(&path) {
            continue;
        }
        if kind.is_dir() {
            scan_sources(&path, root, visit)?;
        } else if kind.is_file() {
            let relative = path
                .strip_prefix(root)
                .context("making source path relative")?;
            if !is_test_path(relative) {
                let bytes =
                    fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
                if let Ok(content) = String::from_utf8(bytes) {
                    visit(relative, &content)?;
                }
            }
        }
    }
    Ok(())
}

fn ignored(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    matches!(
        name,
        ".git" | ".upgrade" | "target" | "node_modules" | ".venv" | "venv"
    ) || name == ".env"
        || name.starts_with(".env.")
        || crate::freeze::artifacts::yarn_install_artifact(path)
}
