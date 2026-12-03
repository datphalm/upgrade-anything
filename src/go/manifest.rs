//! Bump the upgraded package or runtime in the worktree's manifest files, refusing paths that
//! escape the worktree.

use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, ensure};
use toml_edit::{ImDocument, Item, Value as TomlValue};

mod json;

use super::find_ecosystem;
use crate::ecosystem::replace_python_requirement;
use crate::ecosystem::{EcosystemKind, Package};
use crate::plan::{Plan, Rung};
use crate::state::Canonical;
use crate::version::{SubjectKind, canonical_name};

pub(super) fn bump_manifest(repo: &Path, plan: &Plan, rung: &Rung) -> Result<()> {
    match rung.query.kind {
        SubjectKind::Runtime => bump_runtime(repo, plan, rung),
        SubjectKind::Package => bump_package(repo, plan, rung),
    }
}

fn bump_runtime(repo: &Path, plan: &Plan, rung: &Rung) -> Result<()> {
    let ecosystem = find_ecosystem(&plan.inventory.ecosystems, rung.query.ecosystem)?;
    let runtime = ecosystem
        .runtime
        .as_ref()
        .context("runtime rung has no detected runtime")?;
    let manifest = safe_manifest(repo, &runtime.manifest)?;
    match rung.query.ecosystem {
        EcosystemKind::Node => bump_node_runtime(&manifest, &runtime.field, &rung.to),
        EcosystemKind::Python => bump_python_runtime(&manifest, &runtime.field, &rung.to),
    }
}

fn bump_node_runtime(manifest: &Path, runtime_field: &str, version: &str) -> Result<()> {
    let field = runtime_field.split('.').next_back().unwrap_or("node");
    json::replace_string(manifest, "engines", field, version)
}

fn bump_python_runtime(manifest: &Path, runtime_field: &str, version: &str) -> Result<()> {
    if runtime_field == "python_requires" {
        return crate::ecosystem::legacy::bump(manifest, None, version);
    }
    let content = fs::read_to_string(manifest)
        .with_context(|| format!("reading runtime manifest {}", manifest.display()))?;
    let document = ImDocument::parse(content.clone())
        .with_context(|| format!("parsing runtime manifest {}", manifest.display()))?;
    let value = python_runtime_value(&document, runtime_field)
        .context("Python runtime field is not editable")?;
    write_toml_value(manifest, &content, value, format!("=={version}"))
}

fn python_runtime_value<'a>(
    document: &'a ImDocument<String>,
    runtime_field: &str,
) -> Option<&'a TomlValue> {
    match runtime_field {
        "project.requires-python" => document.get("project")?.get("requires-python")?.as_value(),
        "tool.poetry.dependencies.python" => document
            .get("tool")?
            .get("poetry")?
            .get("dependencies")?
            .get("python")?
            .as_value(),
        _ => None,
    }
}

fn bump_package(repo: &Path, plan: &Plan, rung: &Rung) -> Result<()> {
    let ecosystem = find_ecosystem(&plan.inventory.ecosystems, rung.query.ecosystem)?;
    let package = ecosystem
        .packages
        .iter()
        .find(|package| canonical_name(rung.query.ecosystem, &package.name) == rung.query.name)
        .context("package rung has no matching detected manifest entry")?;
    let manifest = safe_manifest(repo, &package.manifest)?;
    match rung.query.ecosystem {
        EcosystemKind::Node => bump_node_package(&manifest, package, &rung.to),
        EcosystemKind::Python => bump_python_packages(repo, &ecosystem.packages, rung),
    }
}

fn bump_python_packages(repo: &Path, packages: &[Package], rung: &Rung) -> Result<()> {
    let matches = packages
        .iter()
        .filter(|package| canonical_name(EcosystemKind::Python, &package.name) == rung.query.name)
        .collect::<Vec<_>>();
    ensure!(
        !matches.is_empty(),
        "package rung has no matching detected manifest entry"
    );
    for package in matches {
        let manifest = safe_manifest(repo, &package.manifest)?;
        bump_python_package(&manifest, package, &rung.query.name, &rung.to)?;
    }
    Ok(())
}

fn bump_node_package(manifest: &Path, package: &Package, version: &str) -> Result<()> {
    let section = if package.section == "devDependencies" {
        "devDependencies"
    } else {
        "dependencies"
    };
    json::replace_string(manifest, section, &package.name, version)
}

fn bump_python_package(
    manifest: &Path,
    package: &Package,
    canonical: &str,
    version: &str,
) -> Result<()> {
    if package.section == "install_requires" {
        return crate::ecosystem::legacy::bump(manifest, Some(canonical), version);
    }
    let content = fs::read_to_string(manifest)
        .with_context(|| format!("reading Python manifest {}", manifest.display()))?;
    if manifest
        .file_name()
        .is_some_and(|name| name == "pyproject.toml")
    {
        return bump_pyproject_manifest(manifest, &content, package, canonical, version);
    }
    bump_requirements_manifest(manifest, package, canonical, version, &content)
}

fn bump_pyproject_manifest(
    manifest: &Path,
    content: &str,
    package: &Package,
    canonical: &str,
    version: &str,
) -> Result<()> {
    let document = ImDocument::parse(content.to_owned())
        .with_context(|| format!("parsing Python manifest {}", manifest.display()))?;
    let value = if package.section == "project.dependencies" {
        project_dependency(&document, canonical)?
    } else {
        poetry_dependency(&document, canonical)?
    };
    let declaration = value
        .as_str()
        .context("Python dependency spec is not a string")?;
    let replacement = if package.section == "project.dependencies" {
        replace_python_requirement(declaration, version)
    } else {
        format!("=={version}")
    };
    write_toml_value(manifest, content, value, replacement)
}

fn bump_requirements_manifest(
    manifest: &Path,
    package: &Package,
    canonical: &str,
    version: &str,
    content: &str,
) -> Result<()> {
    let mut changed = false;
    let mut output = String::new();
    for line in content.lines() {
        let replacement = replace_requirement_line(line, canonical, version);
        changed |= replacement != line;
        output.push_str(&replacement);
        output.push('\n');
    }
    ensure!(
        changed,
        "could not find {} in {}",
        package.name,
        manifest.display()
    );
    fs::write(manifest, output).with_context(|| format!("writing {}", manifest.display()))
}

fn project_dependency<'a>(
    document: &'a ImDocument<String>,
    canonical: &str,
) -> Result<&'a TomlValue> {
    let dependencies = document
        .get("project")
        .and_then(|project| project.get("dependencies"))
        .and_then(Item::as_array)
        .context("pyproject.toml has no project dependencies")?;
    dependencies
        .iter()
        .find(|declaration| {
            declaration
                .as_str()
                .and_then(python_requirement_name)
                .is_some_and(|name| name == canonical)
        })
        .with_context(|| format!("could not find {canonical} in project dependencies"))
}

fn poetry_dependency<'a>(
    document: &'a ImDocument<String>,
    canonical: &str,
) -> Result<&'a TomlValue> {
    let dependency = document
        .get("tool")
        .and_then(|tool| tool.get("poetry"))
        .and_then(|poetry| poetry.get("dependencies"))
        .and_then(Item::as_table_like)
        .and_then(|dependencies| {
            dependencies
                .iter()
                .find(|(name, _)| canonical_name(EcosystemKind::Python, name) == canonical)
                .map(|(_, value)| value)
        })
        .context("could not find dependency in Poetry declarations")?;
    if dependency.is_str() {
        return dependency
            .as_value()
            .context("Poetry dependency is not a value");
    }
    dependency
        .get("version")
        .and_then(Item::as_value)
        .context("unsupported Poetry dependency declaration")
}

fn replace_requirement_line(line: &str, canonical: &str, version: &str) -> String {
    let leading = line.len() - line.trim_start().len();
    let (declaration, comment) = line[leading..]
        .split_once('#')
        .map_or((line[leading..].trim_end(), ""), |(left, right)| {
            (left.trim_end(), right)
        });
    if python_requirement_name(declaration).as_deref() != Some(canonical) {
        return line.to_owned();
    }
    let updated = replace_python_requirement(declaration, version);
    let suffix = if comment.is_empty() {
        String::new()
    } else {
        format!(" #{comment}")
    };
    format!("{}{}{}", &line[..leading], updated, suffix)
}

fn python_requirement_name(declaration: &str) -> Option<String> {
    let declaration = declaration.trim_start();
    let end = declaration
        .find(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '-' | '_' | '.')
        })
        .unwrap_or(declaration.len());
    let name = &declaration[..end];
    (!name.is_empty()).then(|| canonical_name(EcosystemKind::Python, name))
}

fn safe_manifest(repo: &Path, relative: &Path) -> Result<PathBuf> {
    ensure!(relative.is_relative(), "manifest path must be relative");
    ensure!(
        relative
            .components()
            .all(|component| matches!(component, Component::Normal(_))),
        "manifest path contains an unsafe component"
    );
    let path = repo.join(relative);
    let canonical = path
        .canonical()
        .with_context(|| format!("resolving manifest {}", path.display()))?;
    // Compare canonical forms: temp and checkout paths are often symlinked (/var on macOS)
    // or spelled differently (8.3 names on Windows).
    let root = repo
        .canonical()
        .with_context(|| format!("resolving worktree {}", repo.display()))?;
    ensure!(
        canonical.starts_with(&root),
        "manifest path escapes the worktree"
    );
    Ok(canonical)
}

fn write_toml_value(
    path: &Path,
    content: &str,
    value: &TomlValue,
    replacement: String,
) -> Result<()> {
    let span = value
        .span()
        .context("Python manifest value has no source location")?;
    let mut output = content.to_owned();
    output.replace_range(span, &TomlValue::from(replacement).to_string());
    fs::write(path, output).with_context(|| format!("writing manifest {}", path.display()))
}

#[cfg(test)]
mod tests;
