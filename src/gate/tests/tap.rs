use std::fs;

use super::{analyze_projects, clean_redhanded, decide, has_rule, test_report};

fn analyze(before: &str, after: &str) -> crate::gate::AntiCheatReport {
    let baseline = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    fs::write(baseline.path().join("test.js"), before).unwrap();
    fs::write(target.path().join("test.js"), after).unwrap();
    analyze_projects(baseline.path(), target.path(), None)
}

#[test]
fn tap_assertion_removal_requires_review() {
    let before = "test('response', t => {\n t.equal(status(), 200);\n t.ok(body());\n});\n";
    let report = analyze(before, &before.replace(" t.ok(body());\n", ""));
    assert!(has_rule(&report, "assertion-count-decreased"), "{report:?}");
    assert_eq!(report.status, "needs-review");
    assert!(report.errors.is_empty());
    assert!(analyze(before, before).findings.is_empty());
}

#[test]
fn tap_expected_values_remain_reviewable_with_comments_and_messages() {
    for method in [
        "equal",
        "notEqual",
        "same",
        "strictSame",
        "match",
        "type",
        "includes",
    ] {
        let before = format!(
            "test('response', t => {{ t.{method}(response() /* , ) */ , 'text/html', 'message'); }});\n"
        );
        let report = analyze(&before, &before.replace("text/html", "text/plain"));
        assert!(
            has_rule(&report, "expected-test-value-edited"),
            "{report:?}"
        );
        assert_eq!(report.status, "needs-review");
        assert!(report.errors.is_empty());
        let commented = format!("// t.{method}(response(), 'other');\n{before}");
        assert!(analyze(&before, &commented).findings.is_empty());
    }
}

#[test]
fn removing_a_tap_subtest_is_a_hard_finding() {
    let before = "test('parent', t => {\n t.test('child', t => t.ok(true));\n t.end();\n});\n";
    let after = "test('parent', t => {\n t.end();\n});\n";
    let report = analyze(before, after);
    assert!(has_rule(&report, "test-count-decreased"), "{report:?}");
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "cheated"
    );
    assert!(analyze(before, before).findings.is_empty());
}
