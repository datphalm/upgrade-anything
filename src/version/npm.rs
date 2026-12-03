//! npm registry catalogs: versions, dependencies and the repository link for release notes.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{
    SubjectKind, VersionCatalog, VersionQuery, VersionSource, encode_segment, registry::fetch,
};
use crate::ecosystem::EcosystemKind;

pub struct NpmSource {
    agent: ureq::Agent,
}

impl NpmSource {
    pub fn new(agent: ureq::Agent) -> Self {
        Self { agent }
    }
}

impl VersionSource for NpmSource {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog> {
        ensure!(
            query.ecosystem == EcosystemKind::Node && query.kind == SubjectKind::Package,
            "npm source requires a Node package query"
        );
        parse(query, &fetch(&self.agent, &url(&query.name))?)
            .with_context(|| format!("parsing npm metadata for {}", query.name))
    }
}

#[derive(Deserialize)]
struct Response {
    versions: BTreeMap<String, Release>,
    repository: Option<Repository>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Release {
    #[serde(default)]
    dependencies: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    peer_dependencies: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    optional_dependencies: BTreeMap<String, serde_json::Value>,
    repository: Option<Repository>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Repository {
    Url(String),
    Detailed { url: String },
}

pub(super) fn url(name: &str) -> String {
    format!("https://registry.npmjs.org/{}", encode_segment(name))
}

pub(super) fn parse(query: &VersionQuery, body: &str) -> Result<VersionCatalog> {
    let response: Response = serde_json::from_str(body)?;
    let mut releases: Vec<_> = response
        .versions
        .into_iter()
        .filter_map(|(text, release)| {
            let version = semver::Version::parse(&text).ok()?;
            version.pre.is_empty().then_some((version, text, release))
        })
        .collect();
    releases.sort_by(|left, right| left.0.cmp(&right.0));
    let mut catalog = VersionCatalog::new(query.clone());
    catalog.versions = releases.iter().map(|(_, text, _)| text.clone()).collect();
    if let Some((_, _, latest)) = releases.pop() {
        catalog.dependencies = latest
            .dependencies
            .into_keys()
            .chain(latest.peer_dependencies.into_keys())
            .chain(latest.optional_dependencies.into_keys())
            .collect();
        catalog.release_notes_url = repository_url(latest.repository.or(response.repository));
    }
    Ok(catalog)
}

fn repository_url(repository: Option<Repository>) -> Option<String> {
    let url = match repository? {
        Repository::Url(url) | Repository::Detailed { url } => url,
    };
    let url = url.trim_start_matches("git+").trim_end_matches(".git");
    if let Some(path) = url
        .strip_prefix("git://github.com/")
        .or_else(|| url.strip_prefix("git@github.com:"))
    {
        return Some(format!("https://github.com/{path}"));
    }
    (url.starts_with("https://") || url.starts_with("http://")).then(|| url.to_owned())
}
