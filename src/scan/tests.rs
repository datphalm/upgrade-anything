use std::fs;

use crate::ecosystem::EcosystemKind;
use crate::plan::Rung;
use crate::version::{SubjectKind, VersionQuery};

use super::run;

mod python_imports;

fn python_rung() -> Rung {
    Rung {
        id: "fake-scan-package@1".to_owned(),
        query: VersionQuery {
            ecosystem: EcosystemKind::Python,
            kind: SubjectKind::Package,
            name: "fake-scan-package".to_owned(),
        },
        from: "0.9.0".to_owned(),
        to: "1.0.0".to_owned(),
        release_notes_url: None,
    }
}

#[test]
fn python_ast_scan_checks_imported_symbols_and_reports_unresolved_coverage() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    fs::create_dir_all(repo.join("fake_scan_package-1.0.0.dist-info")).unwrap();
    fs::create_dir_all(repo.join("fake_scan_package")).unwrap();
    fs::write(
        repo.join("fake_scan_package-1.0.0.dist-info/METADATA"),
        "Metadata-Version: 2.1\nName: fake-scan-package\nVersion: 1.0.0\n\n",
    )
    .unwrap();
    fs::write(
        repo.join("fake_scan_package-1.0.0.dist-info/top_level.txt"),
        "fake_scan_package\n",
    )
    .unwrap();
    fs::write(
        repo.join("fake_scan_package/__init__.py"),
        "retained = object()\n",
    )
    .unwrap();
    fs::write(
        repo.join("app.py"),
        "from fake_scan_package import retained, removed\n",
    )
    .unwrap();
    fs::write(
        repo.join("wildcard.py"),
        "from fake_scan_package import *\n",
    )
    .unwrap();

    let report = run(repo, &python_rung()).unwrap();
    assert_eq!(report.detected_version.as_deref(), Some("1.0.0"));
    assert_eq!(report.coverage.uses, 3);
    assert_eq!(report.coverage.resolved, 2);
    assert_eq!(report.coverage.unresolved, 1);
    assert_eq!(report.at_risk.len(), 1, "{report:?}");
    assert_eq!(report.at_risk[0].file, "app.py");
    assert_eq!(report.at_risk[0].line, 1);
    assert_eq!(report.at_risk[0].symbol, "removed");
}

fn python_distribution_without_top_level() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    fs::create_dir_all(repo.join("fake_scan_package-1.0.0.dist-info")).unwrap();
    fs::create_dir_all(repo.join("actual_parser")).unwrap();
    fs::write(
        repo.join("fake_scan_package-1.0.0.dist-info/METADATA"),
        "Metadata-Version: 2.1\nName: fake-scan-package\nVersion: 1.0.0\n\n",
    )
    .unwrap();
    fs::write(
        repo.join("fake_scan_package-1.0.0.dist-info/RECORD"),
        "actual_parser/__init__.py,,\nparser_plugin.py,,\nfake_scan_package-1.0.0.dist-info/METADATA,,\n../../../bin/command.py,,\n",
    )
    .unwrap();
    fs::write(repo.join("actual_parser/__init__.py"), "retained = 1\n").unwrap();
    fs::write(repo.join("parser_plugin.py"), "retained = 2\n").unwrap();
    fs::write(
        repo.join("app.py"),
        "from actual_parser import retained, removed\nfrom parser_plugin import retained\n",
    )
    .unwrap();
    directory
}

#[test]
fn python_scan_infers_package_and_module_names_from_wheel_records() {
    let directory = python_distribution_without_top_level();
    let report = run(directory.path(), &python_rung()).unwrap();
    assert_eq!(report.detected_version.as_deref(), Some("1.0.0"));
    assert_eq!(report.coverage.uses, 3);
    assert_eq!(report.coverage.resolved, 3);
    assert_eq!(report.coverage.unresolved, 0);
    assert_eq!(report.at_risk.len(), 1, "{report:?}");
    assert_eq!(report.uses[0].module, "actual_parser");
    assert_eq!(report.at_risk[0].symbol, "removed");
}

#[test]
fn python_scan_keeps_inferred_imports_unresolved_for_the_old_version() {
    let directory = python_distribution_without_top_level();
    let mut rung = python_rung();
    rung.to = "2.0.0".to_owned();
    let report = run(directory.path(), &rung).unwrap();
    assert_eq!(report.coverage.uses, 3);
    assert_eq!(report.coverage.resolved, 0);
    assert_eq!(report.coverage.unresolved, 3);
    assert!(report.at_risk.is_empty(), "{report:?}");
}

#[test]
fn node_scan_checks_imports_against_installed_exports_and_declarations() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    fs::create_dir_all(repo.join("node_modules/react")).unwrap();
    fs::write(
        repo.join("node_modules/react/package.json"),
        r#"{"name":"react","version":"19.1.0","main":"index.js","types":"index.d.ts"}"#,
    )
    .unwrap();
    fs::write(
        repo.join("node_modules/react/index.js"),
        "exports.createRoot = function() {};\n",
    )
    .unwrap();
    fs::write(
        repo.join("node_modules/react/index.d.ts"),
        "export declare function createRoot(): void;\n",
    )
    .unwrap();
    fs::write(
        repo.join("app.js"),
        "const { createRoot, removedRoot } = require('react');\ncreateRoot();\n",
    )
    .unwrap();
    fs::write(
        repo.join("dynamic.mjs"),
        "const ReactModule = await import('react');\nReactModule.createRoot();\n",
    )
    .unwrap();
    let rung = Rung {
        id: "react@19".to_owned(),
        query: VersionQuery::package(EcosystemKind::Node, "react"),
        from: "18.3.0".to_owned(),
        to: "19.1.0".to_owned(),
        release_notes_url: None,
    };

    let report = run(repo, &rung).unwrap();
    assert_eq!(report.detected_version.as_deref(), Some("19.1.0"));
    assert_eq!(report.coverage.uses, 4);
    assert_eq!(report.coverage.resolved, 4);
    assert_eq!(report.coverage.unresolved, 0);
    assert_eq!(report.at_risk.len(), 1, "{report:?}");
    assert_eq!(report.at_risk[0].file, "app.js");
    assert_eq!(report.at_risk[0].symbol, "removedRoot");
}

#[test]
fn scan_reports_unresolved_uses_when_the_installed_version_is_not_the_target() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    fs::create_dir_all(repo.join("node_modules/react")).unwrap();
    fs::write(
        repo.join("node_modules/react/package.json"),
        r#"{"name":"react","version":"18.0.0","main":"index.js"}"#,
    )
    .unwrap();
    fs::write(
        repo.join("node_modules/react/index.js"),
        "exports.value = 1;\n",
    )
    .unwrap();
    fs::write(repo.join("app.js"), "const react = require('react');\n").unwrap();
    let rung = Rung {
        id: "react@19".to_owned(),
        query: VersionQuery::package(EcosystemKind::Node, "react"),
        from: "18.0.0".to_owned(),
        to: "19.0.0".to_owned(),
        release_notes_url: None,
    };
    let report = run(repo, &rung).unwrap();
    assert_eq!(report.coverage.uses, 1);
    assert_eq!(report.coverage.unresolved, 1);
    assert!(report.at_risk.is_empty());
}

#[test]
fn node_scan_reads_esm_exports_from_the_installed_package_entry() {
    let directory = tempfile::tempdir().unwrap();
    let repo = directory.path();
    fs::create_dir_all(repo.join("node_modules/react")).unwrap();
    fs::write(
        repo.join("node_modules/react/package.json"),
        r#"{"name":"react","version":"19.1.0","type":"module","exports":{".":{"import":"./index.js"}}}"#,
    )
    .unwrap();
    fs::write(
        repo.join("node_modules/react/index.js"),
        "export function createRoot() {}\nexport const useState = () => {};\n",
    )
    .unwrap();
    fs::write(
        repo.join("app.mjs"),
        "import { createRoot, removedRoot } from 'react';\n",
    )
    .unwrap();
    let rung = Rung {
        id: "react@19".to_owned(),
        query: VersionQuery::package(EcosystemKind::Node, "react"),
        from: "18.3.0".to_owned(),
        to: "19.1.0".to_owned(),
        release_notes_url: None,
    };

    let report = run(repo, &rung).unwrap();
    assert_eq!(report.detected_version.as_deref(), Some("19.1.0"));
    assert_eq!(report.at_risk.len(), 1, "{report:?}");
    assert_eq!(report.at_risk[0].symbol, "removedRoot");
    assert_eq!(report.coverage.resolved, 2);
}
