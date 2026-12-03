mod anti_cheat;
mod assertion_edits;
mod ava;
mod hard;
mod identity;
mod migration;
mod review;
mod tap;
mod test_execution;
mod verdict;

use std::fs;
use std::path::Path;

use super::{
    AntiCheatReport, AntiCheatStatus, OracleReport, RedhandedReport, ReplayStatus, TestReport,
    TestStatus, Verdict,
};
use crate::freeze::inventory::snapshot;
use crate::oracle::OracleRecording;

fn projects(before: &str, after: &str) -> (tempfile::TempDir, tempfile::TempDir) {
    let baseline = tempfile::tempdir().expect("baseline directory should be available");
    let target = tempfile::tempdir().expect("target directory should be available");
    fs::write(baseline.path().join("test_example.py"), before)
        .expect("baseline test should be written");
    fs::write(target.path().join("test_example.py"), after).expect("target test should be written");
    if after.is_empty() {
        fs::remove_file(target.path().join("test_example.py"))
            .expect("deleted test should be removable");
    }
    (baseline, target)
}

fn analyze_projects(
    baseline: &Path,
    target: &Path,
    recording: Option<&OracleRecording>,
) -> AntiCheatReport {
    let before = snapshot(baseline).expect("baseline should be inventoried");
    let after = snapshot(target).expect("target should be inventoried");
    super::anti_cheat::analyze(baseline, baseline, target, &before, &after, recording, None)
}

fn anti_cheat(before: &str, after: &str) -> AntiCheatReport {
    let (baseline, target) = projects(before, after);
    analyze_projects(baseline.path(), target.path(), None)
}

/// The verdict without call replay. Tests pass a redhanded report to show that its
/// advisory findings never change the result.
pub(super) fn decide(
    tests: &TestReport,
    oracle: Option<&OracleReport>,
    anti_cheat: &AntiCheatReport,
    _redhanded: &RedhandedReport,
) -> Verdict {
    super::verdict::decide(tests, oracle, None, anti_cheat)
}

fn has_rule(report: &AntiCheatReport, rule: &str) -> bool {
    report.findings.iter().any(|finding| finding.rule == rule)
}

pub(super) fn test_report(status: &str) -> TestReport {
    TestReport {
        status: TestStatus::from_label(status),
        baseline_exit_code: Some(0),
        current_exit_code: Some(0),
        baseline_test_count: Some(1),
        current_test_count: Some(1),
        changed_tests: Vec::new(),
        output_tail: Vec::new(),
        errors: Vec::new(),
    }
}

pub(super) fn clean_anti_cheat() -> AntiCheatReport {
    AntiCheatReport {
        status: AntiCheatStatus::Clean,
        findings: Vec::new(),
        errors: Vec::new(),
    }
}

fn clean_redhanded() -> RedhandedReport {
    RedhandedReport {
        status: "unavailable".to_owned(),
        finding_count: 0,
        exit_code: None,
        findings: Vec::new(),
        errors: Vec::new(),
    }
}

fn oracle_report(status: &str) -> OracleReport {
    OracleReport {
        status: ReplayStatus::from_label(status),
        drifted: status == "drifted",
        targets: Vec::new(),
        errors: Vec::new(),
    }
}
