use std::fs;
use std::path::Path;

use super::inventory;
use crate::ecosystem::detect;

#[test]
fn detects_requirements_files_includes_constraints_and_continuations() {
    let python = inventory("python-requirements");
    let packages: Vec<_> = python
        .packages
        .iter()
        .map(|package| {
            (
                package.name.as_str(),
                package.spec.as_str(),
                package.manifest.as_path(),
                package.section.as_str(),
            )
        })
        .collect();
    assert_eq!(
        packages,
        [
            (
                "artifact",
                "@ https://example.org/dist/artifact.whl#sha256=0123456789abcdef",
                Path::new("requirements.txt"),
                "requirements"
            ),
            (
                "coverage",
                "*",
                Path::new("requirements/base.txt"),
                "requirements"
            ),
            (
                "pydantic",
                ">=1.10,<2",
                Path::new("requirements/base.txt"),
                "requirements"
            ),
            (
                "pytest",
                "==8.3.0",
                Path::new("requirements-dev.txt"),
                "requirements"
            ),
            (
                "requests",
                "[socks]>=2.31, <3 ; python_version >= '3.10'",
                Path::new("requirements.txt"),
                "requirements"
            ),
            (
                "urllib3",
                "<3",
                Path::new("constraints/base.txt"),
                "constraints"
            ),
        ]
    );
    assert!(python.runtime.is_none());
    assert!(python.lockfile.is_none());
}

#[test]
fn empty_requirements_file_still_identifies_python() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("requirements-empty.txt"),
        "# no dependencies\n",
    )
    .unwrap();
    let inventory = detect(directory.path()).unwrap();
    assert_eq!(inventory.ecosystems.len(), 1);
    assert!(inventory.ecosystems[0].packages.is_empty());
}

#[test]
fn detects_uppercase_requirements_without_changing_manifest_paths() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("REQUIREMENTS.txt"),
        "pydantic>=1.5,<2\n",
    )
    .unwrap();
    fs::write(
        directory.path().join("Requirements-TEST.TXT"),
        "pytest>=6\n",
    )
    .unwrap();
    let inventory = detect(directory.path()).unwrap();
    let packages = &inventory.ecosystems[0].packages;
    assert_eq!(packages.len(), 2);
    assert_eq!(packages[0].name, "pydantic");
    assert_eq!(packages[0].spec, ">=1.5,<2");
    assert_eq!(packages[0].manifest, Path::new("REQUIREMENTS.txt"));
    assert_eq!(packages[1].name, "pytest");
    assert_eq!(packages[1].manifest, Path::new("Requirements-TEST.TXT"));
}

#[test]
fn includes_preserve_spaces_in_quoted_local_paths() {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir(directory.path().join("shared requirements")).unwrap();
    fs::write(
        directory.path().join("requirements.txt"),
        "-r 'shared requirements/base.txt'\n",
    )
    .unwrap();
    fs::write(
        directory.path().join("shared requirements/base.txt"),
        "requests>=2\n",
    )
    .unwrap();
    let inventory = detect(directory.path()).unwrap();
    let package = &inventory.ecosystems[0].packages[0];
    assert_eq!(package.name, "requests");
    assert_eq!(package.manifest, Path::new("shared requirements/base.txt"));
}

#[test]
fn ignores_editable_self_install_with_extras_in_requirements() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("requirements-test.txt"),
        "-e .[testutils,spelling]\n--editable=\".\"\npytest==7.4.4\n",
    )
    .unwrap();

    let inventory = detect(directory.path()).unwrap();
    let packages = &inventory.ecosystems[0].packages;

    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].name, "pytest");
    assert_eq!(packages[0].spec, "==7.4.4");
}

#[test]
fn malformed_requirements_and_missing_includes_report_the_file() {
    for contents in [
        "-r missing.txt\n",
        "--requirement=\n",
        "./unnamed-package\n",
        "requests>=2 \\\n",
        "--unsupported\n",
    ] {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("requirements.txt"), contents).unwrap();
        let error = detect(directory.path()).unwrap_err();
        assert!(format!("{error:#}").contains("requirements.txt"));
    }
}

#[test]
fn includes_cannot_escape_the_repository() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path().join("repo");
    fs::create_dir(&repo).unwrap();
    fs::write(directory.path().join("outside.txt"), "outside==1\n").unwrap();
    fs::write(repo.join("requirements.txt"), "-r ../outside.txt\n").unwrap();
    let error = detect(&repo).unwrap_err();
    assert!(format!("{error:#}").contains("escapes repository"));
}
