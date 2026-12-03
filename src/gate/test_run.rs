//! Run the test suite on the upgraded checkout and compare per-test outcomes with the
//! baseline. Regressions, not total failures, count.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, ensure};

use super::support::{create_temp_directory, error_summary};
use super::{TestReport, TestStatus};
use crate::freeze::junit::TestOutcome;
use crate::freeze::{self, Baseline, TestRun};
use crate::process::{self, Cancellation};

mod summary;

/// The shortest wait for a suite whose baseline finished quickly.
const MIN_TEST_DEADLINE: Duration = Duration::from_secs(5 * 60);

#[derive(Debug)]
struct ExecutedTests {
    exit_code: Option<i32>,
    outcomes: Vec<TestOutcome>,
    output_tail: Vec<String>,
    timed_out: bool,
}

pub(super) fn evaluate(
    target: &Path,
    baseline: &Baseline,
    runtime_error: Option<&str>,
    cancellation: &Cancellation,
) -> TestReport {
    let result = runtime_error.map_or_else(
        || evaluate_inner(target, baseline, cancellation),
        |error| Err(anyhow::anyhow!(error.to_owned())),
    );
    result.unwrap_or_else(|error| TestReport {
        status: TestStatus::Unverified,
        baseline_exit_code: baseline.test.exit_code,
        current_exit_code: None,
        baseline_test_count: test_count(&baseline.test.outcomes, &baseline.test.output_tail),
        current_test_count: None,
        changed_tests: Vec::new(),
        output_tail: Vec::new(),
        errors: vec![error_summary("test execution", &error)],
    })
}

fn evaluate_inner(
    target: &Path,
    baseline: &Baseline,
    cancellation: &Cancellation,
) -> Result<TestReport> {
    let deadline = test_deadline(&baseline.test);
    let current = run_tests(target, &baseline.test.command, deadline, cancellation)?;
    if current.timed_out {
        return Ok(timed_out_report(baseline, current, deadline));
    }
    let changed_tests = changed_test_outcomes(&baseline.test.outcomes, &current.outcomes);
    let mut errors = outcome_errors(
        &baseline.test.outcomes,
        &current.outcomes,
        &current.output_tail,
    );
    errors.extend(unavailable_test_runner(&baseline.test.command, &current));
    let baseline_failed = has_failures(
        baseline.test.exit_code,
        &baseline.test.outcomes,
        &baseline.test.output_tail,
    );
    let current_failed = has_failures(current.exit_code, &current.outcomes, &current.output_tail);
    let status = test_status(
        baseline_failed,
        current_failed,
        &changed_tests,
        !errors.is_empty(),
    );
    if current.exit_code == Some(0) && current_failed {
        errors.push("test runner reported failures despite exit code 0".to_owned());
    }
    Ok(TestReport {
        status,
        baseline_exit_code: baseline.test.exit_code,
        current_exit_code: current.exit_code,
        baseline_test_count: test_count(&baseline.test.outcomes, &baseline.test.output_tail),
        current_test_count: test_count(&current.outcomes, &current.output_tail),
        changed_tests,
        output_tail: current.output_tail,
        errors,
    })
}

/// A suite that hangs after an upgrade (a server never closed, a rejected promise never
/// settled) should not hold the gate for the full process limit when the baseline took
/// seconds. Ten times the baseline, at least five minutes; old baselines keep the limit.
fn test_deadline(baseline: &TestRun) -> Duration {
    baseline
        .duration_ms
        .map_or(process::PROCESS_TIMEOUT, |milliseconds| {
            Duration::from_millis(milliseconds.saturating_mul(10))
                .clamp(MIN_TEST_DEADLINE, process::PROCESS_TIMEOUT)
        })
}

/// A suite that passed and now never finishes is a behavior change the agent must fix.
fn timed_out_report(baseline: &Baseline, current: ExecutedTests, deadline: Duration) -> TestReport {
    let baseline_seconds = baseline.test.duration_ms.unwrap_or_default() / 1000;
    TestReport {
        status: TestStatus::Regression,
        baseline_exit_code: baseline.test.exit_code,
        current_exit_code: None,
        baseline_test_count: test_count(&baseline.test.outcomes, &baseline.test.output_tail),
        current_test_count: None,
        changed_tests: Vec::new(),
        output_tail: current.output_tail,
        errors: vec![format!(
            "test command did not finish within {} minutes (the baseline took {baseline_seconds} seconds) and was stopped",
            deadline.as_secs() / 60
        )],
    }
}

fn test_count(outcomes: &[TestOutcome], output: &[String]) -> Option<usize> {
    (!outcomes.is_empty())
        .then_some(outcomes.len())
        .or_else(|| summary::test_count(output))
}

fn unavailable_test_runner(command: &str, current: &ExecutedTests) -> Option<String> {
    if matches!(current.exit_code, Some(126 | 127)) {
        return Some("test command was unavailable".to_owned());
    }
    if current.exit_code != Some(1) || !current.outcomes.is_empty() {
        return None;
    }
    let arguments = command.split_whitespace().collect::<Vec<_>>();
    let module = arguments.windows(2).find_map(|pair| match pair {
        ["-m", module @ ("pytest" | "unittest")] => Some(*module),
        _ => None,
    })?;
    let missing = format!(": No module named {module}");
    current
        .output_tail
        .iter()
        .any(|line| line.ends_with(&missing))
        .then(|| format!("test runner module `{module}` was unavailable"))
}

fn has_failures(exit_code: Option<i32>, outcomes: &[TestOutcome], output: &[String]) -> bool {
    exit_code != Some(0)
        || outcomes.iter().any(|outcome| outcome.outcome == "failed")
        || summary::reports_failure(output)
}

fn test_status(
    baseline_failed: bool,
    current_failed: bool,
    changed: &[String],
    unavailable: bool,
) -> TestStatus {
    if !changed.is_empty() {
        TestStatus::Regression
    } else if unavailable {
        TestStatus::Unverified
    } else if !baseline_failed && current_failed {
        TestStatus::Regression
    } else if baseline_failed && current_failed {
        TestStatus::PreExistingFailure
    } else {
        TestStatus::Passed
    }
}

fn run_tests(
    target: &Path,
    command: &str,
    deadline: Duration,
    cancellation: &Cancellation,
) -> Result<ExecutedTests> {
    ensure!(!command.trim().is_empty(), "baseline test command is empty");
    let directory = create_temp_directory("tests")?;
    let junit = directory.join("junit.xml");
    let command_with_junit = freeze::with_junit_output(command, &junit);
    let output = process::output_with_deadline(
        Command::new(crate::process::shell())
            .arg("-c")
            .arg(&command_with_junit)
            .current_dir(target)
            .env("PATH", process::project_path(target)?),
        &format!("running test command `{command}`"),
        cancellation,
        deadline,
    );
    let result = output.and_then(|(output, timed_out)| {
        Ok(ExecutedTests {
            exit_code: output.status.code(),
            outcomes: freeze::read_outcomes(&junit)?,
            output_tail: output_tail(&output),
            timed_out,
        })
    });
    fs::remove_dir_all(&directory)
        .with_context(|| format!("removing temporary gate directory {}", directory.display()))?;
    result
}

fn output_tail(output: &std::process::Output) -> Vec<String> {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
    .lines()
    .filter(|line| !line.is_empty())
    .rev()
    .take(40)
    .collect::<Vec<_>>()
    .into_iter()
    .rev()
    .map(str::to_owned)
    .collect()
}

fn changed_test_outcomes(baseline: &[TestOutcome], current: &[TestOutcome]) -> Vec<String> {
    let before: BTreeMap<&str, &str> = baseline
        .iter()
        .map(|outcome| (outcome.name.as_str(), outcome.outcome.as_str()))
        .collect();
    let after: BTreeMap<&str, &str> = current
        .iter()
        .map(|outcome| (outcome.name.as_str(), outcome.outcome.as_str()))
        .collect();
    let mut changed = after
        .iter()
        .filter_map(|(name, outcome)| {
            let previous = before.get(name).copied();
            ((*outcome == "failed" && previous != Some("failed"))
                || (*outcome != "passed" && previous == Some("passed")))
            .then(|| (*name).to_owned())
        })
        .collect::<Vec<_>>();
    changed.sort();
    changed
}

/// How many missing tests are named before the rest are counted.
const LISTED_MISSING: usize = 5;

/// One error per missing test while there are few. When many are missing (usually one import
/// or collection error stopped the whole run), name the error that stopped it, or the first
/// few missing tests and a count of the rest.
fn outcome_errors(
    baseline: &[TestOutcome],
    current: &[TestOutcome],
    output: &[String],
) -> Vec<String> {
    let current: std::collections::BTreeSet<_> = current.iter().map(|test| &test.name).collect();
    let mut missing = baseline
        .iter()
        .filter(|test| !current.contains(&test.name))
        .map(|test| test.name.as_str())
        .collect::<Vec<_>>();
    missing.sort_unstable();
    missing.dedup();
    if current.is_empty() && missing.len() > LISTED_MISSING {
        let count = missing.len();
        return vec![stopping_error(output).map_or_else(
            || {
                format!(
                    "no test outcomes were reported; all {count} recorded tests are missing (see the test output)"
                )
            },
            |error| format!("{error} (no tests ran; {count} were recorded)"),
        )];
    }
    let mut errors = missing
        .iter()
        .take(LISTED_MISSING)
        .map(|name| format!("previously recorded test outcome is missing: {name}"))
        .collect::<Vec<_>>();
    if missing.len() > LISTED_MISSING {
        errors.push(format!(
            "{} more previously recorded test outcomes are missing",
            missing.len() - LISTED_MISSING
        ));
    }
    errors
}

/// The error that stopped a test run, from the end of its output: the last `SomeError: message`
/// line (a Python traceback or pytest `E` line, a Node error), shortened to the error's own name
/// and the first sentence of its message.
fn stopping_error(output: &[String]) -> Option<String> {
    output.iter().rev().find_map(|line| error_line(line))
}

fn error_line(line: &str) -> Option<String> {
    let (head, message) = line.split_once(": ")?;
    let qualified = head.split_whitespace().last()?;
    let name = qualified.rsplit('.').next()?;
    let is_error = (name.ends_with("Error") || name.ends_with("Exception"))
        && name.starts_with(|first: char| first.is_ascii_uppercase())
        && qualified
            .chars()
            .all(|character| character.is_alphanumeric() || matches!(character, '_' | '.' | '$'));
    let message = message.trim();
    if !is_error || message.is_empty() {
        return None;
    }
    let sentence = message.split_once(". ").map_or(message, |(first, _)| first);
    Some(format!("{name}: {}", sentence.trim_end_matches('.')))
}

#[cfg(test)]
mod deadline_tests {
    use std::time::Duration;

    use super::{ExecutedTests, MIN_TEST_DEADLINE, test_deadline, timed_out_report};
    use crate::freeze::{Baseline, TestInventory, TestRun};
    use crate::gate::TestStatus;
    use crate::process::PROCESS_TIMEOUT;

    fn run(duration_ms: Option<u64>) -> TestRun {
        TestRun {
            command: "npm test".into(),
            exit_code: Some(0),
            outcomes: Vec::new(),
            output_tail: vec!["154 passing (481ms)".into()],
            duration_ms,
        }
    }

    #[test]
    fn deadline_scales_with_the_baseline_within_bounds() {
        assert_eq!(test_deadline(&run(None)), PROCESS_TIMEOUT);
        assert_eq!(test_deadline(&run(Some(2_000))), MIN_TEST_DEADLINE);
        assert_eq!(
            test_deadline(&run(Some(60_000))),
            Duration::from_secs(10 * 60)
        );
        assert_eq!(test_deadline(&run(Some(u64::MAX))), PROCESS_TIMEOUT);
    }

    #[test]
    fn a_suite_that_stops_finishing_is_a_regression_with_a_clear_reason() {
        let baseline = Baseline {
            schema: "upgrade-anything/baseline@1".into(),
            source_head: None,
            test: run(Some(2_000)),
            test_inventory: TestInventory { files: Vec::new() },
            reference: None,
            source_outputs: None,
            oracle: None,
            calls: None,
        };
        let current = ExecutedTests {
            exit_code: None,
            outcomes: Vec::new(),
            output_tail: vec!["  12 passing".into()],
            timed_out: true,
        };
        let report = timed_out_report(&baseline, current, MIN_TEST_DEADLINE);
        assert_eq!(report.status, TestStatus::Regression);
        assert_eq!(report.baseline_test_count, Some(154));
        assert_eq!(
            report.errors,
            [
                "test command did not finish within 5 minutes (the baseline took 2 seconds) and was stopped"
            ]
        );
    }
}

#[cfg(test)]
mod outcome_tests {
    use super::outcome_errors;
    use crate::freeze::junit::TestOutcome;

    fn outcomes(names: impl IntoIterator<Item = String>) -> Vec<TestOutcome> {
        names
            .into_iter()
            .map(|name| TestOutcome {
                name,
                outcome: "passed".into(),
            })
            .collect()
    }

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|line| (*line).to_owned()).collect()
    }

    #[test]
    fn a_run_that_reports_nothing_is_one_error_not_one_per_test() {
        let baseline = outcomes((0..37).map(|index| format!("test_{index:02}")));
        let errors = outcome_errors(&baseline, &[], &lines(&["collected 0 items"]));
        assert_eq!(
            errors,
            [
                "no test outcomes were reported; all 37 recorded tests are missing (see the test output)"
            ]
        );
    }

    #[test]
    fn a_run_stopped_by_an_import_error_names_that_error() {
        let baseline = outcomes((0..37).map(|index| format!("test_{index:02}")));
        let pytest = lines(&[
            r"ImportError while loading conftest 'C:\project\tests\conftest.py'.",
            "    from pydantic import BaseSettings",
            "    raise PydanticImportError(",
            "E   pydantic.errors.PydanticImportError: `BaseSettings` has been moved to the `pydantic-settings` package. See https://pydantic.dev/migration/ for more details.",
            "E   For further information visit https://errors.pydantic.dev/2.14/u/import-error",
        ]);
        assert_eq!(
            outcome_errors(&baseline, &[], &pytest),
            [
                "PydanticImportError: `BaseSettings` has been moved to the `pydantic-settings` package (no tests ran; 37 were recorded)"
            ]
        );
        let node = lines(&[
            "node:internal/modules/cjs/loader:1228",
            "Error: Cannot find module 'left-pad'",
            "Require stack:",
            "- /project/test/index.test.js",
        ]);
        assert_eq!(
            outcome_errors(&baseline, &[], &node),
            ["Error: Cannot find module 'left-pad' (no tests ran; 37 were recorded)"]
        );
    }

    #[test]
    fn many_missing_tests_name_the_first_few_and_count_the_rest() {
        let baseline = outcomes((0..9).map(|index| format!("test_{index}")));
        let errors = outcome_errors(&baseline, &baseline[..1], &[]);
        assert_eq!(errors.len(), 6);
        assert_eq!(
            errors[0],
            "previously recorded test outcome is missing: test_1"
        );
        assert_eq!(
            errors[5],
            "3 more previously recorded test outcomes are missing"
        );
        assert!(outcome_errors(&baseline, &baseline, &[]).is_empty());
    }
}
