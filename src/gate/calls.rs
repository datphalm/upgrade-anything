//! Call replay: replay recorded Python calls on the upgraded code and on the original code,
//! and report values that changed only because of the upgrade.

use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::freeze::call_replay::{self, ReplayOutput, ReplayResult};
use crate::freeze::calls::CallRecording;
use crate::process::Cancellation;
use crate::state::StatePaths;

use super::{CallsReport, ReplayStatus};

pub(super) fn evaluate(
    target: &Path,
    repository: &Path,
    recording: &CallRecording,
    runtime_error: Option<&str>,
    cancellation: &Cancellation,
) -> CallsReport {
    let result = runtime_error.map_or_else(
        || replay(target, repository, recording, cancellation),
        |error| Err(anyhow::anyhow!(error.to_owned())),
    );
    match result {
        Ok(report) => report,
        Err(error) => CallsReport {
            status: ReplayStatus::Unverified,
            recorded: recording.recorded,
            replayed: 0,
            truncated: recording.truncated,
            comparable: 0,
            failing_calls: Vec::new(),
            errors: vec![format!("Python call replay: {error:#}")],
            coverage: Vec::new(),
        },
    }
}

fn replay(
    target: &Path,
    repository: &Path,
    recording: &CallRecording,
    cancellation: &Cancellation,
) -> Result<CallsReport> {
    ensure!(
        recording.schema == "upgrade-anything/calls@1",
        "unsupported call recording schema {}",
        recording.schema
    );
    ensure!(
        recording.available,
        "Python call recorder did not initialize while the test command ran"
    );
    ensure!(
        recording.recorded > 0,
        "Python call recorder captured no public calls; replay coverage is unavailable"
    );
    let validation = recording
        .validation
        .as_ref()
        .context("baseline has no call validation; freeze again on the original version")?;
    validate_results(recording, validation)?;
    let directory = StatePaths::new(repository).baseline.join("calls");
    let result = call_replay::run(target, &directory, cancellation)?;
    check_identities(recording, validation, &result)?;
    let changed = validation
        .results
        .iter()
        .zip(&result.results)
        .any(|(before, after)| before.passed && !after.passed);
    // In place (no worktree) the original code is gone, so there is nothing to control against.
    let control = if changed && target != repository {
        Some(
            call_replay::control(repository, target, &directory, cancellation)
                .and_then(|control| {
                    check_identities(recording, validation, &control)?;
                    Ok(control)
                })
                .map_err(|error| format!("{error:#}")),
        )
    } else {
        None
    };
    Ok(summarize(recording, validation, control, result))
}

fn check_identities(
    recording: &CallRecording,
    validation: &ReplayOutput,
    result: &ReplayOutput,
) -> Result<()> {
    validate_results(recording, result)?;
    ensure!(
        validation
            .results
            .iter()
            .zip(&result.results)
            .all(|(before, after)| before.function == after.function),
        "call replay identities differ from baseline validation"
    );
    Ok(())
}

fn validate_results(recording: &CallRecording, result: &ReplayOutput) -> Result<()> {
    ensure!(
        result.schema == call_replay::SCHEMA,
        "unsupported call validation schema {}",
        result.schema
    );
    ensure!(result.errors.is_empty(), "{}", result.errors.join("; "));
    ensure!(
        result.results.len() == recording.recorded,
        "recorded {} calls but replay returned {} results",
        recording.recorded,
        result.results.len()
    );
    Ok(())
}

/// Calls that also failed on the original version cannot be compared, so they are coverage gaps,
/// not drift. Real applications always have some (database, request, or settings context); the
/// comparison is unverified only when no recorded call could be compared at all. Calls that also
/// change in the control replay (original code, run from the target) are unstable gaps too.
fn summarize(
    recording: &CallRecording,
    validation: &ReplayOutput,
    control: Option<Result<ReplayOutput, String>>,
    result: ReplayOutput,
) -> CallsReport {
    let replayed = result.results.len();
    let control_results = match &control {
        Some(Ok(control)) => Some(control.results.as_slice()),
        _ => None,
    };
    let (failing_calls, unstable, comparable) =
        classify(&validation.results, control_results, &result.results);
    let mut gaps = coverage_gaps(recording, validation);
    if let Some(Err(error)) = &control {
        gaps.push(format!(
            "the original code could not be replayed from the upgraded checkout, so changed calls were not checked for checkout, clock, or randomness dependence: {error}"
        ));
    }
    if !unstable.is_empty() {
        gaps.push(listed(
            format!(
                "{} of {} recorded calls belong to functions whose original code gave different results without the upgrade (they depend on the checkout, the clock, or randomness) and were not compared",
                unstable.len(),
                recording.recorded
            ),
            unstable,
        ));
    }
    let (status, errors, coverage) = if !failing_calls.is_empty() {
        (ReplayStatus::Drifted, Vec::new(), gaps)
    } else if comparable == 0 {
        (ReplayStatus::Unverified, gaps, Vec::new())
    } else {
        (ReplayStatus::Clean, Vec::new(), gaps)
    };
    CallsReport {
        status,
        recorded: recording.recorded,
        replayed,
        truncated: recording.truncated,
        comparable,
        failing_calls,
        errors,
        coverage,
    }
}

/// The replay detail for a call that ran but returned something else.
const RETURN_CHANGED: &str = "return value changed";

/// Sorts calls that replayed on the original version into drift (changed after the upgrade) and
/// unstable, and counts the comparable ones. A function is unstable when the original code itself
/// gave a different result for one of its calls: a changed return in the freeze validation
/// (randomness, the clock), or any change in the control replay from the target (the checkout).
/// Its other calls only matched by chance, so none of them is compared.
fn classify(
    validation: &[ReplayResult],
    control: Option<&[ReplayResult]>,
    result: &[ReplayResult],
) -> (Vec<String>, Vec<String>, usize) {
    let mut unstable_functions = validation
        .iter()
        .filter(|before| before.detail == RETURN_CHANGED)
        .map(|before| before.function.as_str())
        .collect::<std::collections::HashSet<_>>();
    if let Some(control) = control {
        unstable_functions.extend(
            validation
                .iter()
                .zip(control)
                .filter(|(before, control)| before.passed && !control.passed)
                .map(|(before, _)| before.function.as_str()),
        );
    }
    let mut failing_calls = Vec::new();
    let mut unstable = Vec::new();
    let mut comparable = 0;
    for (after, before) in result.iter().zip(validation) {
        if !before.passed {
            continue;
        }
        if unstable_functions.contains(before.function.as_str()) {
            unstable.push(after.function.clone());
            continue;
        }
        comparable += 1;
        if !after.passed {
            failing_calls.push(after.describe());
        }
    }
    failing_calls.sort();
    (failing_calls, unstable, comparable)
}

/// How many distinct uncomparable functions a report names before summarizing the rest.
const LISTED_GAPS: usize = 10;

fn coverage_gaps(recording: &CallRecording, validation: &ReplayOutput) -> Vec<String> {
    let mut gaps = Vec::new();
    if recording.truncated {
        gaps.push("call recording reached its size cap; later calls were not recorded".to_owned());
    }
    let unavailable = validation
        .results
        .iter()
        .filter(|result| !result.passed)
        .map(|result| format!("{}: {}", result.function, result.detail))
        .collect::<Vec<_>>();
    if !unavailable.is_empty() {
        gaps.push(listed(
            format!(
                "{} of {} recorded calls could not replay on the original version and were not compared",
                unavailable.len(),
                recording.recorded
            ),
            unavailable,
        ));
    }
    gaps
}

/// `summary: a; b; ...`, naming at most [`LISTED_GAPS`] distinct entries.
fn listed(summary: String, mut entries: Vec<String>) -> String {
    entries.sort();
    entries.dedup();
    let more = entries.len().saturating_sub(LISTED_GAPS);
    entries.truncate(LISTED_GAPS);
    let suffix = if more > 0 {
        format!("; and {more} more")
    } else {
        String::new()
    };
    format!("{summary}: {}{suffix}", entries.join("; "))
}
