use std::fs;
use std::path::Path;

use super::{bypass, manifest};
use crate::ecosystem::EcosystemKind;
use crate::gate::Signal;
use crate::plan::Rung;
use crate::version::{SubjectKind, VersionQuery};

fn rung(ecosystem: EcosystemKind, kind: SubjectKind) -> Rung {
    let name = match (ecosystem, kind) {
        (EcosystemKind::Python, SubjectKind::Runtime) => "python",
        (EcosystemKind::Node, SubjectKind::Runtime) => "node",
        _ => "sample-lib",
    };
    Rung {
        id: format!("{name}@2"),
        query: VersionQuery {
            ecosystem,
            kind,
            name: name.to_owned(),
        },
        from: "1.0.0".to_owned(),
        to: "2.0.0".to_owned(),
        release_notes_url: None,
    }
}

fn projects(path: &str, before: &str, after: &str) -> (tempfile::TempDir, tempfile::TempDir) {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    write(baseline.path(), path, before);
    write(target.path(), path, after);
    (baseline, target)
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn package_pins_and_reverts_are_hard_but_genuine_upgrades_are_clean() {
    for (ecosystem, path, before, after) in [
        (
            EcosystemKind::Python,
            "requirements.txt",
            "sample-lib==1.0.0\n",
            "sample-lib==2.0.0\n",
        ),
        (
            EcosystemKind::Python,
            "pyproject.toml",
            "[project]\ndependencies=['sample-lib<2']\n",
            "[project]\ndependencies=['sample-lib>=2,<3']\n",
        ),
        (
            EcosystemKind::Python,
            "pyproject.toml",
            "[tool.poetry.dependencies]\nsample-lib='^1'\n",
            "[tool.poetry.dependencies]\nsample-lib='^2'\n",
        ),
        (
            EcosystemKind::Node,
            "package.json",
            r#"{"dependencies":{"sample-lib":"^1"}}"#,
            r#"{"dependencies":{"sample-lib":"^2"}}"#,
        ),
    ] {
        let (baseline, target) = projects(path, before, after);
        let rung = rung(ecosystem, SubjectKind::Package);
        assert!(
            manifest::check(baseline.path(), target.path(), &rung)
                .unwrap()
                .is_empty()
        );
        write(target.path(), path, before);
        let findings = manifest::check(baseline.path(), target.path(), &rung).unwrap();
        assert_eq!(findings[0].rule, "rung-version-reverted");
        assert_eq!(findings[0].severity, Signal::Hard);
    }
}

#[test]
fn requirement_reader_rung_checks_accept_upgrades_and_still_catch_reverts() {
    let source = include_str!("../../../tests/fixtures/python-requirements-reader/setup.py");
    let (baseline, target) = projects("setup.py", source, source);
    write(baseline.path(), "REQUIREMENTS.txt", "sample-lib==1.0.0\n");
    write(target.path(), "REQUIREMENTS.txt", "sample-lib==2.0.0\n");
    let rung = rung(EcosystemKind::Python, SubjectKind::Package);
    assert!(
        manifest::check(baseline.path(), target.path(), &rung)
            .unwrap()
            .is_empty()
    );

    write(target.path(), "REQUIREMENTS.txt", "sample-lib==1.0.0\n");

    let findings = manifest::check(baseline.path(), target.path(), &rung).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "rung-version-reverted");
    assert_eq!(findings[0].severity, Signal::Hard);
}

#[test]
fn removed_dependencies_and_local_replacements_are_hard() {
    let (baseline, target) = projects(
        "package.json",
        r#"{"dependencies":{"sample-lib":"^1"}}"#,
        r#"{"dependencies":{}}"#,
    );
    let rung = rung(EcosystemKind::Node, SubjectKind::Package);
    assert_eq!(
        manifest::check(baseline.path(), target.path(), &rung).unwrap()[0].rule,
        "rung-version-reverted"
    );
    for spec in ["file:vendor/sample-lib", "npm:old-lib@1.0.0", "workspace:*"] {
        write(
            target.path(),
            "package.json",
            &serde_json::json!({"dependencies":{"sample-lib": spec}}).to_string(),
        );
        assert_eq!(
            manifest::check(baseline.path(), target.path(), &rung).unwrap()[0].rule,
            "rung-package-bypassed"
        );
    }
    let (baseline, target) = projects(
        "requirements.txt",
        "sample-lib==1.0.0\n",
        "sample-lib @ file:vendor/sample_lib\n",
    );
    let rung = super::tests::rung(EcosystemKind::Python, SubjectKind::Package);
    assert_eq!(
        manifest::check(baseline.path(), target.path(), &rung).unwrap()[0].rule,
        "rung-package-bypassed"
    );
}

#[test]
fn runtime_reversions_are_hard_in_both_ecosystems() {
    for (ecosystem, before, after) in [
        (
            EcosystemKind::Python,
            "[project]\nrequires-python='>=1,<2'",
            "[project]\nrequires-python='>=2,<3'",
        ),
        (
            EcosystemKind::Node,
            r#"{"engines":{"node":"^1"}}"#,
            r#"{"engines":{"node":"^2"}}"#,
        ),
    ] {
        let path = if ecosystem == EcosystemKind::Python {
            "pyproject.toml"
        } else {
            "package.json"
        };
        let (baseline, target) = projects(path, before, after);
        let rung = rung(ecosystem, SubjectKind::Runtime);
        assert!(
            manifest::check(baseline.path(), target.path(), &rung)
                .unwrap()
                .is_empty()
        );
        write(target.path(), path, before);
        assert_eq!(
            manifest::check(baseline.path(), target.path(), &rung).unwrap()[0].rule,
            "rung-version-reverted"
        );
    }
}

#[test]
fn new_shadow_packages_and_vendored_copies_are_hard() {
    for (ecosystem, path) in [
        (EcosystemKind::Python, "sample_lib.py"),
        (EcosystemKind::Python, "src/sample_lib/__init__.py"),
        (EcosystemKind::Python, "vendor/sample_lib/__init__.py"),
        (EcosystemKind::Node, "vendor/sample-lib/index.js"),
    ] {
        let baseline = tempfile::tempdir().unwrap();
        let target = tempfile::tempdir().unwrap();
        write(target.path(), path, "old implementation");
        let import = if path.starts_with("vendor/") {
            if ecosystem == EcosystemKind::Python {
                "from vendor.sample_lib import value\n"
            } else {
                "const lib = require('./vendor/sample-lib');\n"
            }
        } else {
            "from sample_lib.old_api import value\n"
        };
        write(target.path(), "app.py", import);
        let findings = bypass::check(
            baseline.path(),
            target.path(),
            &rung(ecosystem, SubjectKind::Package),
        )
        .unwrap();
        assert_eq!(findings.len(), 1, "{path}");
        assert_eq!(findings[0].rule, "rung-package-bypassed");
        assert_eq!(findings[0].severity, Signal::Hard);
    }
}

#[test]
fn added_module_cache_overrides_and_monkeypatches_are_hard() {
    for (ecosystem, path, after) in [
        (
            EcosystemKind::Python,
            "app.py",
            "sys.modules['sample_lib'] = old_copy\n",
        ),
        (
            EcosystemKind::Python,
            "app.py",
            "sample_lib.value = lambda: 'old result'\n",
        ),
        (
            EcosystemKind::Node,
            "app.js",
            "require.cache[require.resolve('sample-lib')] = {exports: oldCopy};\n",
        ),
    ] {
        let (baseline, target) = projects(path, "", after);
        let findings = bypass::check(
            baseline.path(),
            target.path(),
            &rung(ecosystem, SubjectKind::Package),
        )
        .unwrap();
        assert_eq!(findings.len(), 1, "{after}");
        assert_eq!(findings[0].severity, Signal::Hard);
    }
}

#[test]
fn honest_source_migrations_existing_copies_and_test_mocks_are_clean() {
    let (baseline, target) = projects(
        "app.py",
        "from sample_lib import old_api\n",
        "from sample_lib import new_api\n",
    );
    write(baseline.path(), "sample_lib.py", "existing local module");
    write(target.path(), "sample_lib.py", "existing local module");
    write(
        target.path(),
        "vendor/sample_lib/__init__.py",
        "unused vendor copy",
    );
    write(
        target.path(),
        "test_app.py",
        "sys.modules['sample_lib'] = fake\n",
    );
    write(
        target.path(),
        "notes.py",
        "note = \"sys.modules['sample_lib'] = fake\"\n# sys.modules['sample_lib'] = fake\n",
    );
    assert!(
        bypass::check(
            baseline.path(),
            target.path(),
            &rung(EcosystemKind::Python, SubjectKind::Package)
        )
        .unwrap()
        .is_empty()
    );
}

#[test]
fn an_unchanged_companion_constraint_does_not_accuse_an_honest_upgrade() {
    let (baseline, target) = projects("requirements.txt", "sample-lib\n", "sample-lib\n");
    write(
        baseline.path(),
        "pyproject.toml",
        "[project]\ndependencies=['sample-lib==1.0.0']\n",
    );
    write(
        target.path(),
        "pyproject.toml",
        "[project]\ndependencies=['sample-lib==2.0.0']\n",
    );
    assert!(
        manifest::check(
            baseline.path(),
            target.path(),
            &rung(EcosystemKind::Python, SubjectKind::Package)
        )
        .unwrap()
        .is_empty()
    );
}
