//! The summary `up` prints for each rung: verdict, the evidence behind it and the report path.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::gate::{AntiCheatFinding, GateReport, Signal, Verdict, count_findings};
use crate::plan::Rung;
use crate::state::{StatePaths, safe_path};
use crate::style::{self, BAD, BOLD, DIM, WARN, paint};

pub(super) fn save_report(repo: &Path, rung: &Rung) -> Result<PathBuf> {
    let directory = StatePaths::new(repo).root.join("reports");
    let report_path = directory.join(format!("{}.md", rung.id));
    safe_path(repo, &report_path)?;
    let parent = report_path.parent().context("report path has no parent")?;
    fs::create_dir_all(parent)
        .context("creating upgrade report directory; check .upgrade permissions")?;
    let document = crate::report::render(repo, Some(&rung.id), "md", false).with_context(|| {
        format!(
            "rendering report for {}; run upgrade-anything report --rung '{}'",
            rung.id, rung.id
        )
    })?;
    fs::write(&report_path, document).with_context(|| {
        format!(
            "saving report to {}; check directory permissions",
            report_path.display()
        )
    })?;
    Ok(report_path)
}

pub(super) fn line(
    rung: &Rung,
    report: Option<&GateReport>,
    verdict: Verdict,
    path: &Path,
) -> String {
    let before = count(report.and_then(|report| report.tests.baseline_test_count));
    let after = count(report.and_then(|report| report.tests.current_test_count));
    let findings = report.map_or_else(
        || "findings unknown".to_owned(),
        |report| count_findings(report.anti_cheat.findings.len()),
    );
    let (mark, color) = style::verdict_style(verdict);
    let mut lines = vec![format!(
        "{} {}  {}  {}",
        paint(color, mark),
        paint(BOLD, &rung.id),
        paint(DIM, format!("{} → {}", rung.from, rung.to)),
        paint(color, verdict)
    )];
    lines.push(format!("tests {before} → {after} · {findings}"));
    lines.extend(report.map(details).unwrap_or_default());
    lines.push(format!(
        "{}  upgrade-anything/{}",
        paint(DIM, "branch"),
        rung.id
    ));
    lines.push(format!(
        "{}  {}",
        paint(DIM, "report"),
        crate::state::shown(path)
    ));
    lines.join("\n    ")
}

/// How many behavior changes or findings the summary names before pointing at the report.
const LISTED_DETAILS: usize = 3;

/// The evidence behind a non-verified verdict, so the summary says what changed or why nothing
/// could be proven: drifted calls and CLI/HTTP targets, the checks that could not run, then
/// anti-cheat findings.
fn details(report: &GateReport) -> Vec<String> {
    let mut details = drift(report);
    let problems = report
        .tests
        .errors
        .iter()
        .map(|error| ("tests:", error))
        .chain(
            report
                .calls
                .iter()
                .flat_map(|calls| calls.errors.iter().map(|error| ("Python calls:", error))),
        );
    details.extend(
        problems.map(|(label, error)| format!("{} {}", paint(WARN, label), first_line(error))),
    );
    details.extend(report.anti_cheat.findings.iter().map(finding_line));
    let more = details.len().saturating_sub(LISTED_DETAILS);
    details.truncate(LISTED_DETAILS);
    if more > 0 {
        details.push(paint(DIM, format!("and {more} more in the report")));
    }
    details
}

/// The first line of a message, shortened to fit the summary; the report has the rest.
fn first_line(message: &str) -> String {
    const LIMIT: usize = 120;
    let line = message.lines().next().unwrap_or_default();
    if line.chars().count() > LIMIT {
        format!("{}…", line.chars().take(LIMIT).collect::<String>())
    } else {
        line.to_owned()
    }
}

/// Recorded calls and CLI/HTTP targets whose results changed after the upgrade.
fn drift(report: &GateReport) -> Vec<String> {
    let mut details = Vec::new();
    if let Some(calls) = &report.calls {
        details.extend(
            calls
                .failing_calls
                .iter()
                .map(|call| format!("{} {call}", paint(BAD, "call drift:"))),
        );
    }
    if let Some(oracle) = &report.oracle {
        details.extend(
            oracle
                .targets
                .iter()
                .filter(|target| target.passed < target.total)
                .map(|target| {
                    format!(
                        "{} {} ({} of {} recorded cases differ)",
                        paint(BAD, "behavior drift:"),
                        target.id,
                        target.total - target.passed,
                        target.total
                    )
                }),
        );
    }
    details
}

fn finding_line(finding: &AntiCheatFinding) -> String {
    let (label, color) = match finding.severity {
        Signal::Hard => ("cheat signal:", BAD),
        Signal::Soft => ("needs review:", WARN),
        Signal::Info => ("info:", DIM),
    };
    format!(
        "{} {} {}",
        paint(color, label),
        finding.rule,
        paint(DIM, finding.paths.join(", "))
    )
}

fn count(count: Option<usize>) -> String {
    count.map_or_else(|| "?".to_owned(), |count| count.to_string())
}

pub(super) fn print(display: &str, lines: &[String]) {
    anstream::println!("\n{}", paint(BOLD, format!("Summary · {display}")));
    for line in lines {
        anstream::println!("\n  {line}");
    }
}
