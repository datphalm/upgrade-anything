//! Parse an `up` target such as `django@5`, `python@3.13` or `node@22`.

use std::collections::BTreeSet;

use anyhow::{Context, Result, ensure};

use crate::ecosystem::{self, EcosystemKind};
use crate::version::{VersionQuery, canonical_name};

pub(super) struct Selector {
    pub only: String,
    pub to: String,
    pub display: String,
    pub version: String,
    pub query: VersionQuery,
}

pub(super) fn resolve(repo: &std::path::Path, input: &str) -> Result<Selector> {
    let (name, version) = input
        .rsplit_once('@')
        .context("target must be <package>@<version>, for example django@5 or node@22")?;
    ensure!(
        !name.is_empty() && !version.is_empty(),
        "target name and version cannot be empty"
    );
    let inventory = ecosystem::detect(repo).context("detecting target package")?;
    let (query, only) = match name {
        "node" | "runtime:node" => runtime(&inventory, EcosystemKind::Node)?,
        "python" | "runtime:python" => runtime(&inventory, EcosystemKind::Python)?,
        _ => package(&inventory, name)?,
    };
    let to = format!("{only}@{version}");
    Ok(Selector {
        only,
        to,
        display: input.to_owned(),
        version: version.to_owned(),
        query,
    })
}

fn runtime(
    inventory: &crate::ecosystem::Inventory,
    ecosystem: EcosystemKind,
) -> Result<(VersionQuery, String)> {
    ensure!(
        inventory
            .ecosystems
            .iter()
            .any(|entry| entry.ecosystem == ecosystem && entry.runtime.is_some()),
        "{} runtime is not declared in this project",
        ecosystem_label(ecosystem)
    );
    let query = VersionQuery::runtime(ecosystem);
    let only = format!("runtime:{}", query.name);
    Ok((query, only))
}

fn package(
    inventory: &crate::ecosystem::Inventory,
    selector: &str,
) -> Result<(VersionQuery, String)> {
    let (requested_ecosystem, name) = selector
        .split_once(':')
        .map_or((None, selector), |(ecosystem, name)| {
            (Some(ecosystem), name)
        });
    let matches = inventory
        .ecosystems
        .iter()
        .filter(|entry| {
            requested_ecosystem.is_none_or(|name| ecosystem_label(entry.ecosystem) == name)
        })
        .flat_map(|entry| {
            entry
                .packages
                .iter()
                .filter(move |package| {
                    canonical_name(entry.ecosystem, &package.name)
                        == canonical_name(entry.ecosystem, name)
                })
                .map(move |package| VersionQuery::package(entry.ecosystem, &package.name))
        })
        .collect::<BTreeSet<_>>();
    ensure!(
        matches.len() == 1,
        "target package `{name}` matched {} ecosystems; check its manifest declaration or use python:<package> or node:<package>",
        matches.len()
    );
    let query = matches
        .into_iter()
        .next()
        .context("target package is not declared")?;
    let only = query.selector();
    Ok((query, only))
}

fn ecosystem_label(ecosystem: EcosystemKind) -> &'static str {
    match ecosystem {
        EcosystemKind::Python => "python",
        EcosystemKind::Node => "node",
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::resolve;

    #[test]
    fn resolves_scoped_node_packages_and_runtime_shorthands() {
        let repo = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join("package.json"),
            r#"{"dependencies":{"@scope/widget":"^1"},"engines":{"node":">=18"}}"#,
        )
        .unwrap();
        let scoped = resolve(repo.path(), "@scope/widget@2").unwrap();
        assert_eq!(scoped.only, "node:@scope/widget");
        assert_eq!(scoped.to, "node:@scope/widget@2");
        assert_eq!(scoped.query.name, "@scope/widget");
        let runtime = resolve(repo.path(), "node@22").unwrap();
        assert_eq!(runtime.only, "runtime:node");
        assert_eq!(runtime.to, "runtime:node@22");
        assert_eq!(runtime.query.kind, crate::version::SubjectKind::Runtime);
    }

    #[test]
    fn requires_ambiguous_packages_to_be_qualified() {
        let repo = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join("package.json"),
            r#"{"dependencies":{"shared":"^1"}}"#,
        )
        .unwrap();
        fs::write(repo.path().join("requirements.txt"), "shared>=1\n").unwrap();
        assert!(resolve(repo.path(), "shared@2").is_err());
        assert_eq!(
            resolve(repo.path(), "python:shared@2").unwrap().only,
            "python:shared"
        );
    }
}
