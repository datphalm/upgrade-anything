//! Evidence of a real API migration: old-to-new name pairs from the upgraded source code and
//! from migration notes that existed before the agent ran.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::{api, diff, imports};
use crate::gate::DiffExcerpt;

#[derive(Default)]
pub(super) struct Evidence {
    pub pairs: BTreeSet<(String, String)>,
    pub import_pairs: BTreeSet<(String, String)>,
}

pub(super) fn evidence(repository: &Path, reference: &Path, target: &Path) -> Result<Evidence> {
    let mut evidence = source_evidence(reference, target)?;
    // Only notes that existed before the agent ran count: an agent could write a
    // MIGRATION.md in its worktree that "explains" any test rewrite.
    evidence.pairs.extend(note_pairs(repository)?);
    Ok(evidence)
}

fn source_evidence(repository: &Path, target: &Path) -> Result<Evidence> {
    let mut before = BTreeSet::new();
    let mut after = BTreeSet::new();
    collect_files(repository, repository, &mut before, false)?;
    collect_files(target, target, &mut after, false)?;
    let mut evidence = Evidence::default();
    for relative in before.intersection(&after) {
        let old = fs::read(repository.join(relative))
            .with_context(|| format!("reading source file {}", relative.display()))?;
        let new = fs::read(target.join(relative))
            .with_context(|| format!("reading upgraded source file {}", relative.display()))?;
        if old != new {
            let path = relative.to_string_lossy();
            let excerpts = diff::compare(repository, target, &path)?;
            evidence.pairs.extend(api::replacements_in(&excerpts));
            let old_text = String::from_utf8_lossy(&old);
            let new_text = String::from_utf8_lossy(&new);
            evidence.import_pairs.extend(imports::changes_for_text(
                &old_text,
                &new_text,
                &changed_lines(&excerpts),
            ));
        }
    }
    Ok(evidence)
}

fn changed_lines(excerpts: &[DiffExcerpt]) -> Vec<String> {
    excerpts
        .iter()
        .flat_map(|excerpt| excerpt.after.iter().cloned())
        .collect()
}

fn note_pairs(repository: &Path) -> Result<BTreeSet<(String, String)>> {
    let mut files = BTreeSet::new();
    collect_files(repository, repository, &mut files, true)?;
    let mut pairs = BTreeSet::new();
    for relative in files {
        let path = repository.join(&relative);
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("reading migration notes {}", path.display()))?;
        for line in contents.lines() {
            pairs.extend(note_line_pairs(line));
        }
    }
    Ok(pairs)
}

fn collect_files(
    root: &Path,
    directory: &Path,
    found: &mut BTreeSet<PathBuf>,
    notes: bool,
) -> Result<()> {
    let entries = fs::read_dir(directory)
        .with_context(|| format!("reading migration directory {}", directory.display()))?;
    for entry in entries {
        let entry = entry.with_context(|| format!("reading entry in {}", directory.display()))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if entry
            .file_type()
            .with_context(|| format!("checking {}", path.display()))?
            .is_dir()
        {
            if should_descend(&name) {
                collect_files(root, &path, found, notes)?;
            }
        } else if entry
            .file_type()
            .with_context(|| format!("checking {}", path.display()))?
            .is_file()
            && is_relevant_file(&name, notes)
        {
            let relative = path
                .strip_prefix(root)
                .with_context(|| format!("making {} repository-relative", path.display()))?;
            found.insert(relative.to_path_buf());
        }
    }
    Ok(())
}

fn should_descend(name: &str) -> bool {
    !matches!(
        name,
        ".git"
            | "node_modules"
            | ".venv"
            | "venv"
            | "target"
            | "__pycache__"
            | "test"
            | "tests"
            | "__tests__"
            | "spec"
            | "specs"
            | ".upgrade"
            | ".pytest_cache"
            | "build"
            | "dist"
    )
}

fn is_relevant_file(name: &str, notes: bool) -> bool {
    let lower = name.to_ascii_lowercase();
    if notes {
        let note = [
            "migration",
            "changelog",
            "changes",
            "history",
            "release-notes",
        ]
        .iter()
        .any(|keyword| lower.contains(keyword));
        return note
            && [".md", ".rst", ".txt"]
                .iter()
                .any(|suffix| lower.ends_with(suffix));
    }
    let source = [".py", ".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx"]
        .iter()
        .any(|suffix| lower.ends_with(suffix));
    source && !crate::freeze::inventory::is_test_file(name)
}

fn note_line_pairs(line: &str) -> BTreeSet<(String, String)> {
    let Some((before, after)) = note_direction(line) else {
        return BTreeSet::new();
    };
    let old = note_identifier(before);
    let new = note_identifier(after);
    old.zip(new).into_iter().collect()
}

fn note_direction(line: &str) -> Option<(&str, &str)> {
    for arrow in ["->", "=>"] {
        if let Some((before, after)) = line.split_once(arrow) {
            return Some((before, after));
        }
    }
    if let Some((new, old)) = line.split_once(" instead of ") {
        return Some((old, new));
    }
    if let Some((old, new)) = line.split_once(" to ") {
        return Some((old, new));
    }
    if let Some((new, old)) = line.split_once(" replaces ") {
        return Some((old, new));
    }
    None
}

fn note_identifier(text: &str) -> Option<String> {
    let identifiers: Vec<_> = text
        .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .filter(|token| !token.is_empty())
        .filter(|token| {
            !matches!(
                token.to_ascii_lowercase().as_str(),
                "use" | "replace" | "replaces" | "with"
            )
        })
        .collect();
    (identifiers.len() == 1).then(|| identifiers[0].to_owned())
}
