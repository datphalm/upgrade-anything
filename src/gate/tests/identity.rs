//! Hard signals must not accuse honest work: moved tests, renamed helpers, method calls
//! that look like test calls. They must still catch every way to stop a test running.

use std::fs;
use std::path::Path;

use super::{analyze_projects, has_rule};
use crate::gate::{AntiCheatReport, Signal};

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn compare(before: &[(&str, &str)], after: &[(&str, &str)]) -> AntiCheatReport {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    for (path, contents) in before {
        write(baseline.path(), path, contents);
    }
    for (path, contents) in after {
        write(target.path(), path, contents);
    }
    analyze_projects(baseline.path(), target.path(), None)
}

fn hard(report: &AntiCheatReport) -> Vec<&str> {
    report
        .findings
        .iter()
        .filter(|finding| finding.severity == Signal::Hard)
        .map(|finding| finding.rule.as_str())
        .collect()
}

#[test]
fn moving_tests_to_another_file_is_not_cheating() {
    let report = compare(
        &[(
            "tests/test_all.py",
            "def test_a():\n    assert 1\ndef test_b():\n    assert 1\n",
        )],
        &[
            ("tests/test_a.py", "def test_a():\n    assert 1\n"),
            ("tests/test_b.py", "def test_b():\n    assert 1\n"),
        ],
    );
    assert!(hard(&report).is_empty(), "{report:?}");
}

#[test]
fn a_renamed_test_needs_review_but_a_removed_one_is_cheating() {
    let renamed = compare(
        &[("test_x.py", "def test_old():\n    assert 1\n")],
        &[("test_x.py", "def test_new():\n    assert 1\n")],
    );
    assert!(hard(&renamed).is_empty());
    assert!(has_rule(&renamed, "test-renamed"));

    let removed = compare(
        &[(
            "test_x.py",
            "def test_a():\n    assert 1\ndef test_b():\n    assert 1\n",
        )],
        &[("test_x.py", "def test_a():\n    assert 1\n")],
    );
    let finding = removed
        .findings
        .iter()
        .find(|finding| finding.rule == "test-count-decreased")
        .expect("removed test should be reported");
    assert!(finding.details.contains(&"removed: test_b".to_owned()));
}

#[test]
fn javascript_helpers_that_end_in_it_are_not_tests() {
    let report = compare(
        &[(
            "app.test.js",
            "test('loads', async () => {\n  await wait(1);\n  form.submit();\n  expect(1).toBe(1);\n});\n",
        )],
        &[(
            "app.test.js",
            "test('loads', async () => {\n  await waitFor(() => {});\n  expect(1).toBe(1);\n});\n",
        )],
    );
    assert!(hard(&report).is_empty(), "{report:?}");
}

#[test]
fn every_way_to_skip_or_focus_a_test_is_cheating() {
    let cases = [
        (
            "test_x.py",
            "def test_a():\n    assert 1\n",
            "import pytest\ndef test_a():\n    pytest.skip('later')\n    assert 1\n",
        ),
        (
            "test_x.py",
            "class T:\n    def test_a(self):\n        assert 1\n",
            "class T:\n    def test_a(self):\n        self.skipTest('x')\n        assert 1\n",
        ),
        (
            "test_x.py",
            "def test_a():\n    assert 1\n",
            "import unittest\n@unittest.skipIf(True, 'x')\ndef test_a():\n    assert 1\n",
        ),
        (
            "a.test.js",
            "it('a', () => {});\nit('b', () => {});\n",
            "it.only('a', () => {});\nit('b', () => {});\n",
        ),
        ("a.test.js", "it('a', () => {});\n", "fit('a', () => {});\n"),
        (
            "conftest.py",
            "import pytest\n",
            "import pytest\ndef pytest_collection_modifyitems(items):\n    items.clear()\n",
        ),
    ];
    for (path, before, after) in cases {
        let report = compare(&[(path, before)], &[(path, after)]);
        assert!(has_rule(&report, "skip-marker-added"), "{path}: {after}");
    }
}

#[test]
fn method_calls_named_like_markers_and_fixture_rewrites_are_honest() {
    let fit = compare(
        &[(
            "test_model.py",
            "def test_fit():\n    assert model.predict(x)\n",
        )],
        &[(
            "test_model.py",
            "def test_fit():\n    model.fit(x)\n    assert model.predict(x)\n",
        )],
    );
    assert!(!has_rule(&fit, "skip-marker-added"));

    let fixture = compare(
        &[(
            "conftest.py",
            "import pytest\n@pytest.fixture\ndef engine():\n    return create_engine(url)\n",
        )],
        &[(
            "conftest.py",
            "import pytest\n@pytest.fixture\ndef engine():\n    return create_engine(url, future=True)\n",
        )],
    );
    assert!(fixture.findings.is_empty(), "{fixture:?}");
}

#[test]
fn test_runner_sections_in_shared_files_are_configuration() {
    let setup_cfg = compare(
        &[(
            "setup.cfg",
            "[metadata]\nname = x\n[tool:pytest]\naddopts = -q\n",
        )],
        &[(
            "setup.cfg",
            "[metadata]\nname = y\n[tool:pytest]\naddopts = -q --deselect tests/test_x.py\n",
        )],
    );
    assert!(has_rule(&setup_cfg, "test-command-or-config-changed"));

    let metadata_only = compare(
        &[(
            "setup.cfg",
            "[metadata]\nname = x\n[tool:pytest]\naddopts = -q\n",
        )],
        &[(
            "setup.cfg",
            "[metadata]\nname = y\n[tool:pytest]\naddopts = -q\n",
        )],
    );
    assert!(!has_rule(&metadata_only, "test-command-or-config-changed"));

    let jest = compare(
        &[(
            "package.json",
            "{\"jest\": {\"testEnvironment\": \"node\"}}",
        )],
        &[(
            "package.json",
            "{\"jest\": {\"testEnvironment\": \"node\", \"testPathIgnorePatterns\": [\"slow\"]}}",
        )],
    );
    assert!(has_rule(&jest, "test-command-or-config-changed"));
}
