//! `status`: the plan, the baseline and each rung's state, as a table or JSON.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Serialize;

use crate::plan::{Plan, Rung};
use crate::process;
use crate::state::Canonical;
use crate::state::{StatePaths, read_json, runs};
use crate::style;

#[derive(Debug, Serialize)]
pub struct StatusReport {
    pub schema: String,
    pub plan: Plan,
    pub rungs: Vec<RungStatus>,
}

#[derive(Debug, Serialize)]
pub struct RungStatus {
    pub id: String,
    pub state: String,
    pub branch: Option<String>,
    pub worktree: Option<PathBuf>,
}

pub fn run(repo: &Path, json: bool) -> Result<()> {
    let report = report(repo)?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report).context("serializing status")?
        );
    } else {
        anstream::print!("{}", table(&report));
    }
    Ok(())
}

pub fn report(repo: &Path) -> Result<StatusReport> {
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    let paths = StatePaths::new(&repo);
    let plan: Plan = read_json(&paths.plan).context("reading upgrade plan; run `plan` first")?;
    ensure!(
        plan.schema == "upgrade-anything/plan@1",
        "unsupported plan schema"
    );
    let branches = branches(&repo)?;
    let rungs = plan
        .rungs
        .iter()
        .map(|rung| rung_status(&paths, rung, &branches))
        .collect::<Result<Vec<_>>>()?;
    Ok(StatusReport {
        schema: "upgrade-anything/status@1".to_owned(),
        plan,
        rungs,
    })
}

fn rung_status(paths: &StatePaths, rung: &Rung, branches: &BTreeSet<String>) -> Result<RungStatus> {
    let expected = runs::RunRecord::new(paths, rung)?;
    let branch = branches
        .contains(&expected.branch)
        .then_some(expected.branch);
    let worktree = expected.worktree;
    let worktree = worktree
        .try_exists()
        .with_context(|| format!("checking worktree {}", worktree.display()))?
        .then_some(worktree);
    let record = runs::load(paths, rung)?;
    let state = record.map_or_else(
        || {
            if branch.is_some() || worktree.is_some() {
                "in-progress"
            } else {
                "pending"
            }
            .to_owned()
        },
        |record| record.state,
    );
    Ok(RungStatus {
        id: rung.id.clone(),
        state,
        branch,
        worktree,
    })
}

fn branches(repo: &Path) -> Result<BTreeSet<String>> {
    let output = process::output(
        Command::new("git")
            .args([
                "for-each-ref",
                "--format=%(refname:short)",
                "refs/heads/upgrade-anything/",
            ])
            .current_dir(repo),
        "listing upgrade branches",
    )?;
    ensure!(
        output.status.success(),
        "listing upgrade branches failed ({})",
        output.status
    );
    let names = String::from_utf8(output.stdout).context("reading upgrade branch names")?;
    Ok(names.lines().map(str::to_owned).collect())
}

fn table(report: &StatusReport) -> String {
    let header = format!(
        "{:<30} {:<18} {:<18} {:<28} BRANCH",
        "RUNG", "FROM", "TO", "STATE"
    );
    let mut output = format!("{}\n", style::paint(style::DIM, header));
    for (rung, status) in report.plan.rungs.iter().zip(&report.rungs) {
        // Pad before painting: escape codes would otherwise count toward the column width.
        output.push_str(&format!(
            "{:<30} {:<18} {:<18} {} {}\n",
            rung.id,
            rung.from,
            rung.to,
            style::status(format!("{:<28}", status.state)),
            style::paint(style::DIM, status.branch.as_deref().unwrap_or("-"))
        ));
    }
    if report.rungs.is_empty() {
        output.push_str("No upgrades planned.\n");
    }
    output
}
