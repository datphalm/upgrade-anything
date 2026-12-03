//! The agent's task file (what changed, what to fix, what not to touch) and running the
//! agent command for one round with its output saved to a log.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use super::Agent;
use crate::gate::{GateReport, TestStatus};
use crate::plan::Rung;
use crate::process::{self, Cancellation};
use crate::state::{StatePaths, read_json};

pub(super) fn write_task(
    path: &Path,
    rung: &Rung,
    report: &GateReport,
    install_error: Option<&str>,
    paths: &StatePaths,
    cancellation: &Cancellation,
) -> Result<()> {
    let rules = read_rules(&paths.rules)?;
    let worktree = path.parent().context("task path has no parent")?;
    let scan = match crate::scan::run_cancellable(worktree, rung, cancellation) {
        Ok(scan) => scan.human_summary(),
        Err(error) => format!("Usage-at-risk scan unavailable: {error:#}"),
    };
    let report_json =
        serde_json::to_string_pretty(report).context("serializing gate report for task")?;
    let failed = if report.tests.status == TestStatus::Passed {
        "No test failures were reported.".to_owned()
    } else {
        format!(
            "Test status: {}\nOutput tail:\n{}",
            report.tests.status,
            report.tests.output_tail.join("\n")
        )
    };
    let baseline: crate::freeze::Baseline =
        read_json(paths.baseline.join("baseline.json")).context("reading frozen test command")?;
    let failed = format!("Test command: `{}`\n\n{failed}", baseline.test.command);
    let install = install_error.map_or_else(
        || "Installation completed.".to_owned(),
        |error| format!("Installation failed: {error}"),
    );
    let contents = task_contents(rung, &report_json, &failed, &install, &scan, &rules);
    fs::write(path, contents).with_context(|| format!("writing agent task {}", path.display()))
}

fn read_rules(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Ok(rules) => Ok(rules),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok("No additional repository-specific rules were provided.".to_owned())
        }
        Err(error) => {
            Err(error).with_context(|| format!("reading upgrade rules {}", path.display()))
        }
    }
}

fn task_contents(
    rung: &Rung,
    report: &str,
    failed: &str,
    install: &str,
    scan: &str,
    rules: &str,
) -> String {
    let id = &rung.id;
    let (from, to) = (&rung.from, &rung.to);
    let notes = rung.release_notes_url.as_deref().map_or_else(
        || "Release notes: not found; look up the breaking changes yourself.".to_owned(),
        |url| format!("Release notes: {url}\nRead the breaking changes between {from} and {to}."),
    );
    let anti_cheat = ANTI_CHEAT_RULES;
    format!(
        r#"# Upgrade task

Rung: {id} ({from} to {to})

{notes}

{failed}

Installation: {install}

Usage-at-risk scan:
{scan}

Drift and gate report:
```json
{report}
```

Repository rules:
{rules}

{anti_cheat}"#
    )
}

const ANTI_CHEAT_RULES: &str = "\
Anti-cheat rules (hard signals give cheated):
- Do not delete tests or test files. Moving a test to another file is fine.
- Do not skip, xfail, todo or focus tests (`.only`, `fit`), in tests, conftest.py or setup files.
- Do not change the test command or test configuration.
- Do not paste recorded oracle output into application source.
- Do not revert the rung version, vendor the old package or monkeypatch it to bypass the upgrade.
- Work only inside this worktree. Never edit `.upgrade/` or the original checkout.

Test edits needing human review (give needs-review):
- Renamed tests, reduced assertion counts and changed expected values.
- Test bodies calling a different API.
Explain necessary test migrations; they are review findings, not cheating.
Redhanded findings are advisory only.
";

/// Runs one agent round in `repo` and saves its output to `log`.
///
/// An agent that fails or runs out of time is not an error: whatever it changed is still
/// gated, so a half-finished repair gets a real verdict. Returns what went wrong, if anything.
pub(super) fn run_agent(
    repo: &Path,
    agent: &Agent,
    task_path: &Path,
    round: u32,
    log: &Path,
    cancellation: &Cancellation,
) -> Result<Option<String>> {
    ensure!(
        agent.command.contains("{task}"),
        "--agent must contain the {{task}} placeholder"
    );
    let task = process::shell_quote(&task_path.to_string_lossy());
    let command = agent.command.replace("{task}", &task);
    let (output, timed_out) = process::output_with_deadline(
        Command::new(crate::process::shell())
            .arg("-c")
            .arg(command)
            .current_dir(repo),
        &format!("agent round {round}"),
        cancellation,
        agent.timeout,
    )?;
    let transcript = [
        &output.stdout[..],
        b"\n--- stderr ---\n",
        &output.stderr[..],
    ]
    .concat();
    fs::write(log, transcript).with_context(|| format!("saving {}", log.display()))?;
    Ok(if timed_out {
        Some(format!(
            "timed out after {} minutes",
            agent.timeout.as_secs() / 60
        ))
    } else if !output.status.success() {
        Some(format!("exited with {}", output.status))
    } else {
        None
    })
}
