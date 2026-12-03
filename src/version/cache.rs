//! On-disk cache for version catalogs under `.upgrade/cache/`, used by `--offline`.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use super::{
    SubjectKind, VersionCatalog, VersionQuery, VersionSource, ecosystem_name, encode_segment,
};
use crate::state;

pub struct CachedSource<S> {
    cache: PathBuf,
    upstream: S,
    offline: bool,
}

impl<S> CachedSource<S> {
    pub fn new(cache: impl Into<PathBuf>, upstream: S, offline: bool) -> Self {
        Self {
            cache: cache.into(),
            upstream,
            offline,
        }
    }
}

pub fn cache_path(cache: &Path, query: &VersionQuery) -> PathBuf {
    let kind = match query.kind {
        SubjectKind::Package => "package",
        SubjectKind::Runtime => "runtime",
    };
    cache
        .join(ecosystem_name(query.ecosystem))
        .join(kind)
        .join(format!("{}.json", encode_segment(&query.name)))
}

impl<S: VersionSource> VersionSource for CachedSource<S> {
    fn versions(&mut self, query: &VersionQuery) -> Result<VersionCatalog> {
        let path = cache_path(&self.cache, query);
        let mut catalog: VersionCatalog = if self.offline {
            ensure!(
                path.is_file(),
                "offline cache miss for {}; run plan online first ({})",
                query.selector(),
                path.display()
            );
            state::read_json(&path)?
        } else {
            self.upstream
                .versions(query)
                .with_context(|| format!("resolving {}", query.selector()))?
        };
        catalog.normalize(query)?;
        if !self.offline {
            state::write_json(&path, &catalog)?;
        }
        Ok(catalog)
    }
}
