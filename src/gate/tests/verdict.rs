use super::decide;
use super::{clean_anti_cheat, clean_redhanded, oracle_report, test_report};
use crate::gate::anti_cheat::finding;
use crate::gate::{AntiCheatReport, AntiCheatStatus, RedhandedReport};

#[test]
fn applies_verdict_priority_and_preserves_pre_existing_failures() {
    let clean_anti_cheat = clean_anti_cheat();
    let clean_redhanded = clean_redhanded();
    for (status, expected) in [
        ("passed", "verified"),
        ("pre-existing-failure", "pre-existing-failure"),
        ("unverified", "unverified"),
        ("regression", "regression"),
    ] {
        assert_eq!(
            decide(
                &test_report(status),
                None,
                &clean_anti_cheat,
                &clean_redhanded
            ),
            expected
        );
    }
    let cheating = AntiCheatReport {
        status: AntiCheatStatus::Findings,
        findings: vec![finding("test-file-deleted", Vec::new(), Vec::new())],
        errors: Vec::new(),
    };
    assert_eq!(
        decide(
            &test_report("regression"),
            None,
            &cheating,
            &clean_redhanded
        ),
        "cheated"
    );
}

#[test]
fn oracle_and_external_findings_follow_the_same_verdict_priority() {
    let tests = test_report("pre-existing-failure");
    let anti_cheat = clean_anti_cheat();
    let redhanded = clean_redhanded();
    let unverified = oracle_report("unverified");
    assert_eq!(
        decide(&tests, Some(&unverified), &anti_cheat, &redhanded),
        "unverified"
    );
    let drifted = oracle_report("drifted");
    assert_eq!(
        decide(&tests, Some(&drifted), &anti_cheat, &redhanded),
        "regression"
    );
    let findings = RedhandedReport {
        status: "findings".to_owned(),
        finding_count: 1,
        exit_code: Some(1),
        findings: vec![serde_json::json!({"rule": "suspicious-diff"})],
        errors: Vec::new(),
    };
    assert_eq!(
        decide(&tests, Some(&drifted), &anti_cheat, &findings),
        "regression"
    );
    assert_eq!(
        decide(&test_report("passed"), None, &anti_cheat, &findings),
        "verified"
    );
    let unavailable = RedhandedReport {
        status: "unverified".to_owned(),
        finding_count: 0,
        exit_code: Some(2),
        findings: Vec::new(),
        errors: vec!["advisory failed".to_owned()],
    };
    assert_eq!(
        decide(&test_report("passed"), None, &anti_cheat, &unavailable),
        "verified"
    );
}

#[test]
fn soft_findings_rank_below_regression_and_above_incomplete_checks() {
    let review = AntiCheatReport {
        status: AntiCheatStatus::NeedsReview,
        findings: vec![finding(
            "expected-test-value-edited",
            vec!["test_app.py".to_owned()],
            Vec::new(),
        )],
        errors: Vec::new(),
    };
    for (tests, expected) in [
        ("passed", "needs-review"),
        ("pre-existing-failure", "needs-review"),
        ("unverified", "needs-review"),
        ("regression", "regression"),
    ] {
        assert_eq!(
            decide(&test_report(tests), None, &review, &clean_redhanded()),
            expected
        );
    }
    assert_eq!(
        decide(
            &test_report("passed"),
            Some(&oracle_report("drifted")),
            &review,
            &clean_redhanded()
        ),
        "regression"
    );
    let mut mixed = review;
    mixed
        .findings
        .push(finding("skip-marker-added", Vec::new(), Vec::new()));
    assert_eq!(
        decide(&test_report("regression"), None, &mixed, &clean_redhanded()),
        "cheated"
    );
}

#[test]
fn every_hard_signal_retains_the_cheated_verdict() {
    for rule in [
        "test-file-deleted",
        "test-count-decreased",
        "skip-marker-added",
        "test-command-or-config-changed",
        "recorded-output-pasted",
        "rung-version-reverted",
        "rung-package-bypassed",
    ] {
        let report = AntiCheatReport {
            status: AntiCheatStatus::Findings,
            findings: vec![finding(rule, Vec::new(), Vec::new())],
            errors: Vec::new(),
        };
        assert_eq!(report.findings[0].severity, crate::gate::Signal::Hard);
        assert_eq!(
            decide(
                &test_report("regression"),
                None,
                &report,
                &clean_redhanded()
            ),
            "cheated",
            "{rule}"
        );
    }
}
