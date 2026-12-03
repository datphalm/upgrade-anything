//! Check the manifests still request the target version and do not point the package at a
//! local path or Git source.

use std::path::Path;

use anyhow::{Context, Result};

use super::finding;
use crate::ecosystem::{self, EcosystemKind, Inventory};
use crate::gate::AntiCheatFinding;
use crate::plan::Rung;
use crate::plan::constraint::Constraint;
use crate::version::{SubjectKind, canonical_name, number::Number};

pub(super) fn check(
    repository: &Path,
    target: &Path,
    rung: &Rung,
) -> Result<Vec<AntiCheatFinding>> {
    let before = ecosystem::detect(repository)?;
    let after = ecosystem::detect(target)?;
    let original = specs(&before, rung);
    let current = specs(&after, rung);
    let reverted = current == original;
    if current.is_empty() {
        return Ok(vec![finding(
            "rung-version-reverted",
            Vec::new(),
            vec![format!("{} was removed from the manifests", rung.id)],
        )]);
    }
    let version =
        Number::parse(rung.query.ecosystem, &rung.to).context("invalid rung target version")?;
    let mut findings = Vec::new();
    for (path, spec) in current {
        let rule = if local_source(&spec) {
            Some("rung-package-bypassed")
        } else if !Constraint::parse(rung.query.ecosystem, &spec)?.contains(&version) || reverted {
            Some("rung-version-reverted")
        } else {
            None
        };
        if let Some(rule) = rule {
            findings.push(finding(
                rule,
                vec![path],
                vec![format!("{} requires {}, found {spec}", rung.id, rung.to)],
            ));
        }
    }
    Ok(findings)
}

fn specs(inventory: &Inventory, rung: &Rung) -> Vec<(String, String)> {
    let mut specs = Vec::new();
    for ecosystem in &inventory.ecosystems {
        if ecosystem.ecosystem != rung.query.ecosystem {
            continue;
        }
        match rung.query.kind {
            SubjectKind::Runtime => {
                if let Some(runtime) = &ecosystem.runtime {
                    specs.push((
                        runtime.manifest.to_string_lossy().into_owned(),
                        runtime.spec.clone(),
                    ));
                }
            }
            SubjectKind::Package => {
                for package in &ecosystem.packages {
                    if canonical_name(ecosystem.ecosystem, &package.name) == rung.query.name {
                        specs.push((
                            package.manifest.to_string_lossy().into_owned(),
                            package.spec.clone(),
                        ));
                    }
                }
            }
        }
    }
    specs.sort();
    specs
}

fn local_source(spec: &str) -> bool {
    let spec = spec.trim_start();
    ["file:", "link:", "workspace:", "npm:", "git+", "@", "{"]
        .iter()
        .any(|prefix| spec.starts_with(prefix))
        || (spec.starts_with('[')
            && spec
                .split_once(']')
                .is_some_and(|(_, tail)| tail.trim_start().starts_with('@')))
}

pub(super) fn module_name(rung: &Rung) -> String {
    match rung.query.ecosystem {
        EcosystemKind::Python => rung.query.name.replace(['-', '.'], "_"),
        EcosystemKind::Node => rung.query.name.clone(),
    }
}
