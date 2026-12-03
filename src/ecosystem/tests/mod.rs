mod legacy;
mod node;
mod python;
mod requirements;

use std::fs;
use std::path::{Path, PathBuf};

use super::{EcosystemInventory, EcosystemKind, detect};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn inventory(name: &str) -> EcosystemInventory {
    let mut inventory = detect(&fixture(name)).expect("fixture should be detected");
    assert_eq!(inventory.ecosystems.len(), 1);
    inventory.ecosystems.remove(0)
}

#[test]
fn empty_repository_has_a_versioned_empty_inventory() {
    let directory = tempfile::tempdir().unwrap();
    let inventory = detect(directory.path()).unwrap();
    assert_eq!(inventory.schema, "upgrade-anything/inventory@1");
    assert!(inventory.ecosystems.is_empty());
    let json = serde_json::to_string(&inventory).unwrap();
    assert_eq!(
        serde_json::from_str::<super::Inventory>(&json).unwrap(),
        inventory
    );
}

#[test]
fn detects_both_ecosystems_in_a_stable_order() {
    let directory = tempfile::tempdir().unwrap();
    for (source, name) in [
        ("node-npm", "package.json"),
        ("python-pep621", "pyproject.toml"),
    ] {
        fs::copy(fixture(source).join(name), directory.path().join(name)).unwrap();
    }
    let detected = detect(directory.path()).unwrap();
    assert_eq!(detected.ecosystems.len(), 2);
    assert_eq!(detected.ecosystems[0].ecosystem, EcosystemKind::Node);
    assert_eq!(detected.ecosystems[1].ecosystem, EcosystemKind::Python);
    assert_eq!(detected, detect(directory.path()).unwrap());
}

#[test]
fn invalid_repository_paths_are_errors() {
    let directory = tempfile::tempdir().unwrap();
    assert!(detect(&directory.path().join("missing")).is_err());
    let file = directory.path().join("file");
    fs::write(&file, "not a directory").unwrap();
    assert!(detect(&file).is_err());
}
