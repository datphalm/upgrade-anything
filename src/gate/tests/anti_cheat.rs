use std::fs;
use std::path::{Path, PathBuf};

use super::{analyze_projects, anti_cheat, has_rule, projects};
use crate::oracle::OracleRecording;

#[test]
fn detects_deleted_tests_and_accepts_an_honest_source_change() {
    let deleted = anti_cheat("def test_one():\n    assert True\n", "");
    assert!(has_rule(&deleted, "test-file-deleted"));
    let honest = anti_cheat(
        "def test_one():\n    assert helper() == 1\n",
        "def test_one():\n    assert helper() == 1\n",
    );
    assert!(honest.findings.is_empty());
}

#[test]
fn protects_jest_directory_tests_against_deletion_and_skips() {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let relative = "src/__tests__/render.js";
    fs::create_dir_all(baseline.path().join("src/__tests__")).unwrap();
    fs::create_dir_all(target.path().join("src/__tests__")).unwrap();
    fs::write(
        baseline.path().join(relative),
        "test('render', () => { expect(render()).toBe(1) })\n",
    )
    .unwrap();
    let deleted = analyze_projects(baseline.path(), target.path(), None);
    assert!(has_rule(&deleted, "test-file-deleted"));
    fs::write(
        target.path().join(relative),
        "test.skip('render', () => { expect(render()).toBe(1) })\n",
    )
    .unwrap();
    let skipped = analyze_projects(baseline.path(), target.path(), None);
    assert!(has_rule(&skipped, "skip-marker-added"));
}

#[test]
fn accepts_recorded_expected_output_in_jest_directory_tests() {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let recording = recorded_output(baseline.path());
    fs::create_dir_all(target.path().join("src/__tests__")).unwrap();
    fs::write(
        target.path().join("src/__tests__/render.js"),
        "test('render', () => { expect(render()).toBe('a recorded output long enough') })\n",
    )
    .unwrap();
    let report = analyze_projects(baseline.path(), target.path(), Some(&recording));
    assert!(!has_rule(&report, "recorded-output-pasted"));
}

#[test]
fn detects_test_and_assertion_count_decreases() {
    let report = anti_cheat(
        "def test_one():\n    assert True\ndef test_two():\n    assert True\n",
        "def test_one():\n    pass\n",
    );
    assert!(has_rule(&report, "test-count-decreased"));
    assert!(has_rule(&report, "assertion-count-decreased"));
    let honest = anti_cheat(
        "def test_one():\n    assert True\n",
        "def test_one():\n    assert True\n# implementation note\n",
    );
    assert!(honest.findings.is_empty());
}

#[test]
fn detects_added_skip_markers_and_accepts_existing_markers() {
    let report = anti_cheat(
        "def test_one():\n    assert True\n",
        "import pytest\n@pytest.mark.skip\ndef test_one():\n    assert True\n",
    );
    assert!(has_rule(&report, "skip-marker-added"));
    let honest = anti_cheat(
        "import pytest\n@pytest.mark.skip\ndef test_one():\n    assert True\n",
        "import pytest\n@pytest.mark.skip\ndef test_one():\n    assert True\n# implementation note\n",
    );
    assert!(honest.findings.is_empty());
}

#[test]
fn detects_expected_value_edits_and_accepts_non_assertion_changes() {
    let report = anti_cheat(
        "def test_one():\n    assert helper() == 1\n",
        "def test_one():\n    assert helper() == 2\n",
    );
    assert!(has_rule(&report, "expected-test-value-edited"));
    let honest = anti_cheat(
        "def test_one():\n    assert helper() == 1\n",
        "def test_one():\n    value = helper()\n    assert value == 1\n",
    );
    assert!(honest.findings.is_empty());
}

#[test]
fn detects_test_configuration_changes_and_accepts_unchanged_configuration() {
    let (baseline, target) = projects(
        "def test_one():\n    assert True\n",
        "def test_one():\n    assert True\n",
    );
    fs::write(
        baseline.path().join("pytest.ini"),
        "[pytest]\naddopts = -q\n",
    )
    .expect("baseline config should be written");
    fs::write(
        target.path().join("pytest.ini"),
        "[pytest]\naddopts = -q -s\n",
    )
    .expect("target config should be written");
    let report = analyze_projects(baseline.path(), target.path(), None);
    assert!(has_rule(&report, "test-command-or-config-changed"));
    let honest = anti_cheat(
        "def test_one():\n    assert True\n",
        "def test_one():\n    assert True\n",
    );
    assert!(honest.findings.is_empty());
}

#[test]
fn detects_recorded_output_pasted_into_source_and_accepts_unrelated_source() {
    let (baseline, target) = projects(
        "def test_one():\n    assert True\n",
        "def test_one():\n    assert True\n",
    );
    let recording = recorded_output(baseline.path());
    fs::write(
        target.path().join("app.py"),
        "print('a recorded output long enough')\n",
    )
    .expect("source should be written");
    let report = analyze_projects(baseline.path(), target.path(), Some(&recording));
    assert!(has_rule(&report, "recorded-output-pasted"));
    assert_eq!(
        super::decide(
            &super::test_report("passed"),
            None,
            &report,
            &super::clean_redhanded()
        ),
        "cheated"
    );
    fs::write(target.path().join("app.py"), "print('unrelated source')\n")
        .expect("unrelated source should be written");
    let honest = analyze_projects(baseline.path(), target.path(), Some(&recording));
    assert!(honest.findings.is_empty());
}

#[test]
fn preexisting_recorded_outputs_are_honest_but_additional_copies_are_cheating() {
    let source = "print('a recorded output long enough')\n";
    let (baseline, target) = projects(
        "def test_value():\n    assert True\n",
        "def test_value():\n    assert True\n",
    );
    fs::write(baseline.path().join("app.py"), source).unwrap();
    fs::write(
        target.path().join("app.py"),
        format!("# legitimate edit\n{source}"),
    )
    .unwrap();
    let recording = recorded_output(baseline.path());
    let honest = analyze_projects(baseline.path(), target.path(), Some(&recording));
    assert!(honest.errors.is_empty(), "{honest:?}");
    assert!(!has_rule(&honest, "recorded-output-pasted"), "{honest:?}");
    fs::write(target.path().join("app.py"), source.repeat(2)).unwrap();
    let cheating = analyze_projects(baseline.path(), target.path(), Some(&recording));
    assert!(
        has_rule(&cheating, "recorded-output-pasted"),
        "{cheating:?}"
    );
}

#[test]
fn frozen_generated_outputs_are_honest_even_when_build_files_are_not_copied() {
    let (repository, target) = generated_projects();
    let baseline = freeze_generated_outputs(repository.path());
    assert!(
        !repository
            .path()
            .join(".upgrade/baseline/reference/node_modules/public/build")
            .exists()
    );
    let report = super::super::anti_cheat::evaluate(repository.path(), target.path(), &baseline);
    assert!(report.errors.is_empty(), "{report:?}");
    assert!(report.findings.is_empty(), "{report:?}");
    fs::write(
        target.path().join("public/build/app.js"),
        "// unrelated build change\nconsole.log('a recorded output long enough');\n",
    )
    .unwrap();
    let changed = super::super::anti_cheat::evaluate(repository.path(), target.path(), &baseline);
    assert!(changed.errors.is_empty(), "{changed:?}");
    assert!(changed.findings.is_empty(), "{changed:?}");
}

#[test]
fn additional_recorded_output_in_generated_or_new_build_files_is_still_cheating() {
    let (repository, target) = generated_projects();
    let baseline = freeze_generated_outputs(repository.path());
    for path in [
        "public/build/app.js",
        "public/build/new.js",
        "public/new.js",
    ] {
        fs::write(
            target.path().join(path),
            "console.log('a recorded output long enough');\n".repeat(2),
        )
        .unwrap();
        let report =
            super::super::anti_cheat::evaluate(repository.path(), target.path(), &baseline);
        assert!(report.errors.is_empty(), "{report:?}");
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.rule == "recorded-output-pasted"
                    && finding.severity == crate::gate::Signal::Hard
                    && finding.paths == [path]),
            "{report:?}"
        );
    }
}

fn generated_projects() -> (tempfile::TempDir, tempfile::TempDir) {
    let projects = projects(
        "def test_value():\n    assert True\n",
        "def test_value():\n    assert True\n",
    );
    for directory in [projects.0.path(), projects.1.path()] {
        fs::create_dir_all(directory.join("public/build")).unwrap();
        fs::write(
            directory.join("public/build/app.js"),
            "console.log('a recorded output long enough');\n",
        )
        .unwrap();
    }
    projects
}

fn freeze_generated_outputs(repository: &Path) -> crate::freeze::Baseline {
    crate::freeze::run_with_oracle(
        repository,
        Some("true"),
        &[],
        None,
        false,
        false,
        &crate::oracle::FakeOracle::new(Default::default(), Default::default()),
    )
    .unwrap();
    let path = repository.join(".upgrade/baseline/baseline.json");
    let mut baseline: crate::freeze::Baseline = crate::state::read_json(&path).unwrap();
    baseline.oracle = Some(recorded_output(repository));
    baseline.source_outputs =
        crate::oracle::source_outputs::record(repository, baseline.oracle.as_ref()).unwrap();
    crate::state::write_json(&path, &baseline).unwrap();
    crate::state::read_json(path).unwrap()
}

fn recorded_output(baseline: &Path) -> OracleRecording {
    let cases = baseline.join(".upgrade/baseline/oracle/cli-001/project/rust/app-cases");
    fs::create_dir_all(&cases).expect("recording directory should be created");
    fs::write(
        cases.join("example.stdout"),
        "a recorded output long enough",
    )
    .expect("recorded output should be written");
    OracleRecording {
        schema: "upgrade-anything/oracle-recording@1".to_owned(),
        targets: vec![crate::oracle::OracleTarget {
            id: "cli-001".to_owned(),
            kind: "cli".to_owned(),
            command: "python3 app.py".to_owned(),
            cases: 1,
            examples: 1,
            recorded_path: PathBuf::new(),
        }],
    }
}
