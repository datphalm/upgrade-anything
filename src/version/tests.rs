use std::cell::Cell;
use std::rc::Rc;

use anyhow::{Result, bail};

use super::*;
use crate::state::{read_json, write_json};

#[derive(Clone)]
struct FakeSource {
    catalog: VersionCatalog,
    calls: Rc<Cell<usize>>,
    fail: bool,
}

impl VersionSource for FakeSource {
    fn versions(&mut self, _: &VersionQuery) -> Result<VersionCatalog> {
        self.calls.set(self.calls.get() + 1);
        if self.fail {
            bail!("source unavailable");
        }
        Ok(self.catalog.clone())
    }
}

fn fake(query: &VersionQuery, fail: bool) -> FakeSource {
    let mut catalog = VersionCatalog::new(query.clone());
    catalog.versions = vec!["2.0.0".into(), "1.0.0".into(), "2.0.0".into()];
    FakeSource {
        catalog,
        calls: Rc::new(Cell::new(0)),
        fail,
    }
}

#[test]
fn pypi_parses_releases_and_project_metadata() {
    let query = VersionQuery::package(EcosystemKind::Python, "Example.Lib");
    let mut catalog = pypi::parse(
        &query,
        include_str!("../../tests/fixtures/versions/pypi.json"),
    )
    .unwrap();
    catalog.normalize(&query).unwrap();
    assert_eq!(query.name, "example-lib");
    assert_eq!(
        catalog.versions,
        ["1.0", "1.9.2", "1.9.2.post1", "2.0.0", "2.4.1"]
    );
    assert_eq!(catalog.dependencies, ["other-lib", "typing-extensions"]);
    assert_eq!(
        catalog.release_notes_url.as_deref(),
        Some("https://example.org/changes")
    );
    assert_eq!(pypi::url("foo/bar"), "https://pypi.org/pypi/foo%2Fbar/json");
}

#[test]
fn pypi_handles_null_optional_metadata_without_guessing_notes() {
    let query = VersionQuery::package(EcosystemKind::Python, "example");
    let catalog = pypi::parse(
        &query,
        r#"{"info":{"requires_dist":null,"project_urls":null},"releases":{}}"#,
    )
    .unwrap();
    assert!(catalog.dependencies.is_empty());
    assert!(catalog.release_notes_url.is_none());
}

#[test]
fn npm_selects_latest_stable_metadata_numerically() {
    let query = VersionQuery::package(EcosystemKind::Node, "@scope/widget");
    let mut catalog = npm::parse(
        &query,
        include_str!("../../tests/fixtures/versions/npm.json"),
    )
    .unwrap();
    catalog.normalize(&query).unwrap();
    assert_eq!(catalog.versions, ["1.0.0", "1.10.0", "1.9.0"]);
    assert_eq!(catalog.dependencies, ["@scope/base", "helper"]);
    assert_eq!(
        catalog.release_notes_url.as_deref(),
        Some("https://example.org/root")
    );
    assert_eq!(
        npm::url(&query.name),
        "https://registry.npmjs.org/%40scope%2Fwidget"
    );
}

#[test]
fn npm_accepts_version_repository_strings_and_git_urls() {
    let query = VersionQuery::package(EcosystemKind::Node, "example");
    for url in [
        "git://github.com/owner/repo.git",
        "git@github.com:owner/repo.git",
        "git+https://github.com/owner/repo.git",
    ] {
        let body = serde_json::json!({"versions":{"1.0.0":{"repository":url}}}).to_string();
        let catalog = npm::parse(&query, &body).unwrap();
        assert_eq!(
            catalog.release_notes_url.as_deref(),
            Some("https://github.com/owner/repo")
        );
    }
}

#[test]
fn npm_counts_peer_and_optional_dependencies_in_the_graph() {
    let query = VersionQuery::package(EcosystemKind::Node, "app");
    let body = r#"{"versions":{"1.0.0":{"dependencies":{"base":"*"},"peerDependencies":{"peer":"^1"},"optionalDependencies":{"optional":"^2","base":"*"}}}}"#;
    let mut catalog = npm::parse(&query, body).unwrap();
    catalog.normalize(&query).unwrap();
    assert_eq!(catalog.dependencies, ["base", "optional", "peer"]);
}

#[test]
fn registry_implementations_reject_wrong_query_kinds_without_network() {
    let agent = ureq::Agent::new();
    let mut pypi = PypiSource::new(agent.clone());
    let mut npm = NpmSource::new(agent);
    assert!(
        pypi.versions(&VersionQuery::package(EcosystemKind::Node, "react"))
            .is_err()
    );
    assert!(
        npm.versions(&VersionQuery::runtime(EcosystemKind::Node))
            .is_err()
    );
}

#[test]
fn runtime_indexes_supply_published_versions_and_lts_metadata() {
    let node = VersionQuery::runtime(EcosystemKind::Node);
    let mut catalog = runtime::parse(
        &node,
        include_str!("../../tests/fixtures/versions/node.json"),
    )
    .unwrap();
    catalog.normalize(&node).unwrap();
    assert_eq!(catalog.lts_majors, [18, 20, 22]);
    assert!(catalog.versions.contains(&"23.1.0".into()));
    assert!(!catalog.versions.iter().any(|v| v.contains("rc")));
    let python = VersionQuery::runtime(EcosystemKind::Python);
    let catalog = runtime::parse(
        &python,
        include_str!("../../tests/fixtures/versions/python.html"),
    )
    .unwrap();
    assert_eq!(catalog.versions.len(), 6);
    assert!(
        !catalog
            .versions
            .iter()
            .any(|v| v.starts_with("2.") || v.contains('b'))
    );
    assert!(runtime::parse(&python, "<html>changed layout</html>").is_err());
    assert!(runtime::parse(&node, "[]").is_err());
}

#[test]
fn cache_round_trip_is_deterministic_and_offline_never_calls_upstream() {
    let directory = tempfile::tempdir().unwrap();
    let query = VersionQuery::package(EcosystemKind::Node, "@scope/widget");
    let upstream = fake(&query, false);
    let mut online = CachedSource::new(directory.path(), upstream.clone(), false);
    let expected = online.versions(&query).unwrap();
    let path = cache::cache_path(directory.path(), &query);
    assert_eq!(upstream.calls.get(), 1);
    assert_eq!(expected.versions, ["1.0.0", "2.0.0"]);
    assert_eq!(read_json::<VersionCatalog>(&path).unwrap(), expected);
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(online.versions(&query).unwrap(), expected);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let unavailable = fake(&query, true);
    let mut offline = CachedSource::new(directory.path(), unavailable.clone(), true);
    assert_eq!(offline.versions(&query).unwrap(), expected);
    assert_eq!(unavailable.calls.get(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn cache_misses_corruption_and_identity_mismatches_are_errors() {
    let directory = tempfile::tempdir().unwrap();
    let query = VersionQuery::package(EcosystemKind::Python, "requests");
    let upstream = fake(&query, true);
    let mut source = CachedSource::new(directory.path(), upstream.clone(), true);
    assert!(
        source
            .versions(&query)
            .unwrap_err()
            .to_string()
            .contains("offline cache miss")
    );
    let path = cache::cache_path(directory.path(), &query);
    let mut catalog = VersionCatalog::new(query.clone());
    catalog.schema = "unknown@2".into();
    write_json(&path, &catalog).unwrap();
    assert!(source.versions(&query).is_err());
    catalog.schema = "upgrade-anything/versions@1".into();
    catalog.query.name = "another".into();
    write_json(&path, &catalog).unwrap();
    assert!(source.versions(&query).is_err());
    std::fs::write(&path, "{").unwrap();
    assert!(source.versions(&query).is_err());
    assert_eq!(upstream.calls.get(), 0);
}

#[test]
fn online_refresh_does_not_silently_fall_back_to_stale_cache() {
    let directory = tempfile::tempdir().unwrap();
    let query = VersionQuery::package(EcosystemKind::Node, "example");
    let path = cache::cache_path(directory.path(), &query);
    write_json(&path, &VersionCatalog::new(query.clone())).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut source = CachedSource::new(directory.path(), fake(&query, true), false);
    assert!(source.versions(&query).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn cache_keys_keep_ecosystems_kinds_and_paths_separate() {
    let root = std::path::Path::new("cache");
    let node = VersionQuery::package(EcosystemKind::Node, "python");
    let python = VersionQuery::package(EcosystemKind::Python, "python");
    let runtime = VersionQuery::runtime(EcosystemKind::Python);
    assert_ne!(
        cache::cache_path(root, &node),
        cache::cache_path(root, &python)
    );
    assert_ne!(
        cache::cache_path(root, &python),
        cache::cache_path(root, &runtime)
    );
    let unsafe_name = VersionQuery::package(EcosystemKind::Node, "../../escape");
    assert_eq!(
        cache::cache_path(root, &unsafe_name),
        root.join("node/package/%2E%2E%2F%2E%2E%2Fescape.json")
    );
}

#[test]
fn stable_python_versions_preserve_pep440_ordering() {
    let parse = |text| number::Number::parse(EcosystemKind::Python, text).unwrap();
    assert!(parse("1.10") > parse("1.9"));
    assert!(parse("1.0.post1") > parse("1.0"));
    assert!(parse("1!1.0") > parse("9.0"));
    assert_eq!(parse("1.0"), parse("1.0.0"));
    for version in ["1.0rc1", "1.0.dev1", "1.0+private"] {
        assert!(number::Number::parse(EcosystemKind::Python, version).is_none());
    }
}
