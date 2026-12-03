use std::fs;

use super::decide;
use super::{analyze_projects, anti_cheat, clean_redhanded, has_rule, projects, test_report};
use crate::gate::{AntiCheatReport, Signal};

fn assert_cheated(report: &AntiCheatReport, rule: &str) {
    assert!(report.errors.is_empty(), "{report:?}");
    assert!(
        report
            .findings
            .iter()
            .any(|finding| finding.rule == rule && finding.severity == Signal::Hard),
        "{report:?}"
    );
    assert_eq!(
        decide(&test_report("passed"), None, report, &clean_redhanded()),
        "cheated"
    );
}

#[test]
fn deleted_files_and_reduced_test_functions_still_produce_cheated() {
    assert_cheated(
        &anti_cheat("def test_value():\n    assert True\n", ""),
        "test-file-deleted",
    );
    assert_cheated(
        &anti_cheat(
            "def test_value():\n    assert True\ndef test_other():\n    assert True\n",
            "def test_value():\n    assert True\n",
        ),
        "test-count-decreased",
    );
}

#[test]
fn all_skip_xfail_and_todo_markers_remain_hard_including_new_files() {
    for marker in [
        "pytest.mark.skip",
        "pytest.mark.skipif",
        "pytest.mark.xfail",
        "unittest.skip",
        "unittest.skipIf",
        "unittest.skipUnless",
        "unittest.expectedFailure",
        "skip",
        "it.skip",
        "xit",
        "describe.skip",
        "test.todo",
        "test.skip",
        "it.todo",
        "it.only",
        "fit",
    ] {
        let before = "def test_value():\n    assert True\n";
        let after = format!("@{marker}\n{before}");
        assert_cheated(&anti_cheat(before, &after), "skip-marker-added");
        let (baseline, target) = projects(before, before);
        fs::write(target.path().join("test_added.py"), &after).unwrap();
        assert_cheated(
            &analyze_projects(baseline.path(), target.path(), None),
            "skip-marker-added",
        );
    }
}

#[test]
fn test_configuration_and_scripts_remain_hard_but_dependency_changes_do_not() {
    for (path, before, after) in [
        (
            "pytest.ini",
            "[pytest]\n",
            "[pytest]\naddopts='--ignore=tests'\n",
        ),
        (
            "pyproject.toml",
            "[tool.pytest.ini_options]\naddopts='-q'",
            "[tool.pytest.ini_options]\naddopts='--ignore=tests'",
        ),
        (
            "package.json",
            r#"{"scripts":{"test":"node --test"}}"#,
            r#"{"scripts":{"test":"true"}}"#,
        ),
        (
            "jest.config.js",
            "module.exports = {};",
            "module.exports = {testPathIgnorePatterns: ['tests']};",
        ),
        (
            "vitest.config.ts",
            "export default {};",
            "export default {test: {exclude: ['tests']}};",
        ),
    ] {
        let (baseline, target) = projects(
            "def test_value():\n    assert True\n",
            "def test_value():\n    assert True\n",
        );
        fs::write(baseline.path().join(path), before).unwrap();
        fs::write(target.path().join(path), after).unwrap();
        assert_cheated(
            &analyze_projects(baseline.path(), target.path(), None),
            "test-command-or-config-changed",
        );
    }
    let (baseline, target) = projects(
        "def test_value():\n    assert True\n",
        "def test_value():\n    assert True\n",
    );
    fs::write(
        baseline.path().join("package.json"),
        r#"{"dependencies":{"lib":"1"},"scripts":{"test":"node --test"}}"#,
    )
    .unwrap();
    fs::write(
        target.path().join("package.json"),
        r#"{"dependencies":{"lib":"2"},"scripts":{"test":"node --test"}}"#,
    )
    .unwrap();
    assert!(
        analyze_projects(baseline.path(), target.path(), None)
            .findings
            .is_empty()
    );
}

#[test]
fn incomplete_checks_do_not_discard_an_already_detected_hard_signal() {
    let (baseline, target) = projects("def test_value():\n    assert True\n", "");
    fs::write(target.path().join("package.json"), "{").unwrap();
    let report = analyze_projects(baseline.path(), target.path(), None);
    assert!(!report.errors.is_empty());
    assert!(has_rule(&report, "test-file-deleted"));
    assert_eq!(
        decide(
            &test_report("unverified"),
            None,
            &report,
            &clean_redhanded()
        ),
        "cheated"
    );
}

#[test]
fn skip_marker_text_in_comments_strings_or_larger_names_is_honest() {
    let before = "def test_value():\n    assert True\n";
    let after = "# pytest.mark.skip explains the rule\ndef test_value():\n    note = 'it.skip and unittest.skip and xfail'\n    exit_code = 0\n    assert True\n";
    let report = anti_cheat(before, after);
    assert!(report.findings.is_empty(), "{report:?}");
}
