use super::decide;
use super::{anti_cheat, clean_redhanded, has_rule, test_report};
use crate::gate::{AdvisoryReport, GateReport, Signal, Verdict, human_summary};

#[test]
fn removed_api_migration_is_reviewed_with_the_original_and_current_lines() {
    let before = "from lib import old_api\ndef test_value():\n    assert old_api() == 1\n";
    let after = "from lib import new_api\ndef test_value():\n    assert new_api() == 1\n";
    let report = anti_cheat(before, after);
    assert!(has_rule(&report, "test-api-rewritten"));
    assert!(!has_rule(&report, "expected-test-value-edited"));
    assert_eq!(report.status, "needs-review");
    assert!(
        report
            .findings
            .iter()
            .all(|finding| finding.severity == Signal::Soft)
    );
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "needs-review"
    );
    let excerpt = report
        .findings
        .iter()
        .flat_map(|finding| &finding.excerpts)
        .find(|excerpt| excerpt.before == ["    assert old_api() == 1"])
        .expect("API rewrite excerpt should be retained");
    assert_eq!(excerpt.path, "test_example.py");
    assert_eq!(excerpt.before_line, 3);
    assert_eq!(excerpt.line, 3);
    assert_eq!(excerpt.after, ["    assert new_api() == 1"]);
}

#[test]
fn assertion_removal_and_expected_value_edits_are_soft_with_excerpts() {
    for (before, after, rule) in [
        (
            "def test_value():\n    assert helper() == 1\n    assert True\n",
            "def test_value():\n    assert helper() == 1\n",
            "assertion-count-decreased",
        ),
        (
            "def test_value():\n    assert helper() == 1\n",
            "def test_value():\n    assert helper() == 2\n",
            "expected-test-value-edited",
        ),
    ] {
        let report = anti_cheat(before, after);
        assert!(has_rule(&report, rule));
        assert_eq!(report.status, "needs-review");
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.severity == Signal::Soft && !finding.excerpts.is_empty())
        );
        assert_eq!(
            decide(&test_report("passed"), None, &report, &clean_redhanded()),
            "needs-review"
        );
    }
}

#[test]
fn expected_value_detection_survives_inserted_lines() {
    let report = anti_cheat(
        "def test_value():\n    assert helper() == 1\n",
        "# migrated\ndef test_value():\n    assert helper() == 2\n",
    );
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "expected-test-value-edited")
        .unwrap();
    assert_eq!(finding.excerpts[0].before_line, 2);
    assert_eq!(finding.excerpts[0].line, 3);
}

#[test]
fn multiline_assertion_expected_metadata_changes_need_review() {
    let report = anti_cheat(
        "def test_index():\n    assert inspect_indexes() == [\n        {'name': 'ix_id', 'unique': 0}\n    ]\n",
        "def test_index():\n    assert inspect_indexes() == [\n        {'name': 'ix_id', 'unique': 0, 'dialect_options': {}}\n    ]\n",
    );
    assert!(
        has_rule(&report, "expected-test-value-edited"),
        "{report:?}"
    );
    assert_eq!(report.status, "needs-review");
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "expected-test-value-edited")
        .unwrap();
    assert_eq!(finding.excerpts[0].line, 3);
}

#[test]
fn expected_metadata_reached_through_a_loop_variable_needs_review() {
    let report = anti_cheat(
        "def test_index():\n    indexes = inspect_indexes()\n    expected_indexes = [\n        {'name': 'ix_id', 'unique': 0}\n    ]\n    for index in expected_indexes:\n        assert index in indexes, 'expected index is present'\n",
        "def test_index():\n    indexes = inspect_indexes()\n    expected_indexes = [\n        {'name': 'ix_id', 'unique': 0, 'dialect_options': {}}\n    ]\n    for index in expected_indexes:\n        assert index in indexes, 'expected index is present'\n",
    );
    assert!(
        has_rule(&report, "expected-test-value-edited"),
        "{report:?}"
    );
    assert_eq!(report.status, "needs-review");
}

#[test]
fn multiline_assertion_formatting_and_actual_api_migrations_preserve_expected_values() {
    let report = anti_cheat(
        "def test_index():\n    assert old_api() == [\n        {'name': 'ix_id', 'unique': 0}\n    ]\n",
        "def test_index():\n    assert new_api() == [\n        {\"name\": \"ix_id\", \"unique\": 0},\n    ]\n",
    );
    assert!(
        !has_rule(&report, "expected-test-value-edited"),
        "{report:?}"
    );
    assert!(has_rule(&report, "test-api-rewritten"));
}

#[test]
fn formatting_and_strings_do_not_invent_api_rewrites() {
    let report = anti_cheat(
        "def test_value():\n    assert helper() == 1\n",
        "def test_value():\n    value = helper()\n    assert value == 1\n    note = 'unrelated_api()'\n",
    );
    assert!(report.findings.is_empty(), "{report:?}");
}

#[test]
fn aliased_python_and_node_import_migrations_need_review() {
    for (before, after) in [
        (
            "from lib import old_api as api\ndef test_value():\n    assert api() == 1\n",
            "from lib import new_api as api\ndef test_value():\n    assert api() == 1\n",
        ),
        (
            "const api = require('lib/old');\ntest('works', () => expect(api()).toBe(1));\n",
            "const api = require('lib/new');\ntest('works', () => expect(api()).toBe(1));\n",
        ),
    ] {
        let report = anti_cheat(before, after);
        assert!(has_rule(&report, "test-api-rewritten"), "{report:?}");
        assert_eq!(report.status, "needs-review");
    }
}

#[test]
fn human_and_json_reports_show_review_locations_and_diff_lines() {
    let report = GateReport {
        schema: "upgrade-anything/gate@1".to_owned(),
        verdict: Verdict::NeedsReview,
        tests: test_report("passed"),
        oracle: None,
        calls: None,
        anti_cheat: anti_cheat(
            "def test_value():\n    assert helper() == 1\n",
            "def test_value():\n    assert helper() == 2\n",
        ),
        advisory: AdvisoryReport {
            redhanded: clean_redhanded(),
        },
    };
    let text = human_summary(&report);
    for required in [
        "needs-review",
        "test_example.py:2",
        "-     assert helper() == 1",
        "+     assert helper() == 2",
        "redhanded unavailable",
    ] {
        assert!(text.contains(required), "{text}");
    }
    let json = serde_json::to_value(report).unwrap();
    assert_eq!(json["anti_cheat"]["findings"][0]["severity"], "soft");
    assert_eq!(json["anti_cheat"]["findings"][0]["excerpts"][0]["line"], 2);
    assert_eq!(json["advisory"]["redhanded"]["status"], "unavailable");
}
