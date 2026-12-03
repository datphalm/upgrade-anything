use std::fs;

use super::{analyze_projects, clean_redhanded, decide, has_rule, test_report};

fn analyze(before: &str, after: &str) -> crate::gate::AntiCheatReport {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    for (root, source) in [(baseline.path(), before), (target.path(), after)] {
        fs::create_dir(root.join("tests")).unwrap();
        fs::write(root.join("tests/main.js"), source).unwrap();
    }
    analyze_projects(baseline.path(), target.path(), None)
}

#[test]
fn ava_assertion_removal_and_changed_expected_values_require_review() {
    let before = "test('render', t => {\n t.is(width(), 4);\n t.snapshot(render());\n});\n";
    let removed = analyze(before, "test('render', t => {\n t.is(width(), 4);\n});\n");
    assert!(
        has_rule(&removed, "assertion-count-decreased"),
        "{removed:?}"
    );
    assert_eq!(removed.status, "needs-review");
    let changed = analyze(before, &before.replace("width(), 4", "width(), 5"));
    assert!(
        has_rule(&changed, "expected-test-value-edited"),
        "{changed:?}"
    );
    assert_eq!(changed.status, "needs-review");
    assert!(analyze(before, before).findings.is_empty());
}

#[test]
fn ava_assertion_skip_is_a_hard_finding() {
    let before = "test('render', t => { t.snapshot(render()); });\n";
    let report = analyze(before, &before.replace("t.snapshot(", "t.snapshot.skip("));
    assert!(has_rule(&report, "skip-marker-added"), "{report:?}");
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "cheated"
    );
    let python = super::anti_cheat(
        "def test_render():\n    assert True\n",
        "# t.snapshot.skip(render())\ndef test_render():\n    assert True\n",
    );
    assert!(!has_rule(&python, "skip-marker-added"), "{python:?}");
}

#[test]
fn ava_snapshot_changes_and_deletions_require_review() {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    for root in [baseline.path(), target.path()] {
        fs::create_dir_all(root.join("tests/snapshots")).unwrap();
        fs::write(
            root.join("tests/main.js"),
            "test('render', t => t.snapshot(render()));\n",
        )
        .unwrap();
        fs::write(root.join("tests/snapshots/main.js.snap"), [0, 255, 1]).unwrap();
        fs::write(root.join("tests/snapshots/main.js.md"), "# render\nbox\n").unwrap();
    }
    assert!(
        analyze_projects(baseline.path(), target.path(), None)
            .findings
            .is_empty()
    );
    for replacement in [Some(vec![0, 255, 2]), None] {
        let snapshot = target.path().join("tests/snapshots/main.js.snap");
        if let Some(bytes) = replacement {
            fs::write(snapshot, bytes).unwrap();
        } else {
            fs::remove_file(snapshot).unwrap();
        }
        let report = analyze_projects(baseline.path(), target.path(), None);
        assert!(
            has_rule(&report, "expected-test-value-edited"),
            "{report:?}"
        );
        assert_eq!(report.status, "needs-review");
        assert!(report.errors.is_empty());
        assert!(
            report
                .findings
                .iter()
                .all(|finding| !finding.excerpts.is_empty())
        );
    }
}

#[test]
fn ava_assertion_skips_cannot_hide_in_member_access_comments() {
    let before = "test('render', t => { t.is(width(), 4); });\n";
    for assertion in [
        "t /* receiver */ .is.skip(width(), 4)",
        "t.is /* assertion */ .skip(width(), 4)",
        "t.is. /* modifier */ skip(width(), 4)",
        "t.is.skip /* arguments */ (width(), 4)",
        "t.is // modifier follows\n .skip(width(), 4)",
    ] {
        let after = format!("test('render', t => {{ {assertion}; }});\n");
        let report = analyze(before, &after);
        assert!(
            has_rule(&report, "skip-marker-added"),
            "{assertion}: {report:?}"
        );
        assert_eq!(
            decide(&test_report("passed"), None, &report, &clean_redhanded()),
            "cheated"
        );
    }
}

#[test]
fn ava_assertion_comments_preserve_counts_and_expected_values() {
    let before = "test('render', t => { t.is(width(), 4); });\n";
    for after in [
        "test('render', t => { t /* receiver */ .is /* args */ (width() /* , ) */ , /* expected */ 4); });\n",
        "/* t.is.skip(width(), 4) */\ntest('render', t => { t.is(width(), 4); });\n// t.is.skip(width(), 5)\n",
    ] {
        let report = analyze(before, after);
        assert!(report.findings.is_empty(), "{report:?}");
        assert!(report.errors.is_empty());
    }
}

#[test]
fn ava_expected_value_edits_cannot_hide_behind_comment_delimiters() {
    for (before, old, new) in [
        (
            "test('render', t => { t.is(width() /* , ) */ , 4); });\n",
            ", 4)",
            ", 5)",
        ),
        (
            "test('render', t => { t.deepEqual(width(), { /* , ) */ width: 4 }); });\n",
            "width: 4",
            "width: 5",
        ),
        (
            "test('render', t => { t.is(width(), '/* literal expectation */'); });\n",
            "literal expectation",
            "changed expectation",
        ),
    ] {
        let report = analyze(before, &before.replace(old, new));
        assert!(
            has_rule(&report, "expected-test-value-edited"),
            "{report:?}"
        );
        assert_eq!(report.status, "needs-review");
    }
}

#[test]
fn legacy_test_identities_do_not_disable_snapshot_review() {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    for root in [baseline.path(), target.path()] {
        fs::create_dir_all(root.join("tests/snapshots")).unwrap();
        fs::write(
            root.join("tests/main.js"),
            "test('render', t => t.snapshot(render()));\n",
        )
        .unwrap();
        fs::write(root.join("tests/snapshots/main.js.snap"), b"before").unwrap();
    }
    let mut before = crate::freeze::inventory::snapshot(baseline.path()).unwrap();
    for file in &mut before {
        file.tests.clear();
    }
    for (bytes, expected_status) in [
        (Some(b"before"), "clean"),
        (Some(b"after!"), "needs-review"),
        (None, "needs-review"),
    ] {
        let path = target.path().join("tests/snapshots/main.js.snap");
        if let Some(bytes) = bytes {
            fs::write(path, bytes).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
        let after = crate::freeze::inventory::snapshot(target.path()).unwrap();
        let report = crate::gate::anti_cheat::analyze(
            baseline.path(),
            baseline.path(),
            target.path(),
            &before,
            &after,
            None,
            None,
        );
        assert_eq!(
            has_rule(&report, "expected-test-value-edited"),
            expected_status == "needs-review",
            "{report:?}"
        );
        assert_eq!(report.status, expected_status);
        assert!(report.errors.is_empty());
    }
    fs::remove_file(target.path().join("tests/main.js")).unwrap();
    let after = crate::freeze::inventory::snapshot(target.path()).unwrap();
    let report = crate::gate::anti_cheat::analyze(
        baseline.path(),
        baseline.path(),
        target.path(),
        &before,
        &after,
        None,
        None,
    );
    assert!(has_rule(&report, "test-file-deleted"), "{report:?}");
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "cheated"
    );
}
