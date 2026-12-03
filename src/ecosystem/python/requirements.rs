//! Requirements files: follows `-r`/`-c` includes inside the project, skips editable
//! installs of the project itself, and reports each pinned or ranged package.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use super::requirement::parse;
use crate::ecosystem::Package;

pub(super) fn detect(repo: &Path) -> Result<Option<Vec<Package>>> {
    let mut paths = Vec::new();
    for entry in
        fs::read_dir(repo).with_context(|| format!("listing requirements in {}", repo.display()))?
    {
        let entry = entry.context("reading repository directory entry")?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if super::is_requirements_file(&name) {
            paths.push(entry.path());
        }
    }
    if paths.is_empty() {
        return Ok(None);
    }
    paths.sort();
    let root = fs::canonicalize(repo).context("resolving requirements repository directory")?;
    let mut packages = Vec::new();
    let mut visited = BTreeSet::new();
    for path in paths {
        read_requirements(&root, &path, "requirements", &mut visited, &mut packages)?;
    }
    Ok(Some(packages))
}

fn read_requirements(
    root: &Path,
    path: &Path,
    section: &str,
    visited: &mut BTreeSet<(PathBuf, String)>,
    packages: &mut Vec<Package>,
) -> Result<()> {
    let path = resolve_requirements(root, path)?;
    if !visited.insert((path.clone(), section.to_owned())) {
        return Ok(());
    }
    let contents = fs::read_to_string(&path)
        .with_context(|| format!("reading requirements file {}", path.display()))?;
    let manifest = path
        .strip_prefix(root)
        .context("locating requirements file in repository")?;
    let mut pending = String::new();
    for (index, line) in contents.lines().enumerate() {
        let line = strip_comment(line).trim();
        let continued = line.strip_suffix('\\');
        pending.push_str(continued.unwrap_or(line).trim());
        if continued.is_some() {
            pending.push(' ');
            continue;
        }
        read_line(root, manifest, &pending, section, visited, packages)
            .with_context(|| format!("reading {} line {}", manifest.display(), index + 1))?;
        pending.clear();
    }
    ensure!(
        pending.is_empty(),
        "unfinished continuation in {}",
        manifest.display()
    );
    Ok(())
}

fn resolve_requirements(root: &Path, path: &Path) -> Result<PathBuf> {
    let path = fs::canonicalize(path)
        .with_context(|| format!("resolving requirements file {}", path.display()))?;
    ensure!(
        path.starts_with(root),
        "requirements include escapes repository: {}",
        path.display()
    );
    Ok(path)
}

fn read_line(
    root: &Path,
    manifest: &Path,
    line: &str,
    section: &str,
    visited: &mut BTreeSet<(PathBuf, String)>,
    packages: &mut Vec<Package>,
) -> Result<()> {
    if line.is_empty() {
        return Ok(());
    }
    for (short, long, included_section) in [
        ("-r", "--requirement", section),
        ("-c", "--constraint", "constraints"),
    ] {
        if let Some(include) = include_path(line, short, long) {
            ensure!(!include.is_empty(), "missing requirements include path");
            let parent = manifest
                .parent()
                .context("requirements file has no parent")?;
            return read_requirements(
                root,
                &root.join(parent).join(include),
                included_section,
                visited,
                packages,
            );
        }
    }
    if is_self_editable_install(line) || is_installer_option(line) {
        return Ok(());
    }
    packages.push(requirement_package(manifest, line, section)?);
    Ok(())
}

fn is_self_editable_install(line: &str) -> bool {
    let target = editable_target(line)
        .unwrap_or("")
        .trim()
        .trim_matches(['\'', '"']);
    if target == "." {
        return true;
    }
    let Some(extras) = target
        .strip_prefix(".[")
        .and_then(|value| value.strip_suffix(']'))
    else {
        return false;
    };
    extras.split(',').all(|extra| {
        let extra = extra.trim();
        !extra.is_empty()
            && extra.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
            })
    })
}

fn editable_target(line: &str) -> Option<&str> {
    if let Some(target) = line.strip_prefix("--editable=") {
        return Some(target);
    }
    for option in ["-e", "--editable"] {
        if let Some(target) = line.strip_prefix(option)
            && target.starts_with([' ', '\t'])
        {
            return Some(target.trim());
        }
    }
    None
}

fn requirement_package(manifest: &Path, line: &str, section: &str) -> Result<Package> {
    let (name, spec) = parse(line)?;
    Ok(Package {
        name,
        spec,
        manifest: manifest.to_owned(),
        section: section.to_owned(),
    })
}

fn include_path<'a>(line: &'a str, short: &str, long: &str) -> Option<&'a str> {
    if let Some(path) = line.strip_prefix(long) {
        if path.is_empty() || path.starts_with(['=', ' ', '\t']) {
            return Some(
                path.trim_start_matches('=')
                    .trim()
                    .trim_matches(['\'', '"']),
            );
        }
        return None;
    }
    line.strip_prefix(short)
        .map(|path| path.trim().trim_matches(['\'', '"']))
}

fn is_installer_option(line: &str) -> bool {
    let option = line.split(['=', ' ', '\t']).next().unwrap_or("");
    matches!(
        option,
        "--index-url"
            | "--extra-index-url"
            | "--no-index"
            | "--find-links"
            | "--trusted-host"
            | "--pre"
            | "--prefer-binary"
            | "--only-binary"
            | "--no-binary"
            | "--require-hashes"
            | "--use-feature"
            | "-i"
            | "-f"
    )
}

fn strip_comment(line: &str) -> &str {
    let mut previous_was_space = true;
    for (index, character) in line.char_indices() {
        if character == '#' && previous_was_space {
            return &line[..index];
        }
        previous_was_space = character.is_whitespace();
    }
    line
}
