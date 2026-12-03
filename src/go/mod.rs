//! `go`: run one rung end to end. Create the worktree, bump the manifest, install, run the
//! agent's repair rounds, gate each round and commit the result on the rung's branch.

use std::path::Path;
use std::process::{ExitCode, Output};
use std::time::Duration;

use anyhow::{Context, Result, ensure};

mod commit;
mod guard;
mod install;
mod manifest;
mod selection;
mod session;
mod task;

pub(crate) use commit::is_generated as generated_path;

use crate::ecosystem::{EcosystemInventory, EcosystemKind};
use crate::gate::{self, GateReport, Verdict};
use crate::plan::Plan;
use crate::process::Cancellation;
use crate::state::Canonical;
use crate::state::runs::{self, RunRecord, validate_rung_id};
use crate::state::{StatePaths, read_json};
use crate::version::number::Number;
use session::Upgrade;

/// The repair agent: a shell command containing `{task}`, run at most `rounds` times, each
/// round stopped after `timeout`.
pub struct Agent<'a> {
    pub command: &'a str,
    pub rounds: u32,
    pub timeout: Duration,
}

pub fn run(
    repo: &Path,
    requested_rung: Option<&str>,
    next: bool,
    agent: Option<&Agent>,
    resume: bool,
) -> Result<ExitCode> {
    let cancellation = Cancellation::install_ctrlc_handler()?;
    run_inner(
        repo,
        requested_rung,
        next,
        agent,
        resume,
        None,
        &cancellation,
    )
}

pub(crate) fn run_rung(
    repo: &Path,
    rung_id: &str,
    agent: Option<&Agent>,
    resume: bool,
    base_head: Option<&str>,
    cancellation: &Cancellation,
) -> Result<ExitCode> {
    run_inner(
        repo,
        Some(rung_id),
        false,
        agent,
        resume,
        base_head,
        cancellation,
    )
}

fn run_inner(
    repo: &Path,
    requested_rung: Option<&str>,
    next: bool,
    agent: Option<&Agent>,
    resume: bool,
    base_head: Option<&str>,
    cancellation: &Cancellation,
) -> Result<ExitCode> {
    ensure!(
        if resume {
            !next
        } else {
            requested_rung.is_some() ^ next
        },
        "choose --resume, or exactly one of --rung or --next"
    );
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    let paths = StatePaths::new(&repo);
    let plan: Plan = read_json(&paths.plan).context("reading upgrade plan")?;
    ensure!(
        plan.schema == "upgrade-anything/plan@1",
        "unsupported plan schema"
    );
    let rung = selection::select(&plan, requested_rung, resume, &repo, &paths)?;
    validate_rung_id(&rung.id)?;
    ensure!(
        Number::parse(rung.query.ecosystem, &rung.to).is_some(),
        "rung target is not a stable version"
    );
    let record = prepare_record(&paths, &rung, resume, base_head)?;
    let mut upgrade = Upgrade {
        repo: &repo,
        paths: &paths,
        plan: &plan,
        record,
        cancellation: cancellation.clone(),
    };
    let outcome = upgrade.execute(agent, resume);
    if upgrade.cancellation.requested() {
        upgrade.interrupt()?;
        anyhow::bail!(
            "upgrade interrupted by Ctrl+C; worktree cleaned and progress saved for go --resume"
        );
    }
    finish(&paths, &mut upgrade.record, outcome, base_head.is_none())
}

fn prepare_record(
    paths: &StatePaths,
    rung: &crate::plan::Rung,
    resume: bool,
    base_head: Option<&str>,
) -> Result<RunRecord> {
    match (resume, runs::load(paths, rung)?) {
        (true, Some(record)) => {
            ensure!(
                record.state != "verified" || base_head.is_some(),
                "rung `{}` is already verified",
                rung.id
            );
            if let Some(base_head) = base_head {
                ensure!(
                    record.base_head.as_deref() == Some(base_head),
                    "saved run for {} starts from a different commit; inspect its branch/report and rerun up in a fresh clone of the intended HEAD",
                    rung.id
                );
            }
            Ok(record)
        }
        (true, None) => anyhow::bail!("no saved run is available for rung `{}`", rung.id),
        (false, Some(_)) => {
            anyhow::bail!("rung `{}` already has a saved run; use --resume", rung.id)
        }
        (false, None) => {
            let mut record = RunRecord::new(paths, rung)?;
            record.base_head = base_head.map(str::to_owned);
            Ok(record)
        }
    }
}

fn finish(
    paths: &StatePaths,
    record: &mut RunRecord,
    outcome: Result<GateReport>,
    print_summary: bool,
) -> Result<ExitCode> {
    record.state = match &outcome {
        Ok(report) if report.verdict == Verdict::Verified => "verified".to_owned(),
        Ok(report) => format!("failed:{}", report.verdict),
        Err(_) => "failed:unverified".to_owned(),
    };
    record.save(paths)?;
    let report = outcome?;
    if print_summary {
        anstream::print!("{}", gate::styled_summary(&report));
        anstream::println!("{}", crate::style::field("branch", &record.branch));
        if report.verdict != Verdict::Verified {
            let worktree = crate::state::shown(&record.worktree);
            anstream::println!("{}", crate::style::field("worktree", worktree));
        }
    }
    Ok(if report.verdict == Verdict::Verified {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub(super) fn find_ecosystem(
    inventories: &[EcosystemInventory],
    kind: EcosystemKind,
) -> Result<&EcosystemInventory> {
    inventories
        .iter()
        .find(|inventory| inventory.ecosystem == kind)
        .context("rung ecosystem is not in the plan inventory")
}

pub(super) fn ensure_success(output: &Output, stage: &str) -> Result<()> {
    ensure!(
        output.status.success(),
        "{stage} failed ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}

#[cfg(test)]
mod tests;
