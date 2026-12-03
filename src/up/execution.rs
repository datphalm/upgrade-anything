//! Run the planned rungs in order and stop at the first one that is not verified.

use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};

use super::{agent, summary};
use crate::gate::Verdict;
use crate::go::Agent;
use crate::plan::Rung;
use crate::process::Cancellation;
use crate::state::{StatePaths, runs};

pub(super) fn run(
    repo: &Path,
    paths: &StatePaths,
    rungs: &[&Rung],
    agent: Option<&Agent<'_>>,
    detection: &agent::Detection,
    display: &str,
    mut base_head: String,
) -> Result<ExitCode> {
    let runner = Runner {
        repo,
        paths,
        agent,
        cancellation: Cancellation::install_ctrlc_handler()?,
    };
    let mut lines = Vec::new();
    for rung in rungs {
        let result = runner.run_one(rung, &base_head);
        if result.is_err() {
            summary::print(display, &lines);
        }
        let (line, verified) = result?;
        lines.push(line);
        if !verified {
            summary::print(display, &lines);
            detection.print_recovery(repo, rung);
            return Ok(ExitCode::FAILURE);
        }
        base_head = crate::worktree::branch_head(repo, &format!("upgrade-anything/{}", rung.id))?;
    }
    summary::print(display, &lines);
    Ok(ExitCode::SUCCESS)
}

struct Runner<'a> {
    repo: &'a Path,
    paths: &'a StatePaths,
    agent: Option<&'a Agent<'a>>,
    cancellation: Cancellation,
}

impl Runner<'_> {
    fn run_one(&self, rung: &Rung, base_head: &str) -> Result<(String, bool)> {
        let saved = runs::load(self.paths, rung)
            .context("reading saved upgrade; inspect .upgrade/runs or use a fresh clone")?;
        if let Some(record) = &saved {
            anyhow::ensure!(
                record.base_head.as_deref() == Some(base_head),
                "saved run for {} starts from a different commit; inspect its branch/report and retry up in a fresh clone of the intended HEAD",
                rung.id
            );
        }
        let outcome = crate::go::run_rung(
            self.repo,
            &rung.id,
            self.agent,
            saved.is_some(),
            Some(base_head),
            &self.cancellation,
        );
        if let Err(error) = &outcome {
            anstream::eprintln!(
                "{} could not complete {}: {error:#}",
                crate::style::paint(crate::style::BAD, "error:"),
                rung.id
            );
        }
        let record = runs::load(self.paths, rung)?;
        let report = record
            .as_ref()
            .and_then(|record| record.evaluations.last())
            .map(|evaluation| &evaluation.report);
        let verified = matches!(outcome, Ok(code) if code == ExitCode::SUCCESS)
            && report.is_some_and(|report| report.verdict == Verdict::Verified);
        let verdict = if outcome.is_err() {
            Verdict::Unverified
        } else {
            report
                .context("no gate result was saved; inspect .upgrade/runs and retry up")?
                .verdict
        };
        let path = summary::save_report(self.repo, rung)?;
        Ok((summary::line(rung, report, verdict, &path), verified))
    }
}
