//! Python inventory: combines `pyproject.toml`, requirements files and legacy setup files.

pub(crate) mod legacy;
mod manifest;
mod requirement;
mod requirements;

pub(crate) use requirement::replace_version;

use std::path::Path;

use anyhow::Result;

use super::{Ecosystem, EcosystemInventory, EcosystemKind};

pub struct Python;

pub(crate) fn is_requirements_file(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("requirements") && name.ends_with(".txt")
}

impl Ecosystem for Python {
    fn detect(&self, repo: &Path) -> Result<Option<EcosystemInventory>> {
        let manifest = match manifest::detect(repo)? {
            Some(manifest) => Some(manifest),
            None => legacy::detect(repo)?,
        };
        let requirements = requirements::detect(repo)?;
        if manifest.is_none() && requirements.is_none() {
            return Ok(None);
        }
        let (mut packages, runtime) = manifest.unwrap_or_default();
        packages.extend(requirements.unwrap_or_default());
        Ok(Some(EcosystemInventory {
            ecosystem: EcosystemKind::Python,
            packages,
            runtime,
            lockfile: None,
        }))
    }
}
