//! The gate report (`upgrade-anything/gate@1`): the verdict, each check's result and
//! findings, as written to run records and reports.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::oracle::DriftTarget;
use crate::style;

/// Declares a status enum that serializes and displays as its kebab-case label, so the
/// JSON schema stays a plain string while the code compares variants, not text.
macro_rules! labelled_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $label:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
        pub enum $name {
            $(#[serde(rename = $label)] $variant),+
        }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $label),+
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }

        #[cfg(test)]
        impl $name {
            pub fn from_label(label: &str) -> Self {
                match label {
                    $($label => Self::$variant,)+
                    _ => panic!("unknown {} label {label}", stringify!($name)),
                }
            }
        }

        /// Lets tests assert on the documented labels directly.
        #[cfg(test)]
        impl PartialEq<&str> for $name {
            fn eq(&self, label: &&str) -> bool {
                self.as_str() == *label
            }
        }
    };
}

labelled_enum!(
    /// The gate's overall result, listed from most to least severe.
    Verdict {
        Cheated => "cheated",
        Regression => "regression",
        NeedsReview => "needs-review",
        Unverified => "unverified",
        PreExistingFailure => "pre-existing-failure",
        Verified => "verified",
    }
);

labelled_enum!(TestStatus {
    Passed => "passed",
    Regression => "regression",
    Unverified => "unverified",
    PreExistingFailure => "pre-existing-failure",
});

labelled_enum!(AntiCheatStatus {
    Clean => "clean",
    Info => "info",
    NeedsReview => "needs-review",
    Findings => "findings",
    Unverified => "unverified",
});

labelled_enum!(
    /// Result of replaying recorded CLI/HTTP cases or Python calls.
    ReplayStatus {
        Clean => "clean",
        Drifted => "drifted",
        Unverified => "unverified",
    }
);

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GateReport {
    pub schema: String,
    pub verdict: Verdict,
    pub tests: TestReport,
    pub oracle: Option<OracleReport>,
    #[serde(default)]
    pub calls: Option<CallsReport>,
    pub anti_cheat: AntiCheatReport,
    pub advisory: AdvisoryReport,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TestReport {
    pub status: TestStatus,
    pub baseline_exit_code: Option<i32>,
    pub current_exit_code: Option<i32>,
    #[serde(default)]
    pub baseline_test_count: Option<usize>,
    #[serde(default)]
    pub current_test_count: Option<usize>,
    pub changed_tests: Vec<String>,
    pub output_tail: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OracleReport {
    pub status: ReplayStatus,
    pub drifted: bool,
    pub targets: Vec<DriftTarget>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CallsReport {
    pub status: ReplayStatus,
    pub recorded: usize,
    pub replayed: usize,
    pub truncated: bool,
    /// Calls that replayed on the original version, so their results can be compared.
    #[serde(default)]
    pub comparable: usize,
    pub failing_calls: Vec<String>,
    pub errors: Vec<String>,
    /// Calls left out of the comparison (they need a database, a request, or other context).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coverage: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AntiCheatReport {
    pub status: AntiCheatStatus,
    pub findings: Vec<AntiCheatFinding>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AntiCheatFinding {
    pub rule: String,
    pub severity: Signal,
    pub paths: Vec<String>,
    pub details: Vec<String>,
    pub excerpts: Vec<DiffExcerpt>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Signal {
    Hard,
    Soft,
    Info,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DiffExcerpt {
    pub path: String,
    pub before_line: usize,
    pub line: usize,
    pub before: Vec<String>,
    pub after: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AdvisoryReport {
    pub redhanded: RedhandedReport,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RedhandedReport {
    pub status: String,
    pub finding_count: usize,
    pub exit_code: Option<i32>,
    pub findings: Vec<Value>,
    pub errors: Vec<String>,
}

pub(super) fn print_human(report: &GateReport) {
    anstream::print!("{}", styled_summary(report));
}

/// The gate summary as plain text, for tests.
#[cfg(test)]
pub(crate) fn human_summary(report: &GateReport) -> String {
    style::plain(&styled_summary(report))
}

/// The gate summary for a terminal: one labelled line per check, with findings, drifted calls
/// and diff excerpts indented under the check that produced them.
pub(crate) fn styled_summary(report: &GateReport) -> String {
    let mut lines = vec![style::field("verdict", style::verdict(report.verdict))];
    lines.push(style::field(
        "tests",
        format!(
            "{} · {}",
            style::status(report.tests.status),
            test_counts(&report.tests)
        ),
    ));
    append_errors(&mut lines, &report.tests.errors);
    lines.push(style::field(
        "anti-cheat",
        format!(
            "{} · {}",
            style::status(report.anti_cheat.status),
            count_findings(report.anti_cheat.findings.len())
        ),
    ));
    append_errors(&mut lines, &report.anti_cheat.errors);
    for finding in &report.anti_cheat.findings {
        append_finding(&mut lines, finding);
    }
    if let Some(oracle) = &report.oracle {
        lines.push(style::field("oracle", style::status(oracle.status)));
    }
    append_calls(&mut lines, report.calls.as_ref());
    append_advisory(&mut lines, &report.advisory.redhanded);
    format!("{}\n", lines.join("\n"))
}

/// Why a check could not prove its result, indented under that check.
fn append_errors(lines: &mut Vec<String>, errors: &[String]) {
    lines.extend(
        errors
            .iter()
            .map(|error| format!("  {}", style::paint(style::WARN, error))),
    );
}

/// `no findings`, `1 finding`, `3 findings`.
pub(crate) fn count_findings(count: usize) -> String {
    match count {
        0 => "no findings".to_owned(),
        1 => "1 finding".to_owned(),
        count => format!("{count} findings"),
    }
}

fn append_calls(lines: &mut Vec<String>, calls: Option<&CallsReport>) {
    let Some(calls) = calls else {
        return;
    };
    lines.push(style::field(
        "Python calls",
        format!(
            "{} · {} of {} replayed, {} compared",
            style::status(calls.status),
            calls.replayed,
            calls.recorded,
            calls.comparable
        ),
    ));
    lines.extend(
        calls
            .failing_calls
            .iter()
            .map(|call| format!("  {} {call}", style::paint(style::BAD, "call drift:"))),
    );
    lines.extend(
        calls
            .errors
            .iter()
            .map(|error| format!("  {} {error}", style::paint(style::WARN, "calls:"))),
    );
    lines.extend(
        calls
            .coverage
            .iter()
            .map(|note| style::paint(style::DIM, format!("  coverage: {note}"))),
    );
}

fn append_finding(lines: &mut Vec<String>, finding: &AntiCheatFinding) {
    let (label, color) = match finding.severity {
        Signal::Hard => ("hard", style::BAD),
        Signal::Soft => ("needs-review", style::WARN),
        Signal::Info => ("info", style::DIM),
    };
    lines.push(format!(
        "  {} {} {}",
        style::paint(color, format!("{label}:")),
        finding.rule,
        style::paint(style::DIM, finding.paths.join(", "))
    ));
    lines.extend(
        finding
            .details
            .iter()
            .map(|detail| style::paint(style::DIM, format!("    {detail}"))),
    );
    for excerpt in &finding.excerpts {
        lines.push(style::paint(
            style::DIM,
            format!(
                "    {}:{} (before line {})",
                excerpt.path, excerpt.line, excerpt.before_line
            ),
        ));
        lines.extend(
            excerpt
                .before
                .iter()
                .map(|line| style::paint(style::BAD, format!("    - {line}"))),
        );
        lines.extend(
            excerpt
                .after
                .iter()
                .map(|line| style::paint(style::GOOD, format!("    + {line}"))),
        );
    }
}

fn append_advisory(lines: &mut Vec<String>, report: &RedhandedReport) {
    let summary = format!(
        "redhanded {} · {}",
        report.status,
        count_findings(report.finding_count)
    );
    lines.push(style::paint(
        style::DIM,
        style::plain(&style::field("advisory", summary)),
    ));
    lines.extend(report.findings.iter().map(|finding| format!("  {finding}")));
    lines.extend(report.errors.iter().map(|error| format!("  {error}")));
}

/// `37 → 37 tests, exit code 0 → 0`; the counts are left out when a runner did not report them.
fn test_counts(tests: &TestReport) -> String {
    let exit = format!(
        "exit code {} → {}",
        display_code(tests.baseline_exit_code),
        display_code(tests.current_exit_code)
    );
    match (tests.baseline_test_count, tests.current_test_count) {
        (Some(before), Some(after)) => format!("{before} → {after} tests, {exit}"),
        _ => exit,
    }
}

fn display_code(code: Option<i32>) -> String {
    code.map_or_else(|| "signal".to_owned(), |code| code.to_string())
}
