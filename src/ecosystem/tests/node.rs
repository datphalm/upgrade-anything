use std::fs;
use std::path::Path;

use super::{fixture, inventory};
use crate::ecosystem::{EcosystemKind, LockfileKind, detect};

#[test]
fn detects_node_packages_runtime_and_npm_lockfile() {
    let node = inventory("node-npm");
    assert_eq!(node.ecosystem, EcosystemKind::Node);
    let packages: Vec<_> = node
        .packages
        .iter()
        .map(|package| {
            (
                package.name.as_str(),
                package.spec.as_str(),
                package.section.as_str(),
            )
        })
        .collect();
    assert_eq!(
        packages,
        [
            ("@scope/widget", "~2.4.0", "dependencies"),
            ("@types/node", "^20.0.0", "devDependencies"),
            ("local-lib", "file:./vendor/local-lib", "dependencies"),
            ("react", "^18.3.0", "dependencies"),
            ("vitest", "^2.0.0", "devDependencies"),
        ]
    );
    assert!(
        node.packages
            .iter()
            .all(|package| package.manifest == Path::new("package.json"))
    );
    let runtime = node.runtime.unwrap();
    assert_eq!(runtime.spec, ">=18 <23");
    assert_eq!(runtime.manifest, Path::new("package.json"));
    assert_eq!(runtime.field, "engines.node");
    let lockfile = node.lockfile.unwrap();
    assert_eq!(lockfile.kind, LockfileKind::Npm);
    assert_eq!(lockfile.path, Path::new("package-lock.json"));
}

#[test]
fn detects_pnpm_and_yarn_lockfiles() {
    for (name, kind, path) in [
        ("node-pnpm", LockfileKind::Pnpm, "pnpm-lock.yaml"),
        ("node-yarn", LockfileKind::Yarn, "yarn.lock"),
    ] {
        let node = inventory(name);
        let lockfile = node.lockfile.unwrap();
        assert_eq!(lockfile.kind, kind);
        assert_eq!(lockfile.path, Path::new(path));
        assert!(node.runtime.is_none());
        assert_eq!(node.packages.len(), 1);
    }
}

#[test]
fn minimal_node_project_needs_no_dependencies_engine_or_lockfile() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(directory.path().join("package.json"), "{}").unwrap();
    let inventory = detect(directory.path()).unwrap();
    let node = &inventory.ecosystems[0];
    assert!(node.packages.is_empty());
    assert!(node.runtime.is_none());
    assert!(node.lockfile.is_none());
}

#[test]
fn npm_shrinkwrap_takes_precedence_over_package_lock() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["package.json", "package-lock.json"] {
        fs::copy(fixture("node-npm").join(name), directory.path().join(name)).unwrap();
    }
    fs::write(directory.path().join("npm-shrinkwrap.json"), "{}").unwrap();
    let inventory = detect(directory.path()).unwrap();
    let lockfile = inventory.ecosystems[0].lockfile.as_ref().unwrap();
    assert_eq!(lockfile.kind, LockfileKind::Npm);
    assert_eq!(lockfile.path, Path::new("npm-shrinkwrap.json"));
}

#[test]
fn ambiguous_package_managers_are_an_error() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["package.json", "package-lock.json", "yarn.lock"] {
        fs::write(directory.path().join(name), "{}").unwrap();
    }
    let error = detect(directory.path()).unwrap_err();
    assert!(error.to_string().contains("multiple Node lockfile kinds"));
}

#[test]
fn invalid_node_manifests_report_the_path() {
    for contents in [
        "{",
        r#"{"dependencies":{"react":18}}"#,
        r#"{"engines":{"node":18}}"#,
    ] {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("package.json"), contents).unwrap();
        let error = detect(directory.path()).unwrap_err();
        assert!(format!("{error:#}").contains("package.json"));
    }
}
