//! PyPI catalogs: versions, yanked releases and dependency names from the JSON API.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    SubjectKind, VersionCatalog, VersionQuery, VersionSource, encode_segment, number::Number,
    registry::fetch,
};
use crate::ecosystem::EcosystemKind;

pub struct PypiSource {
    agent: ureq::Agent,
}

impl PypiSource {
    pub fn new(agent: ureq::Agent) -> Self {
        Self { agent }
    }
}

impl VersionSource for PypiSource {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog> {
        ensure!(
            query.ecosystem == EcosystemKind::Python && query.kind == SubjectKind::Package,
            "PyPI source requires a Python package query"
        );
        let url = url(&query.name);
        parse(query, &fetch(&self.agent, &url)?)
            .with_context(|| format!("parsing PyPI metadata for {}", query.name))
    }
}

#[derive(Deserialize)]
struct Response {
    info: Info,
    releases: BTreeMap<String, Vec<Artifact>>,
}

#[derive(Deserialize)]
struct Info {
    requires_dist: Option<Vec<String>>,
    project_urls: Option<BTreeMap<String, String>>,
}

#[derive(Deserialize)]
struct Artifact {
    #[serde(default)]
    yanked: bool,
}

pub(super) fn url(name: &str) -> String {
    format!("https://pypi.org/pypi/{}/json", encode_segment(name))
}

pub(super) fn parse(query: &VersionQuery, body: &str) -> Result<VersionCatalog> {
    let response: Response = serde_json::from_str(body)?;
    let mut catalog = VersionCatalog::new(query.clone());
    catalog.versions = response
        .releases
        .into_iter()
        .filter(|(version, files)| {
            Number::parse(query.ecosystem, version).is_some()
                && files.iter().any(|file| !file.yanked)
        })
        .map(|(version, _)| version)
        .collect();
    catalog.dependencies = response
        .info
        .requires_dist
        .unwrap_or_default()
        .iter()
        .filter_map(|requirement| dependency_name(requirement))
        .collect();
    catalog.release_notes_url = response
        .info
        .project_urls
        .unwrap_or_default()
        .into_iter()
        .filter(|(key, _)| {
            let key = key.to_ascii_lowercase().replace([' ', '-', '_'], "");
            [
                "changelog",
                "changes",
                "releasenotes",
                "releases",
                "history",
            ]
            .contains(&key.as_str())
        })
        .map(|(_, url)| url)
        .find(|url| url.starts_with("https://") || url.starts_with("http://"));
    Ok(catalog)
}

fn dependency_name(requirement: &str) -> Option<String> {
    let name: String = requirement
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    (!name.is_empty()).then_some(name)
}
