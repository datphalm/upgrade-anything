//! Upgrade bypass checks: confirm the rung's package was really upgraded and that the code
//! still uses it, rather than pinning it back or vendoring the old version.

mod bypass;
mod manifest;
mod source;

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use super::anti_cheat::{finding, status};
use super::support::error_summary;
use super::{AntiCheatFinding, AntiCheatReport, AntiCheatStatus};
use crate::plan::{Plan, Rung};
use crate::process;
use crate::state::{StatePaths, read_json, runs};

pub(super) fn check(
    repository: &Path,
    target: &Path,
    rung: Option<&Rung>,
    report: &mut AntiCheatReport,
) -> Option<Rung> {
    let selected = match findings(repository, target, rung) {
        Ok((selected, findings)) => {
            report.findings.extend(findings);
            selected
        }
        Err(error) => {
            report.errors.push(error_summary("rung integrity", &error));
            None
        }
    };
    report.findings.sort_by(|left, right| {
        (&left.rule, &left.paths, &left.details).cmp(&(&right.rule, &right.paths, &right.details))
    });
    report.status = if report.errors.is_empty() {
        status(&report.findings)
    } else {
        AntiCheatStatus::Unverified
    };
    selected
}

fn findings(
    repository: &Path,
    target: &Path,
    explicit: Option<&Rung>,
) -> Result<(Option<Rung>, Vec<AntiCheatFinding>)> {
    let rung = explicit
        .cloned()
        .map_or_else(|| infer_rung(repository, target), |rung| Ok(Some(rung)))?;
    let Some(rung) = rung else {
        return Ok((None, Vec::new()));
    };
    let baseline: crate::freeze::Baseline =
        read_json(StatePaths::new(repository).baseline.join("baseline.json"))?;
    let reference = crate::freeze::reference::load(repository, baseline.reference.as_ref())?;
    let mut findings = manifest::check(&reference, target, &rung)?;
    findings.extend(bypass::check(&reference, target, &rung)?);
    Ok((Some(rung), findings))
}

fn infer_rung(repository: &Path, target: &Path) -> Result<Option<Rung>> {
    let paths = StatePaths::new(repository);
    if !paths.plan.try_exists().context("checking upgrade plan")? {
        return Ok(None);
    }
    let plan: Plan = read_json(&paths.plan)?;
    ensure!(
        plan.schema == "upgrade-anything/plan@1",
        "unsupported upgrade plan schema"
    );
    for rung in &plan.rungs {
        if let Some(record) = runs::load(&paths, rung)?
            && record.worktree == target
        {
            return Ok(Some(rung.clone()));
        }
    }
    if let Some(rung) = branch_rung(target, &plan)? {
        return Ok(Some(rung));
    }
    if target == repository || plan.rungs.is_empty() {
        return Ok(None);
    }
    if plan.rungs.len() == 1 {
        return Ok(plan.rungs.into_iter().next());
    }
    bail!("cannot identify the selected rung for this worktree")
}

fn branch_rung(target: &Path, plan: &Plan) -> Result<Option<Rung>> {
    let output = process::output(
        Command::new("git")
            .args(["branch", "--show-current"])
            .current_dir(target),
        "reading worktree branch",
    )?;
    if !output.status.success() {
        return Ok(None);
    }
    let branch = String::from_utf8_lossy(&output.stdout);
    let Some(id) = branch.trim().strip_prefix("upgrade-anything/") else {
        return Ok(None);
    };
    let rung = plan
        .rungs
        .iter()
        .find(|rung| rung.id == id)
        .with_context(|| format!("branch rung {id} is missing from the plan"))?;
    Ok(Some(rung.clone()))
}

#[cfg(test)]
mod tests;
