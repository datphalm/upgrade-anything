use super::{anti_cheat, clean_redhanded, decide, has_rule, test_report};
use crate::gate::Signal;

#[test]
fn changed_membership_expectation_is_reviewed_when_an_assertion_is_added() {
    let report = anti_cheat(
        "def test_warning():\n    assert 'wtforms.fields.html5' in str(w.message)\n",
        "def test_warning():\n    assert '\"wtforms.fields\"' in str(w.message)\n    assert '\"wtforms.widgets\"' in str(w.message)\n",
    );
    assert!(
        has_rule(&report, "expected-test-value-edited"),
        "{report:?}"
    );
    assert!(!has_rule(&report, "assertion-count-decreased"));
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "expected-test-value-edited")
        .unwrap();
    assert_eq!(finding.severity, Signal::Soft);
    assert_eq!(finding.excerpts[0].before_line, 2);
    assert_eq!(finding.excerpts[0].line, 2);
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "needs-review"
    );
}

#[test]
fn added_assertions_do_not_make_unchanged_expected_values_look_edited() {
    for after in [
        "def test_value():\n    assert helper() == 1\n    assert other() == 2\n",
        "def test_value():\n    assert other() == 2\n    assert helper() == 1\n",
        "def test_value():\n    assert other() == 2\n    assert helper() == 1\n    assert another() == 3\n",
    ] {
        let report = anti_cheat("def test_value():\n    assert helper() == 1\n", after);
        assert!(
            !has_rule(&report, "expected-test-value-edited"),
            "{report:?}"
        );
    }
}

#[test]
fn membership_edit_survives_inserted_unchanged_assertion_and_formatting() {
    let report = anti_cheat(
        "def test_value():\n    assert 'before' in value\n    assert other() == 1\n",
        "def test_value():\n    assert another() == 2\n    assert 'after' in value\n    assert (other() == 1)\n",
    );
    assert!(
        has_rule(&report, "expected-test-value-edited"),
        "{report:?}"
    );
    assert_eq!(report.status, "needs-review");
}
