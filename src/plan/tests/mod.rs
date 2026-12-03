mod constraints;
mod ladders;
mod selection;

use std::collections::BTreeMap;

use anyhow::{Context, Result};

use super::*;
use crate::ecosystem::{EcosystemInventory, EcosystemKind, Package, Runtime};

#[derive(Default)]
struct FakeSource {
    catalogs: BTreeMap<VersionQuery, VersionCatalog>,
    calls: Vec<VersionQuery>,
}

impl VersionSource for FakeSource {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog> {
        self.calls.push(query.clone());
        self.catalogs
            .get(query)
            .cloned()
            .context("fake source has no such package")
    }
}

impl FakeSource {
    fn add(&mut self, query: VersionQuery, versions: &[&str], dependencies: &[&str]) {
        let mut catalog = VersionCatalog::new(query.clone());
        catalog.versions = versions.iter().map(|s| (*s).to_owned()).collect();
        catalog.dependencies = dependencies.iter().map(|s| (*s).to_owned()).collect();
        catalog.release_notes_url = Some(format!("https://example.org/{}/changes", query.name));
        self.catalogs.insert(query, catalog);
    }
}

fn project(
    kind: EcosystemKind,
    packages: &[(&str, &str)],
    runtime: Option<&str>,
) -> EcosystemInventory {
    EcosystemInventory {
        ecosystem: kind,
        packages: packages
            .iter()
            .map(|(name, spec)| Package {
                name: (*name).into(),
                spec: (*spec).into(),
                manifest: "manifest".into(),
                section: "dependencies".into(),
            })
            .collect(),
        runtime: runtime.map(|spec| Runtime {
            spec: spec.into(),
            manifest: "manifest".into(),
            field: "runtime".into(),
        }),
        lockfile: None,
    }
}

fn inventory(projects: Vec<EcosystemInventory>) -> Inventory {
    Inventory {
        schema: "upgrade-anything/inventory@1".into(),
        ecosystems: projects,
    }
}

fn node_inventory(packages: &[(&str, &str)]) -> Inventory {
    inventory(vec![project(EcosystemKind::Node, packages, None)])
}

fn node_query(name: &str) -> VersionQuery {
    VersionQuery::package(EcosystemKind::Node, name)
}

fn ids(plan: &Plan) -> Vec<&str> {
    plan.rungs.iter().map(|rung| rung.id.as_str()).collect()
}
