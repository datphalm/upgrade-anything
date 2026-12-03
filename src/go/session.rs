//! One rung's session: prepare or resume the worktree, install, run repair rounds until the
//! gate passes or rounds run out, and save every evaluation.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use super::guard::Fingerprint;
use super::{Agent, commit, install, manifest, task};
use crate::gate::{self, GateReport, TestStatus, Verdict};
use crate::plan::Plan;
use crate::process::Cancellation;
use crate::state::runs::{GateEvaluation, RunRecord};
use crate::state::{StatePaths, checkpoint};
use crate::style;
use crate::worktree;

pub(super) struct Upgrade<'a> {
    pub repo: &'a Path,
    pub paths: &'a StatePaths,
    pub plan: &'a Plan,
    pub record: RunRecord,
    pub cancellation: Cancellation,
}

impl Upgrade<'_> {
    pub(super) fn execute(&mut self, agent: Option<&Agent>, resume: bool) -> Result<GateReport> {
        let rung = &self.record.rung;
        anstream::println!(
            "\n{}  {}",
            style::paint(style::BOLD, &rung.id),
            style::paint(style::DIM, format!("{} → {}", rung.from, rung.to))
        );
        self.prepare_worktree(resume)?;
        if !self.record.bumped {
            manifest::bump_manifest(&self.record.worktree, self.plan, &self.record.rung)?;
            self.record.bumped = true;
            self.record.save(self.paths)?;
        }
        let report = self.agent_loop(agent)?;
        if report.verdict == Verdict::Verified {
            commit::worktree(&self.record.worktree, &self.record.rung, &self.cancellation)?;
        }
        Ok(report)
    }

    fn prepare_worktree(&mut self, resume: bool) -> Result<()> {
        worktree::isolate_lint_configuration(self.repo)?;
        if self.record.worktree.exists() {
            ensure!(resume, "worktree already exists; use --resume");
            worktree::validate(self.repo, &self.record.worktree, &self.record.branch)?;
        } else {
            if !resume {
                ensure!(
                    !worktree::branch_exists(self.repo, &self.record.branch)?,
                    "upgrade branch already exists"
                );
                if self.record.base_head.is_none() {
                    self.record.base_head = Some(worktree::head(self.repo)?);
                }
            }
            self.record.state = "in-progress".to_owned();
            self.record.save(self.paths)?;
            worktree::create(self.repo, &self.record, &self.cancellation)?;
            checkpoint::restore(self.paths, &self.record)?;
        }
        self.record.state = "in-progress".to_owned();
        self.record.save(self.paths)
    }

    fn agent_loop(&mut self, agent: Option<&Agent>) -> Result<GateReport> {
        let (mut report, mut install_error) = self.install_and_evaluate()?;
        self.save_evaluation(&report)?;
        let Some(agent) = agent else {
            return Ok(report);
        };
        while report.verdict != Verdict::Verified && self.record.rounds_started < agent.rounds {
            if let Some(change) = self.agent_round(agent, &report, install_error.as_deref())? {
                // Never evaluate against state the agent could have rewritten.
                gate::mark_tampered(&mut report, change);
                self.save_evaluation(&report)?;
                break;
            }
            (report, install_error) = self.install_and_evaluate()?;
            self.save_evaluation(&report)?;
        }
        Ok(report)
    }

    /// Runs one repair round. Returns how the agent reached outside its worktree, if it did.
    fn agent_round(
        &mut self,
        agent: &Agent,
        report: &GateReport,
        install_error: Option<&str>,
    ) -> Result<Option<&'static str>> {
        let round = self.record.rounds_started + 1;
        style::step(format!("agent round {round} of {}", agent.rounds));
        let task_path = self.record.worktree.join("TASK.md");
        let rung = &self.record.rung;
        task::write_task(
            &task_path,
            rung,
            report,
            install_error,
            self.paths,
            &self.cancellation,
        )?;
        let log = self
            .paths
            .runs
            .join(format!("{}-round-{round}.log", rung.id));
        let fingerprint = Fingerprint::capture(self.repo, self.paths)?;
        let problem = task::run_agent(
            &self.record.worktree,
            agent,
            &task_path,
            round,
            &log,
            &self.cancellation,
        )?;
        if let Some(problem) = problem {
            style::warning_step(format!(
                "agent round {round} {problem}; checking its changes anyway (log: {})",
                crate::state::shown(&log)
            ));
        }
        self.record.rounds_started = round;
        self.record.save(self.paths)?;
        fs::remove_file(&task_path).context("removing agent task")?;
        fingerprint.changes(self.repo, self.paths)
    }

    fn save_evaluation(&mut self, report: &GateReport) -> Result<()> {
        self.record.evaluations.push(GateEvaluation {
            agent_round: self.record.rounds_started,
            report: report.clone(),
        });
        self.record.save(self.paths)
    }

    fn install_and_evaluate(&self) -> Result<(GateReport, Option<String>)> {
        style::step("installing dependencies");
        let install_error = install::install(
            &self.record.worktree,
            &self.plan.inventory.ecosystems,
            &self.record.rung,
            self.paths,
            &self.cancellation,
        )
        .err()
        .map(|error| format!("{error:#}"));
        ensure!(
            !self.cancellation.requested(),
            "upgrade interrupted by Ctrl+C"
        );
        style::step("running the tests and checks");
        let mut report = gate::evaluate_report(
            self.repo,
            &self.record.worktree,
            &self.record.rung,
            &self.cancellation,
        )?;
        if let Some(error) = &install_error {
            note_install_error(&mut report, error);
        }
        style::step(style::verdict(report.verdict));
        ensure!(
            !self.cancellation.requested(),
            "upgrade interrupted by Ctrl+C"
        );
        Ok((report, install_error))
    }

    pub(super) fn interrupt(&mut self) -> Result<()> {
        if self.record.worktree.join(".git").is_file() {
            checkpoint::save(self.paths, &self.record)?;
            worktree::remove(self.repo, &self.record.worktree, &self.record.branch)?;
        }
        self.record.state = "in-progress".to_owned();
        self.record.save(self.paths)
    }
}

/// A failed install cannot prove anything: the verdict is at best unverified, and the tests
/// say why unless they already show a regression.
fn note_install_error(report: &mut GateReport, error: &str) {
    if matches!(
        report.verdict,
        Verdict::Verified | Verdict::PreExistingFailure
    ) {
        report.verdict = Verdict::Unverified;
    }
    if report.tests.status != TestStatus::Regression {
        report.tests.status = TestStatus::Unverified;
    }
    report
        .tests
        .errors
        .push(format!("dependency installation failed: {error}"));
}
