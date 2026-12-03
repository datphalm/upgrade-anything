//! Choose what to plan: the subjects from the inventory, filtered by `--only` and `--to`.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, ensure};

use crate::ecosystem::Inventory;
use crate::version::{SubjectKind, VersionQuery, canonical_name, ecosystem_name};

pub(super) struct Subject {
    pub query: VersionQuery,
    pub specs: Vec<String>,
    pub installed_version: Option<String>,
}

pub(super) struct Selection {
    pub subjects: Vec<Subject>,
    pub target: Option<(VersionQuery, String)>,
    pub qualified_names: BTreeSet<String>,
}

pub(super) fn select(
    inventory: &Inventory,
    only: Option<&str>,
    to: Option<&str>,
) -> Result<Selection> {
    let mut subjects = subjects(inventory);
    let mut counts = BTreeMap::new();
    for subject in &subjects {
        *counts.entry(subject.query.name.clone()).or_insert(0) += 1;
    }
    let qualified_names = counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(name, _)| name)
        .collect();
    if let Some(only) = only {
        let selectors: Vec<_> = only.split(',').map(str::trim).collect();
        for selector in &selectors {
            ensure!(
                !selector.is_empty(),
                "--only contains an empty package name"
            );
            ensure!(
                subjects.iter().any(|s| matches(&s.query, selector)),
                "unknown --only selector: {selector}"
            );
        }
        subjects.retain(|subject| selectors.iter().any(|name| matches(&subject.query, name)));
    }
    let target = to
        .map(|target| target_query(&subjects, target))
        .transpose()?;
    Ok(Selection {
        subjects,
        target,
        qualified_names,
    })
}

fn subjects(inventory: &Inventory) -> Vec<Subject> {
    let mut subjects: BTreeMap<VersionQuery, Vec<String>> = BTreeMap::new();
    for ecosystem in &inventory.ecosystems {
        for package in &ecosystem.packages {
            subjects
                .entry(VersionQuery::package(ecosystem.ecosystem, &package.name))
                .or_default()
                .push(package.spec.clone());
        }
        if let Some(runtime) = &ecosystem.runtime {
            subjects
                .entry(VersionQuery::runtime(ecosystem.ecosystem))
                .or_default()
                .push(runtime.spec.clone());
        }
    }
    subjects
        .into_iter()
        .map(|(query, mut specs)| {
            specs.sort();
            specs.dedup();
            Subject {
                query,
                specs,
                installed_version: None,
            }
        })
        .collect()
}

fn target_query(subjects: &[Subject], target: &str) -> Result<(VersionQuery, String)> {
    let (name, version) = target
        .rsplit_once('@')
        .context("--to must be <package>@<version>")?;
    ensure!(
        !name.is_empty() && !version.is_empty(),
        "--to must be <package>@<version>"
    );
    let found: Vec<_> = subjects
        .iter()
        .filter(|s| matches(&s.query, name))
        .collect();
    ensure!(
        found.len() == 1,
        "--to target {name} must match exactly one selected package or runtime; use an ecosystem:name selector for packages"
    );
    Ok((found[0].query.clone(), version.to_owned()))
}

fn matches(query: &VersionQuery, selector: &str) -> bool {
    if let Some(name) = selector.strip_prefix("runtime:") {
        return query.kind == SubjectKind::Runtime && query.name == name;
    }
    let name = if let Some((ecosystem, name)) = selector.split_once(':') {
        if query.kind != SubjectKind::Package || ecosystem != ecosystem_name(query.ecosystem) {
            return false;
        }
        name
    } else {
        selector
    };
    canonical_name(query.ecosystem, name) == query.name
}
