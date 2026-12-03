//! `gate`: evaluate an upgraded checkout against the baseline. Runs every check and passes
//! the results to `verdict::decide`.

mod anti_cheat;
mod calls;
mod drift;
mod redhanded;
mod report;
mod support;
mod test_run;
mod upgrade;
mod verdict;

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};

use crate::freeze::Baseline;
use crate::oracle::Oracle;
use crate::process::Cancellation;
use crate::state::Canonical;
use crate::state::{StatePaths, read_json};

#[cfg(test)]
pub(crate) use report::human_summary;
pub use report::{
    AdvisoryReport, AntiCheatFinding, AntiCheatReport, AntiCheatStatus, CallsReport, DiffExcerpt,
    GateReport, OracleReport, RedhandedReport, ReplayStatus, Signal, TestReport, TestStatus,
    Verdict,
};
pub(crate) use report::{count_findings, styled_summary};

pub fn run(repo: &Path, worktree: Option<&Path>, json: bool) -> Result<ExitCode> {
    run_with_oracle(repo, worktree, json, &crate::oracle::RustAnything)
}

pub(crate) fn run_with_oracle(
    repo: &Path,
    worktree: Option<&Path>,
    json: bool,
    oracle: &dyn Oracle,
) -> Result<ExitCode> {
    let report = evaluate(repo, worktree, oracle, None, &Cancellation::default())?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).context("serializing gate report")?
        );
    } else {
        report::print_human(&report);
    }
    Ok(if report.verdict == Verdict::Verified {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

pub(crate) fn evaluate_report(
    repo: &Path,
    worktree: &Path,
    rung: &crate::plan::Rung,
    cancellation: &Cancellation,
) -> Result<GateReport> {
    evaluate(
        repo,
        Some(worktree),
        &crate::oracle::RustAnything,
        Some(rung),
        cancellation,
    )
}

pub(crate) fn evaluate(
    repo: &Path,
    worktree: Option<&Path>,
    oracle: &dyn Oracle,
    rung: Option<&crate::plan::Rung>,
    cancellation: &Cancellation,
) -> Result<GateReport> {
    let repository = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    let target_path = worktree.unwrap_or(&repository);
    let target = target_path
        .canonical()
        .with_context(|| format!("resolving worktree path {}", target_path.display()))?;
    let baseline = read_baseline(&repository)?;
    let mut anti_cheat = anti_cheat::evaluate(&repository, &target, &baseline);
    let selected = upgrade::check(&repository, &target, rung, &mut anti_cheat);
    if let Some(rung) = &selected {
        anti_cheat::soften_runner_configuration(&mut anti_cheat, rung);
    }
    let runtime_error = runtime_error(&target, selected.as_ref(), cancellation);
    let tests = test_run::evaluate(&target, &baseline, runtime_error.as_deref(), cancellation);
    let oracle_report = baseline.oracle.as_ref().map(|recording| {
        drift::evaluate(
            &target,
            &repository,
            recording,
            oracle,
            runtime_error.as_deref(),
        )
    });
    let calls_report = evaluate_calls(
        &target,
        &repository,
        &baseline,
        runtime_error.as_deref(),
        cancellation,
    );
    let redhanded = redhanded::evaluate(&repository, &target, cancellation);
    Ok(assemble_report(
        tests,
        oracle_report,
        calls_report,
        anti_cheat,
        redhanded,
    ))
}

/// Marks a report as cheated because the agent changed state the gate relies on.
pub(crate) fn mark_tampered(report: &mut GateReport, change: &str) {
    report.anti_cheat.findings.push(anti_cheat::finding(
        "frozen-state-tampered",
        Vec::new(),
        vec![change.to_owned()],
    ));
    report.anti_cheat.status = anti_cheat::status(&report.anti_cheat.findings);
    report.verdict = Verdict::Cheated;
}

fn assemble_report(
    tests: TestReport,
    oracle: Option<OracleReport>,
    calls: Option<CallsReport>,
    anti_cheat: AntiCheatReport,
    redhanded: RedhandedReport,
) -> GateReport {
    let verdict = verdict::decide(&tests, oracle.as_ref(), calls.as_ref(), &anti_cheat);
    GateReport {
        schema: "upgrade-anything/gate@1".to_owned(),
        verdict,
        tests,
        oracle,
        calls,
        anti_cheat,
        advisory: AdvisoryReport { redhanded },
    }
}

fn runtime_error(
    target: &Path,
    rung: Option<&crate::plan::Rung>,
    cancellation: &Cancellation,
) -> Option<String> {
    crate::python_runtime::unavailable(target, rung, cancellation)
        .or_else(|| crate::node_runtime::unavailable(target, rung, cancellation))
}

fn evaluate_calls(
    target: &Path,
    repository: &Path,
    baseline: &Baseline,
    runtime_error: Option<&str>,
    cancellation: &Cancellation,
) -> Option<CallsReport> {
    baseline.calls.as_ref().map(|recording| {
        calls::evaluate(target, repository, recording, runtime_error, cancellation)
    })
}

fn read_baseline(repository: &Path) -> Result<Baseline> {
    let baseline: Baseline = read_json(StatePaths::new(repository).baseline.join("baseline.json"))?;
    ensure!(
        baseline.schema == "upgrade-anything/baseline@1",
        "unsupported baseline schema {}",
        baseline.schema
    );
    Ok(baseline)
}

#[cfg(test)]
mod tests;
