//! Dependency inventory: which ecosystems a project uses, the packages each manifest declares,
//! and the runtime constraint (`requires-python`, `engines.node`) when there is one.

mod node;
mod python;

pub(crate) use python::is_requirements_file;
pub(crate) use python::legacy;
pub(crate) use python::replace_version as replace_python_requirement;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

pub trait Ecosystem {
    fn detect(&self, repo: &Path) -> Result<Option<EcosystemInventory>>;
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Inventory {
    pub schema: String,
    pub ecosystems: Vec<EcosystemInventory>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct EcosystemInventory {
    pub ecosystem: EcosystemKind,
    pub packages: Vec<Package>,
    pub runtime: Option<Runtime>,
    pub lockfile: Option<Lockfile>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EcosystemKind {
    Node,
    Python,
}

#[derive(Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Package {
    pub name: String,
    pub spec: String,
    pub manifest: PathBuf,
    pub section: String,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Runtime {
    pub spec: String,
    pub manifest: PathBuf,
    pub field: String,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct Lockfile {
    pub kind: LockfileKind,
    pub path: PathBuf,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LockfileKind {
    Npm,
    Pnpm,
    Yarn,
}

pub fn detect(repo: &Path) -> Result<Inventory> {
    let metadata = fs::metadata(repo)
        .with_context(|| format!("reading repository directory {}", repo.display()))?;
    ensure!(
        metadata.is_dir(),
        "repository is not a directory: {}",
        repo.display()
    );
    let mut ecosystems = Vec::new();
    for detector in [&node::Node as &dyn Ecosystem, &python::Python] {
        if let Some(mut inventory) = detector.detect(repo)? {
            inventory.packages.sort();
            inventory.packages.dedup();
            ecosystems.push(inventory);
        }
    }
    ecosystems.sort_by_key(|inventory| inventory.ecosystem);
    Ok(Inventory {
        schema: "upgrade-anything/inventory@1".to_owned(),
        ecosystems,
    })
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}

#[cfg(test)]
mod tests;
