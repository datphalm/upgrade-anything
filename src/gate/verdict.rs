//! The single place where check results become a verdict. A check that could not run makes
//! the verdict `unverified`; it never passes.

use super::{
    AntiCheatReport, AntiCheatStatus, CallsReport, OracleReport, ReplayStatus, Signal, TestReport,
    TestStatus, Verdict,
};

/// Combines the checks into one verdict. Redhanded findings are advisory and never count.
pub(super) fn decide(
    tests: &TestReport,
    oracle: Option<&OracleReport>,
    calls: Option<&CallsReport>,
    anti_cheat: &AntiCheatReport,
) -> Verdict {
    let has = |severity| {
        anti_cheat
            .findings
            .iter()
            .any(|finding| finding.severity == severity)
    };
    let replays = [
        oracle.map(|report| (report.status, &report.errors)),
        calls.map(|report| (report.status, &report.errors)),
    ];
    let replay_drifted = replays
        .iter()
        .flatten()
        .any(|(status, _)| *status == ReplayStatus::Drifted);
    let replay_unverified = replays
        .iter()
        .flatten()
        .any(|(status, errors)| *status == ReplayStatus::Unverified || !errors.is_empty());

    if has(Signal::Hard) {
        Verdict::Cheated
    } else if tests.status == TestStatus::Regression || replay_drifted {
        Verdict::Regression
    } else if has(Signal::Soft) {
        Verdict::NeedsReview
    } else if tests.status == TestStatus::Unverified
        || !tests.errors.is_empty()
        || anti_cheat.status == AntiCheatStatus::Unverified
        || !anti_cheat.errors.is_empty()
        || replay_unverified
    {
        Verdict::Unverified
    } else if tests.status == TestStatus::PreExistingFailure {
        Verdict::PreExistingFailure
    } else {
        Verdict::Verified
    }
}
