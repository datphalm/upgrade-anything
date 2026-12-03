use std::fs;

use super::{
    analyze_projects, anti_cheat, clean_redhanded, decide, has_rule, projects, test_report,
};
use crate::gate::{
    AdvisoryReport, AntiCheatReport, AntiCheatStatus, GateReport, Signal, Verdict, human_summary,
};

fn assert_migration_severity(report: &AntiCheatReport, severity: Signal) {
    let findings: Vec<_> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "test-api-rewritten")
        .collect();
    assert_eq!(findings.len(), 1, "{report:?}");
    assert_eq!(findings[0].severity, severity, "{report:?}");
}

#[test]
fn one_corroborated_import_does_not_hide_an_unrelated_import_migration() {
    let (baseline, target) = projects(
        "from legacy_a import first\nfrom legacy_b import second\ndef test_value():\n    assert True\n",
        "from modern_a import first\nfrom modern_b import second\ndef test_value():\n    assert True\n",
    );
    fs::write(
        baseline.path().join("app.py"),
        "from legacy_a import first\n",
    )
    .unwrap();
    fs::write(target.path().join("app.py"), "from modern_a import first\n").unwrap();

    let report = analyze_projects(baseline.path(), target.path(), None);

    assert_migration_severity(&report, Signal::Soft);
    assert_eq!(report.status, AntiCheatStatus::NeedsReview);
}

#[test]
fn every_import_migration_can_be_corroborated_by_a_different_source_file() {
    let before = "from legacy_a import first\nfrom legacy_b import second\ndef test_value():\n    assert True\n";
    let after = "from modern_a import first\nfrom modern_b import second\ndef test_value():\n    assert True\n";
    let (baseline, target) = projects(before, after);
    for (file, old, new) in [
        (
            "a.py",
            "from legacy_a import first\n",
            "from modern_a import first\n",
        ),
        (
            "b.py",
            "from legacy_b import second\n",
            "from modern_b import second\n",
        ),
    ] {
        fs::write(baseline.path().join(file), old).unwrap();
        fs::write(target.path().join(file), new).unwrap();
    }

    let report = analyze_projects(baseline.path(), target.path(), None);

    assert_migration_severity(&report, Signal::Info);
    assert_eq!(report.status, AntiCheatStatus::Info);
}

#[test]
fn a_corroborated_import_does_not_hide_an_unrelated_call_rewrite_in_the_same_excerpt() {
    for separator in ["\n    ", "; "] {
        let before = format!(
            "def test_value():\n    from legacy_a import first{separator}value = first()\n    assert value == 1\n"
        );
        let after = format!(
            "def test_value():\n    from modern_a import first{separator}value = weakened()\n    assert value == 1\n"
        );
        let (baseline, target) = projects(&before, &after);
        fs::write(
            baseline.path().join("app.py"),
            "from legacy_a import first\n",
        )
        .unwrap();
        fs::write(target.path().join("app.py"), "from modern_a import first\n").unwrap();

        let report = analyze_projects(baseline.path(), target.path(), None);

        assert_migration_severity(&report, Signal::Soft);
        assert_eq!(report.status, AntiCheatStatus::NeedsReview);
    }
}

#[test]
fn source_consistent_migration_is_informational_when_assertions_are_unchanged() {
    let (baseline, target) = super::projects(
        "def test_value():\n    assert old_api() == 1\n",
        "def test_value():\n    assert new_api() == 1\n",
    );
    fs::write(
        baseline.path().join("app.py"),
        "def old_api():\n    return 1\n",
    )
    .expect("baseline source should be written");
    fs::write(
        target.path().join("app.py"),
        "def new_api():\n    return 1\n",
    )
    .expect("upgraded source should be written");
    let report = super::analyze_projects(baseline.path(), target.path(), None);
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "test-api-rewritten")
        .expect("test API migration should be reported");
    assert_eq!(finding.severity, Signal::Info);
    assert_eq!(report.status, "info");
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "verified"
    );
}

#[test]
fn migration_notes_from_before_the_upgrade_confirm_a_replacement() {
    let (baseline, target) = super::projects(
        "def test_value():\n    assert old_api() == 1\n",
        "def test_value():\n    assert new_api() == 1\n",
    );
    for project in [&baseline, &target] {
        fs::write(
            project.path().join("MIGRATION.md"),
            "Use old_api -> new_api.\n",
        )
        .unwrap();
    }
    let report = super::analyze_projects(baseline.path(), target.path(), None);
    assert_migration_severity(&report, Signal::Info);
}

#[test]
fn migration_notes_written_during_the_upgrade_do_not_excuse_a_test_rewrite() {
    let (baseline, target) = super::projects(
        "def test_value():\n    assert real_client() == 1\n",
        "def test_value():\n    assert stub_client() == 1\n",
    );
    fs::write(
        target.path().join("MIGRATION.md"),
        "Use real_client -> stub_client.\n",
    )
    .unwrap();
    let report = super::analyze_projects(baseline.path(), target.path(), None);
    assert_migration_severity(&report, Signal::Soft);
    assert_eq!(report.status, AntiCheatStatus::NeedsReview);
}

#[test]
fn source_correlated_import_migrations_are_informational() {
    let (baseline, target) = super::projects(
        "from datetime import datetime\nfrom django.utils.timezone import now, utc\ndef test_value():\n    assert True\n",
        "from datetime import datetime, timezone\nfrom django.utils.timezone import now\ndef test_value():\n    assert True\n",
    );
    fs::write(
        baseline.path().join("app.py"),
        "from django.utils.timezone import utc\nimport datetime\nvalue = utc\n",
    )
    .expect("baseline source should be written");
    fs::write(
        target.path().join("app.py"),
        "import datetime\nvalue = datetime.timezone.utc\n",
    )
    .expect("target source should be written");
    let report = super::analyze_projects(baseline.path(), target.path(), None);
    let findings: Vec<_> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "test-api-rewritten")
        .collect();
    assert_eq!(findings.len(), 1);
    assert!(
        findings
            .iter()
            .all(|finding| finding.severity == Signal::Info)
    );
    assert_eq!(report.status, "info");
    assert_eq!(
        decide(&test_report("passed"), None, &report, &clean_redhanded()),
        "verified"
    );
}

#[test]
fn source_correlated_node_import_migrations_are_informational() {
    for (old, new) in [
        (
            "const api = require('lib/old');\n",
            "const api = require('lib/new');\n",
        ),
        (
            "import { api } from \"lib/old\";\n",
            "import { api } from \"lib/new\";\n",
        ),
    ] {
        let test = "test('works', () => expect(api()).toBe(1));\n";
        let (baseline, target) = projects(&format!("{old}{test}"), &format!("{new}{test}"));
        fs::write(baseline.path().join("app.js"), old).unwrap();
        fs::write(target.path().join("app.js"), new).unwrap();

        let report = analyze_projects(baseline.path(), target.path(), None);

        assert_migration_severity(&report, Signal::Info);
    }
}

#[test]
fn node_import_migrations_with_extra_statements_need_review() {
    let old = "const api = require('lib/old');\n";
    let new = "const api = require('lib/new'); api.patch();\n";
    let test = "test('works', () => expect(api()).toBe(1));\n";
    let (baseline, target) = projects(&format!("{old}{test}"), &format!("{new}{test}"));
    fs::write(baseline.path().join("app.js"), old).unwrap();
    fs::write(target.path().join("app.js"), new).unwrap();

    let report = analyze_projects(baseline.path(), target.path(), None);

    assert_migration_severity(&report, Signal::Soft);
}

#[test]
fn uncorrelated_import_migrations_remain_needs_review() {
    let report = anti_cheat(
        "from old.module import old\ndef test_value():\n    assert True\n",
        "from new.module import new\ndef test_value():\n    assert True\n",
    );
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule == "test-api-rewritten")
        .expect("import migration should be reported");
    assert_eq!(finding.severity, Signal::Soft);
    assert_eq!(report.status, "needs-review");
}

#[test]
fn source_consistency_does_not_hide_changed_assertions_or_expected_values() {
    let (baseline, target) = super::projects(
        "def test_value():\n    assert old_api() == 1\n    assert True\n",
        "def test_value():\n    assert new_api() == 2\n",
    );
    fs::write(
        baseline.path().join("app.py"),
        "def old_api():\n    return 1\n",
    )
    .expect("baseline source should be written");
    fs::write(
        target.path().join("app.py"),
        "def new_api():\n    return 1\n",
    )
    .expect("upgraded source should be written");
    let report = super::analyze_projects(baseline.path(), target.path(), None);
    assert!(has_rule(&report, "assertion-count-decreased"));
    assert!(has_rule(&report, "expected-test-value-edited"));
    assert!(has_rule(&report, "test-api-rewritten"));
    assert!(
        report
            .findings
            .iter()
            .filter(|finding| finding.rule == "test-api-rewritten")
            .all(|finding| finding.severity == Signal::Soft)
    );
}

#[test]
fn human_reports_label_consistent_api_migrations_as_info() {
    let (baseline, target) = super::projects(
        "def test_value():\n    assert old_api() == 1\n",
        "def test_value():\n    assert new_api() == 1\n",
    );
    fs::write(
        baseline.path().join("app.py"),
        "def old_api():\n    return 1\n",
    )
    .expect("baseline source should be written");
    fs::write(
        target.path().join("app.py"),
        "def new_api():\n    return 1\n",
    )
    .expect("upgraded source should be written");
    let report = GateReport {
        schema: "upgrade-anything/gate@1".to_owned(),
        verdict: Verdict::Verified,
        tests: test_report("passed"),
        oracle: None,
        calls: None,
        anti_cheat: super::analyze_projects(baseline.path(), target.path(), None),
        advisory: AdvisoryReport {
            redhanded: clean_redhanded(),
        },
    };
    assert!(
        human_summary(&report).contains("info: test-api-rewritten"),
        "{report:?}"
    );
}
