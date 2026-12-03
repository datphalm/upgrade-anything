//! Version catalogs: the published versions of a package or runtime, from PyPI, the npm
//! registry or runtime release indexes.

mod cache;
mod npm;
pub(crate) mod number;
mod pypi;
mod registry;
mod runtime;

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

use crate::ecosystem::EcosystemKind;

pub use cache::CachedSource;
pub use npm::NpmSource;
pub use pypi::PypiSource;
pub use registry::RegistrySource;

pub trait VersionSource {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog>;
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SubjectKind {
    Runtime,
    Package,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct VersionQuery {
    pub ecosystem: EcosystemKind,
    pub kind: SubjectKind,
    pub name: String,
}

impl VersionQuery {
    pub fn package(ecosystem: EcosystemKind, name: &str) -> Self {
        Self {
            ecosystem,
            kind: SubjectKind::Package,
            name: canonical_name(ecosystem, name),
        }
    }

    pub fn runtime(ecosystem: EcosystemKind) -> Self {
        Self {
            ecosystem,
            kind: SubjectKind::Runtime,
            name: ecosystem_name(ecosystem).to_owned(),
        }
    }

    pub fn selector(&self) -> String {
        match self.kind {
            SubjectKind::Runtime => self.name.clone(),
            SubjectKind::Package => format!("{}:{}", ecosystem_name(self.ecosystem), self.name),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct VersionCatalog {
    pub schema: String,
    pub query: VersionQuery,
    pub versions: Vec<String>,
    pub dependencies: Vec<String>,
    pub release_notes_url: Option<String>,
    pub lts_majors: Vec<u64>,
}

impl VersionCatalog {
    pub fn new(query: VersionQuery) -> Self {
        Self {
            schema: "upgrade-anything/versions@1".to_owned(),
            query,
            versions: Vec::new(),
            dependencies: Vec::new(),
            release_notes_url: None,
            lts_majors: Vec::new(),
        }
    }

    pub fn normalize(&mut self, query: &VersionQuery) -> Result<()> {
        ensure!(
            self.schema == "upgrade-anything/versions@1",
            "unsupported version cache schema"
        );
        ensure!(
            self.query == *query,
            "version source returned a different query"
        );
        self.versions.sort();
        self.versions.dedup();
        self.dependencies = self
            .dependencies
            .iter()
            .map(|name| canonical_name(query.ecosystem, name))
            .collect();
        self.dependencies.sort();
        self.dependencies.dedup();
        self.lts_majors.sort_unstable();
        self.lts_majors.dedup();
        Ok(())
    }
}

pub(crate) fn ecosystem_name(ecosystem: EcosystemKind) -> &'static str {
    match ecosystem {
        EcosystemKind::Node => "node",
        EcosystemKind::Python => "python",
    }
}

pub(crate) fn canonical_name(ecosystem: EcosystemKind, name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    if ecosystem == EcosystemKind::Node {
        return lower;
    }
    lower
        .split(['-', '_', '.'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

pub(crate) fn encode_segment(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests;
