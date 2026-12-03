//! `pyproject.toml` inventory: PEP 621 `[project]` dependencies and `requires-python`, plus
//! Poetry's `[tool.poetry.dependencies]`.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::requirement::parse;
use crate::ecosystem::{Package, Runtime, read_optional};

#[derive(Default, Deserialize)]
struct Manifest {
    project: Option<Project>,
    #[serde(default)]
    tool: Tool,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Project {
    requires_python: Option<String>,
    #[serde(default)]
    dependencies: Vec<String>,
}

#[derive(Default, Deserialize)]
struct Tool {
    poetry: Option<Poetry>,
}

#[derive(Default, Deserialize)]
struct Poetry {
    #[serde(default)]
    dependencies: BTreeMap<String, PoetrySpec>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PoetrySpec {
    Version(String),
    Detailed(toml::Table),
    /// Multiple constraints, one table per Python version or platform.
    Multiple(Vec<toml::Value>),
}

impl PoetrySpec {
    fn current_spec(self) -> Result<String> {
        match self {
            Self::Version(spec) => Ok(spec),
            Self::Detailed(table) => match table.get("version") {
                Some(toml::Value::String(spec)) => Ok(spec.clone()),
                Some(_) => anyhow::bail!("Poetry dependency version must be a string"),
                None => Ok(toml::Value::Table(table).to_string()),
            },
            Self::Multiple(constraints) => Ok(toml::Value::Array(constraints).to_string()),
        }
    }
}

pub(super) fn detect(repo: &Path) -> Result<Option<(Vec<Package>, Option<Runtime>)>> {
    let path = repo.join("pyproject.toml");
    let Some(contents) = read_optional(&path)? else {
        return Ok(None);
    };
    let manifest: Manifest =
        toml::from_str(&contents).with_context(|| format!("parsing {}", path.display()))?;
    if manifest.project.is_none() && manifest.tool.poetry.is_none() {
        return Ok(None);
    }
    let (mut packages, runtime) = project_inventory(manifest.project)
        .with_context(|| format!("reading project dependencies in {}", path.display()))?;
    let Some(poetry) = manifest.tool.poetry else {
        return Ok(Some((packages, runtime)));
    };
    let (poetry_packages, poetry_runtime) = poetry_inventory(poetry)
        .with_context(|| format!("reading Poetry dependencies in {}", path.display()))?;
    packages.extend(poetry_packages);
    Ok(Some((packages, runtime.or(poetry_runtime))))
}

fn project_inventory(project: Option<Project>) -> Result<(Vec<Package>, Option<Runtime>)> {
    let Some(project) = project else {
        return Ok((Vec::new(), None));
    };
    let packages = project
        .dependencies
        .iter()
        .map(|dependency| {
            let (name, spec) = parse(dependency)?;
            Ok(Package {
                name,
                spec,
                manifest: "pyproject.toml".into(),
                section: "project.dependencies".to_owned(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((
        packages,
        project
            .requires_python
            .map(|spec| runtime(spec, "project.requires-python")),
    ))
}

fn poetry_inventory(poetry: Poetry) -> Result<(Vec<Package>, Option<Runtime>)> {
    let mut packages = Vec::new();
    let mut python = None;
    for (name, declaration) in poetry.dependencies {
        let spec = declaration
            .current_spec()
            .with_context(|| format!("reading Poetry dependency {name}"))?;
        if name == "python" {
            python = Some(runtime(spec, "tool.poetry.dependencies.python"));
        } else {
            packages.push(Package {
                name,
                spec,
                manifest: "pyproject.toml".into(),
                section: "tool.poetry.dependencies".to_owned(),
            });
        }
    }
    Ok((packages, python))
}

fn runtime(spec: String, field: &str) -> Runtime {
    Runtime {
        spec,
        manifest: "pyproject.toml".into(),
        field: field.to_owned(),
    }
}
