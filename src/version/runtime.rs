//! Runtime catalogs: Node releases with their LTS status, and Python 3 minor releases.

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    SubjectKind, VersionCatalog, VersionQuery, VersionSource, number::Number, registry::fetch,
};
use crate::ecosystem::EcosystemKind;

pub(super) struct RuntimeSource {
    agent: ureq::Agent,
}

impl RuntimeSource {
    pub fn new(agent: ureq::Agent) -> Self {
        Self { agent }
    }
}

impl VersionSource for RuntimeSource {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog> {
        ensure!(
            query.kind == SubjectKind::Runtime,
            "runtime source requires a runtime query"
        );
        parse(query, &fetch(&self.agent, url(query.ecosystem))?)
            .with_context(|| format!("parsing {} release index", query.name))
    }
}

#[derive(Deserialize)]
struct NodeRelease {
    version: String,
    lts: serde_json::Value,
}

pub(super) fn url(ecosystem: EcosystemKind) -> &'static str {
    match ecosystem {
        EcosystemKind::Node => "https://nodejs.org/dist/index.json",
        EcosystemKind::Python => "https://www.python.org/doc/versions/",
    }
}

pub(super) fn parse(query: &VersionQuery, body: &str) -> Result<VersionCatalog> {
    match query.ecosystem {
        EcosystemKind::Node => node(query, body),
        EcosystemKind::Python => python(query, body),
    }
}

fn node(query: &VersionQuery, body: &str) -> Result<VersionCatalog> {
    let releases: Vec<NodeRelease> = serde_json::from_str(body)?;
    let mut catalog = VersionCatalog::new(query.clone());
    for release in releases {
        if let Some(version) = Number::parse(query.ecosystem, &release.version) {
            if release.lts.as_str().is_some_and(|name| !name.is_empty()) {
                catalog.lts_majors.push(version.group(false).1);
            }
            catalog.versions.push(version.text());
        }
    }
    ensure!(
        !catalog.versions.is_empty(),
        "Node release index has no stable versions"
    );
    Ok(catalog)
}

fn python(query: &VersionQuery, body: &str) -> Result<VersionCatalog> {
    let mut catalog = VersionCatalog::new(query.clone());
    for suffix in body.split("https://docs.python.org/release/").skip(1) {
        let Some((text, _)) = suffix.split_once('/') else {
            continue;
        };
        if let Some(version) = Number::parse(query.ecosystem, text)
            && version.group(true).1 == 3
        {
            catalog.versions.push(version.text());
        }
    }
    ensure!(
        !catalog.versions.is_empty(),
        "Python documentation index has no stable Python 3 versions"
    );
    Ok(catalog)
}
