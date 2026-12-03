//! HTTPS fetches for registry metadata (rustls, timeouts, no credentials).

use std::io::Read;
use std::time::Duration;

use anyhow::{Context, Result, ensure};

use super::{
    SubjectKind, VersionCatalog, VersionQuery, VersionSource, npm::NpmSource, pypi::PypiSource,
    runtime::RuntimeSource,
};
use crate::ecosystem::EcosystemKind;

pub struct RegistrySource {
    pypi: PypiSource,
    npm: NpmSource,
    runtime: RuntimeSource,
}

impl Default for RegistrySource {
    fn default() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(30))
            .user_agent(concat!("upgrade-anything/", env!("CARGO_PKG_VERSION")))
            .build();
        Self {
            pypi: PypiSource::new(agent.clone()),
            npm: NpmSource::new(agent.clone()),
            runtime: RuntimeSource::new(agent),
        }
    }
}

impl VersionSource for RegistrySource {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog> {
        let mut catalog = match query.kind {
            SubjectKind::Package => match query.ecosystem {
                EcosystemKind::Node => self.npm.versions(query),
                EcosystemKind::Python => self.pypi.versions(query),
            },
            SubjectKind::Runtime => self.runtime.versions(query),
        }?;
        catalog.normalize(query)?;
        Ok(catalog)
    }
}

pub(super) fn fetch(agent: &ureq::Agent, url: &str) -> Result<String> {
    let response = agent
        .get(url)
        .call()
        .with_context(|| format!("fetching version metadata from {url}"))?;
    let mut body = String::new();
    response
        .into_reader()
        .take(64 * 1024 * 1024 + 1)
        .read_to_string(&mut body)
        .with_context(|| format!("reading version metadata from {url}"))?;
    ensure!(
        body.len() <= 64 * 1024 * 1024,
        "version metadata exceeds 64 MiB: {url}"
    );
    Ok(body)
}
