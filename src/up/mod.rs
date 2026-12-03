//! `up`: the one-command flow. Resolve the target, check the repository, plan, reuse or
//! record the baseline, run every rung with the agent and print a summary.

mod agent;
mod baseline;
mod execution;
mod preflight;
mod summary;
mod target;

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result};

use crate::go::Agent;
use crate::plan::{self, Plan, Rung};
use crate::state::Canonical;
use crate::state::StatePaths;

pub fn run(
    repo: &Path,
    target_text: &str,
    offline: bool,
    requested_agent: Option<&str>,
    rounds: u32,
    agent_timeout: Duration,
) -> Result<ExitCode> {
    agent::validate_command(requested_agent)?;
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    preflight::require_clean(&repo)?;
    let selector = target::resolve(&repo, target_text)?;
    run_target(
        &repo,
        &selector,
        offline,
        requested_agent,
        rounds,
        agent_timeout,
    )
}

fn run_target(
    repo: &Path,
    selector: &target::Selector,
    offline: bool,
    requested_agent: Option<&str>,
    rounds: u32,
    agent_timeout: Duration,
) -> Result<ExitCode> {
    let saved_plan = plan::create(repo, Some(&selector.only), Some(&selector.to), offline)
    .context("planning failed; check the target and registry/cache availability, or retry without --offline")?;
    let paths = StatePaths::new(repo);
    let rungs = selected_rungs(&saved_plan, selector)?;
    if rungs.is_empty() {
        println!(
            "{} is already at target {}; no upgrade rung is needed.",
            selector.display, selector.version
        );
        return Ok(ExitCode::SUCCESS);
    }
    let source_head = preflight::head(repo)?;
    baseline::ensure_current(repo, &paths, &source_head)?;
    preflight::require_clean(repo)?;
    let detection = agent::resolve(requested_agent);
    let agent = detection.command.as_deref().map(|command| Agent {
        command,
        rounds,
        timeout: agent_timeout,
    });
    if rounds == 0 {
        let repairs = "off (--rounds 0); each rung is evaluated once";
        anstream::println!("{}", crate::style::field("repairs", repairs));
    } else {
        detection.print();
    }
    execution::run(
        repo,
        &paths,
        &rungs,
        agent.as_ref(),
        &detection,
        &selector.display,
        source_head,
    )
}

fn selected_rungs<'a>(plan: &'a Plan, selector: &target::Selector) -> Result<Vec<&'a Rung>> {
    anyhow::ensure!(
        plan.schema == "upgrade-anything/plan@1",
        "unsupported plan schema"
    );
    let rungs = plan
        .rungs
        .iter()
        .filter(|rung| rung.query == selector.query)
        .collect::<Vec<_>>();
    if rungs.is_empty() {
        anyhow::ensure!(
            plan.starting_versions
                .iter()
                .any(|starting| starting.query == selector.query),
            "the selected package is missing from the plan"
        );
        return Ok(rungs);
    }
    Ok(rungs)
}

#[cfg(test)]
mod tests;
