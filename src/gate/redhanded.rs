//! Optional advisory check with the external `redhanded` tool, when it is on PATH. Its
//! findings are shown but never change the verdict.

use std::path::Path;
use std::process::{Command, Output};

use anyhow::{Result, ensure};
use serde_json::Value;

use super::RedhandedReport;
use super::support::error_summary;
use crate::process::{self, Cancellation};

pub(super) fn evaluate(
    repository: &Path,
    target: &Path,
    cancellation: &Cancellation,
) -> RedhandedReport {
    if !process::executable_on_path("redhanded") {
        return unavailable_report("unavailable");
    }
    let diff = match git_diff(repository, target, cancellation) {
        Ok(diff) => diff,
        Err(error) => return error_report(&error),
    };
    match run_check(target, &diff, cancellation) {
        Ok(output) => output_report(&output),
        Err(error) => error_report(&error),
    }
}

fn unavailable_report(status: &str) -> RedhandedReport {
    RedhandedReport {
        status: status.to_owned(),
        finding_count: 0,
        exit_code: None,
        findings: Vec::new(),
        errors: Vec::new(),
    }
}

fn error_report(error: &anyhow::Error) -> RedhandedReport {
    let mut report = unavailable_report("unverified");
    report
        .errors
        .push(error_summary("redhanded advisory", error));
    report
}

fn run_check(target: &Path, diff: &str, cancellation: &Cancellation) -> Result<Output> {
    let mut command = Command::new("redhanded");
    command
        .args(["check", "--diff", "-", "--format", "json", "--repo"])
        .arg(target)
        .current_dir(target);
    process::output_cancellable(
        &mut command,
        Some(diff.as_bytes()),
        "running redhanded check",
        cancellation,
    )
}

fn output_report(output: &Output) -> RedhandedReport {
    let parsed = serde_json::from_slice::<Value>(&output.stdout);
    let mut findings = Vec::new();
    if let Ok(value) = &parsed {
        collect_findings(value, &mut findings);
    }
    findings.sort_by_key(Value::to_string);
    let status = if !findings.is_empty() {
        "findings"
    } else if output.status.success() && parsed.is_ok() {
        "clean"
    } else {
        "unverified"
    };
    RedhandedReport {
        status: status.to_owned(),
        finding_count: findings.len(),
        exit_code: output.status.code(),
        findings,
        errors: if status == "unverified" {
            vec![format!(
                "redhanded advisory could not complete ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )]
        } else {
            Vec::new()
        },
    }
}

fn git_diff(repository: &Path, target: &Path, cancellation: &Cancellation) -> Result<String> {
    let output = process::output_cancellable(
        Command::new("git")
            .args(["diff", "--no-ext-diff", "--binary", "HEAD", "--"])
            .current_dir(target),
        None,
        "running git diff for redhanded",
        cancellation,
    )?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let fallback = process::output_cancellable(
        Command::new("git")
            .args(["diff", "--no-ext-diff", "--binary", "--no-index"])
            .arg(repository)
            .arg(target),
        None,
        "running a path diff for redhanded",
        cancellation,
    )?;
    ensure!(
        fallback.status.success() || fallback.status.code() == Some(1),
        "git diff could not inspect the worktree"
    );
    Ok(String::from_utf8_lossy(&fallback.stdout).into_owned())
}

fn collect_findings(value: &Value, findings: &mut Vec<Value>) {
    match value {
        Value::Array(values) => {
            for value in values {
                collect_findings(value, findings);
            }
        }
        Value::Object(values) => {
            for (key, value) in values {
                if matches!(key.as_str(), "findings" | "violations" | "issues") {
                    if let Value::Array(items) = value {
                        findings.extend(items.iter().cloned());
                    }
                } else {
                    collect_findings(value, findings);
                }
            }
        }
        _ => {}
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::process::ExitStatusExt;
    use std::process::{ExitStatus, Output};

    use super::output_report;
    use crate::gate::tests::{clean_anti_cheat, decide, test_report};

    #[test]
    fn external_findings_are_retained_sorted_and_do_not_change_the_verdict() {
        let output = Output {
            status: ExitStatus::from_raw(256),
            stdout: br#"{"findings":[{"rule":"z","message":"inspect the diff"},{"rule":"a"}]}"#
                .to_vec(),
            stderr: Vec::new(),
        };
        let report = output_report(&output);
        assert_eq!(report.status, "findings");
        assert_eq!(report.finding_count, 2);
        assert_eq!(report.findings[0]["rule"], "a");
        assert_eq!(report.findings[1]["message"], "inspect the diff");
        assert!(report.errors.is_empty());
        assert_eq!(
            decide(&test_report("passed"), None, &clean_anti_cheat(), &report),
            "verified"
        );
    }

    #[test]
    fn tool_errors_are_unverified_advisories_and_never_fabricated_findings() {
        let output = Output {
            status: ExitStatus::from_raw(512),
            stdout: Vec::new(),
            stderr: b"could not inspect this diff".to_vec(),
        };
        let report = output_report(&output);
        assert_eq!(report.status, "unverified");
        assert_eq!(report.finding_count, 0);
        assert!(report.findings.is_empty());
        assert!(report.errors[0].contains("could not inspect this diff"));
        assert_eq!(
            decide(&test_report("passed"), None, &clean_anti_cheat(), &report),
            "verified"
        );
    }
}
