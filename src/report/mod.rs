//! `report`: build the report document for one rung or all rungs from their run records.

mod common;
mod html;
mod markdown;

use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::freeze::Baseline;
use crate::plan::{Plan, Rung};
use crate::state::Canonical;
use crate::state::runs::GateEvaluation;
use crate::state::{StatePaths, read_json, runs};

pub fn run(repo: &Path, rung_id: Option<&str>, format: &str, pr_body: bool) -> Result<()> {
    print!("{}", render(repo, rung_id, format, pr_body)?);
    Ok(())
}

pub(crate) fn render(
    repo: &Path,
    rung_id: Option<&str>,
    format: &str,
    pr_body: bool,
) -> Result<String> {
    ensure!(matches!(format, "md" | "html"), "format must be md or html");
    ensure!(!pr_body || format == "md", "--pr-body requires --format md");
    let document = load(repo, rung_id)?;
    Ok(if format == "html" {
        html::render(&document)
    } else {
        markdown::render(&document)
    })
}

pub(crate) struct ReportDocument {
    pub plan: Plan,
    pub pages: Vec<ReportPage>,
}

pub(crate) struct ReportPage {
    pub rung: Rung,
    pub state: Option<String>,
    pub branch: Option<String>,
    pub rounds_started: u32,
    pub evaluations: Vec<GateEvaluation>,
    pub baseline_test: Option<crate::freeze::TestRun>,
    pub has_oracle: bool,
}

fn load(repo: &Path, rung_id: Option<&str>) -> Result<ReportDocument> {
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    let paths = StatePaths::new(&repo);
    let plan: Plan = read_json(&paths.plan).context("reading upgrade plan; run `plan` first")?;
    ensure!(
        plan.schema == "upgrade-anything/plan@1",
        "unsupported plan schema"
    );
    let baseline = read_baseline(&paths)?;
    let selected = plan
        .rungs
        .iter()
        .filter(|rung| rung_id.is_none_or(|id| rung.id == id))
        .collect::<Vec<_>>();
    if let Some(id) = rung_id {
        ensure!(!selected.is_empty(), "rung `{id}` is not in the plan");
    }
    let pages = selected
        .into_iter()
        .map(|rung| build_page(&paths, rung, baseline.as_ref()))
        .collect::<Result<Vec<_>>>()?;
    Ok(ReportDocument { plan, pages })
}

fn read_baseline(paths: &StatePaths) -> Result<Option<Baseline>> {
    let path = paths.baseline.join("baseline.json");
    if !path
        .try_exists()
        .with_context(|| format!("checking baseline {}", path.display()))?
    {
        return Ok(None);
    }
    let baseline: Baseline = read_json(&path)?;
    ensure!(
        baseline.schema == "upgrade-anything/baseline@1",
        "unsupported baseline schema {}",
        baseline.schema
    );
    Ok(Some(baseline))
}

fn build_page(paths: &StatePaths, rung: &Rung, baseline: Option<&Baseline>) -> Result<ReportPage> {
    let run = runs::load(paths, rung)?;
    Ok(ReportPage {
        rung: rung.clone(),
        state: run.as_ref().map(|record| record.state.clone()),
        branch: run.as_ref().map(|record| record.branch.clone()),
        rounds_started: run.as_ref().map_or(0, |record| record.rounds_started),
        evaluations: run.map_or_else(Vec::new, |record| record.evaluations),
        baseline_test: baseline.map(|record| record.test.clone()),
        has_oracle: baseline.is_some_and(|record| record.oracle.is_some()),
    })
}
