//! Pick the rung `go` runs: the one asked for, or the next one in the plan that is not done,
//! and check its branch.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use super::ensure_success;
use crate::plan::{Plan, Rung};
use crate::process;
use crate::state::{StatePaths, runs};

pub(super) fn select(
    plan: &Plan,
    requested: Option<&str>,
    resume: bool,
    repo: &Path,
    paths: &StatePaths,
) -> Result<Rung> {
    if let Some(id) = requested {
        return plan
            .rungs
            .iter()
            .find(|rung| rung.id == id)
            .cloned()
            .with_context(|| format!("rung `{id}` is not in the plan"));
    }
    for rung in &plan.rungs {
        let record = runs::load(paths, rung)?;
        if resume {
            if record.is_some_and(|record| record.state != "verified") {
                return Ok(rung.clone());
            }
        } else if record.is_none()
            && !branch_exists(repo, &format!("upgrade-anything/{}", rung.id))?
        {
            return Ok(rung.clone());
        }
    }
    bail!(if resume {
        "no interrupted or failed rung is available to resume"
    } else {
        "no unstarted rung remains in the plan"
    })
}

pub(crate) fn branch_exists(repo: &Path, branch: &str) -> Result<bool> {
    let reference = format!("refs/heads/{branch}");
    let output = process::output(
        Command::new("git")
            .args(["show-ref", "--quiet", "--verify", &reference])
            .current_dir(repo),
        "checking upgrade branches",
    )?;
    if output.status.code() == Some(1) {
        return Ok(false);
    }
    ensure_success(&output, "checking upgrade branches")?;
    Ok(true)
}
