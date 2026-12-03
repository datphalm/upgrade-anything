//! Node inventory from `package.json` (all dependency sections and `engines.node`) and the
//! lockfile kind that decides between npm, pnpm and Yarn.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::{
    Ecosystem, EcosystemInventory, EcosystemKind, Lockfile, LockfileKind, Package, Runtime,
    read_optional,
};

pub struct Node;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    #[serde(default)]
    dependencies: BTreeMap<String, String>,
    #[serde(default)]
    dev_dependencies: BTreeMap<String, String>,
    #[serde(default)]
    engines: Engines,
}

#[derive(Default, Deserialize)]
struct Engines {
    node: Option<String>,
}

impl Ecosystem for Node {
    fn detect(&self, repo: &Path) -> Result<Option<EcosystemInventory>> {
        let path = repo.join("package.json");
        let Some(contents) = read_optional(&path)? else {
            return Ok(None);
        };
        let manifest: Manifest = serde_json::from_str(&contents)
            .with_context(|| format!("parsing {}", path.display()))?;
        let mut packages = dependency_packages(manifest.dependencies, "dependencies");
        packages.extend(dependency_packages(
            manifest.dev_dependencies,
            "devDependencies",
        ));
        Ok(Some(EcosystemInventory {
            ecosystem: EcosystemKind::Node,
            packages,
            runtime: manifest.engines.node.map(|spec| Runtime {
                spec,
                manifest: "package.json".into(),
                field: "engines.node".to_owned(),
            }),
            lockfile: detect_lockfile(repo)?,
        }))
    }
}

fn dependency_packages(dependencies: BTreeMap<String, String>, section: &str) -> Vec<Package> {
    dependencies
        .into_iter()
        .map(|(name, spec)| Package {
            name,
            spec,
            manifest: "package.json".into(),
            section: section.to_owned(),
        })
        .collect()
}

fn detect_lockfile(repo: &Path) -> Result<Option<Lockfile>> {
    let mut found = Vec::new();
    for (name, kind) in [
        ("npm-shrinkwrap.json", LockfileKind::Npm),
        ("package-lock.json", LockfileKind::Npm),
        ("pnpm-lock.yaml", LockfileKind::Pnpm),
        ("yarn.lock", LockfileKind::Yarn),
    ] {
        match fs::metadata(repo.join(name)) {
            Ok(metadata) if metadata.is_file() => found.push(Lockfile {
                kind,
                path: name.into(),
            }),
            Ok(_) => anyhow::bail!("lockfile is not a file: {}", repo.join(name).display()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error).with_context(|| format!("reading lockfile {name}")),
        }
    }
    if found
        .iter()
        .any(|lock| Some(&lock.kind) != found.first().map(|first| &first.kind))
    {
        anyhow::bail!(
            "multiple Node lockfile kinds found; keep only the active package manager's lockfile"
        );
    }
    Ok(found.into_iter().next())
}
