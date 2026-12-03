use std::fs;
use std::path::Path;

use super::inventory;
use crate::ecosystem::{EcosystemKind, detect};

#[test]
fn detects_pep621_packages_and_python_constraint() {
    let python = inventory("python-pep621");
    assert_eq!(python.ecosystem, EcosystemKind::Python);
    let packages: Vec<_> = python
        .packages
        .iter()
        .map(|package| (package.name.as_str(), package.spec.as_str()))
        .collect();
    assert_eq!(
        packages,
        [
            ("coverage", "*"),
            ("local-lib", "@ file:./vendor/local-lib"),
            ("pydantic", ">=1.10,<2"),
            ("requests", "[socks]>=2.31; python_version >= '3.10'"),
            ("zope.interface", "(>=5)"),
        ]
    );
    assert!(python.packages.iter().all(|package| {
        package.manifest == Path::new("pyproject.toml") && package.section == "project.dependencies"
    }));
    let runtime = python.runtime.unwrap();
    assert_eq!(runtime.spec, ">=3.10,<4");
    assert_eq!(runtime.field, "project.requires-python");
    assert_eq!(runtime.manifest, Path::new("pyproject.toml"));
    assert!(python.lockfile.is_none());
}

#[test]
fn detects_poetry_string_and_table_specs_and_separates_python() {
    let python = inventory("python-poetry");
    assert_eq!(python.packages.len(), 3);
    assert_eq!(python.packages[0].name, "local-lib");
    assert!(
        python.packages[0]
            .spec
            .contains("path = \"./vendor/local-lib\"")
    );
    assert_eq!(python.packages[1].name, "pydantic");
    assert_eq!(python.packages[1].spec, "^1.10");
    assert_eq!(python.packages[2].name, "requests");
    assert_eq!(python.packages[2].spec, "^2.31");
    assert!(
        python
            .packages
            .iter()
            .all(|package| package.section == "tool.poetry.dependencies")
    );
    let runtime = python.runtime.unwrap();
    assert_eq!(runtime.spec, ">=3.10,<4");
    assert_eq!(runtime.field, "tool.poetry.dependencies.python");
}

#[test]
fn combines_python_manifests_and_preserves_both_dependency_locations() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("pyproject.toml"),
        r#"
[project]
requires-python = ">=3.12"
dependencies = ["requests>=2"]
[tool.poetry.dependencies]
python = "^3.10"
requests = "^2.31"
"#,
    )
    .unwrap();
    fs::write(
        directory.path().join("requirements.txt"),
        "requests==2.32.0\n",
    )
    .unwrap();
    let inventory = detect(directory.path()).unwrap();
    let python = &inventory.ecosystems[0];
    assert_eq!(python.packages.len(), 3);
    assert_eq!(python.runtime.as_ref().unwrap().spec, ">=3.12");
    assert!(
        python
            .packages
            .iter()
            .any(|package| package.manifest == Path::new("requirements.txt"))
    );
}

#[test]
fn poetry_multiple_constraint_dependencies_do_not_block_the_manifest() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("pyproject.toml"),
        r#"
[tool.poetry.dependencies]
python = "^3.8"
ftfy = "^6.0"
scipy = [
    {version = "^1.5", python = ">=3.8"},
    {version = "<1.5", python = "<3.8"},
]
"#,
    )
    .unwrap();
    let inventory = detect(directory.path()).unwrap();
    let packages = &inventory.ecosystems[0].packages;
    assert_eq!(packages.len(), 2);
    let ftfy = packages
        .iter()
        .find(|package| package.name == "ftfy")
        .unwrap();
    assert_eq!(ftfy.spec, "^6.0");
    assert!(packages.iter().any(|package| package.name == "scipy"));
}

#[test]
fn project_metadata_and_runtime_only_projects_are_detected() {
    for contents in [
        "[project]\nname = 'empty'",
        "[project]\nrequires-python = '>=3.11'",
        "[tool.poetry]\nname = 'empty'",
    ] {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("pyproject.toml"), contents).unwrap();
        let inventory = detect(directory.path()).unwrap();
        assert_eq!(inventory.ecosystems.len(), 1);
        assert!(inventory.ecosystems[0].packages.is_empty());
    }
}

#[test]
fn unrelated_pyproject_configuration_does_not_imply_python_project() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("pyproject.toml"),
        "[tool.ruff]\nline-length = 88",
    )
    .unwrap();
    assert!(detect(directory.path()).unwrap().ecosystems.is_empty());
}

#[test]
fn invalid_python_manifests_fail_with_context() {
    for contents in [
        "[project",
        "[project]\ndependencies = [1]",
        "[project]\ndependencies = ['-bad==1']",
        "[tool.poetry.dependencies]\nbad = { version = 1 }",
    ] {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("pyproject.toml"), contents).unwrap();
        let error = detect(directory.path()).unwrap_err();
        assert!(format!("{error:#}").contains("pyproject.toml"));
    }
}
