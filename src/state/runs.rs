//! Run records (`.upgrade/runs/<rung>.json`): the state of each rung, its repair rounds and
//! every gate evaluation.

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::{StatePaths, read_json, write_json};
use crate::gate::GateReport;
use crate::plan::Rung;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct RunRecord {
    pub schema: String,
    pub rung: Rung,
    pub state: String,
    pub branch: String,
    pub worktree: PathBuf,
    #[serde(default)]
    pub bumped: bool,
    #[serde(default)]
    pub rounds_started: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_head: Option<String>,
    #[serde(default)]
    pub evaluations: Vec<GateEvaluation>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct GateEvaluation {
    pub agent_round: u32,
    pub report: GateReport,
}

impl RunRecord {
    pub fn new(paths: &StatePaths, rung: &Rung) -> Result<Self> {
        validate_rung_id(&rung.id)?;
        Ok(Self {
            schema: "upgrade-anything/run@1".to_owned(),
            rung: rung.clone(),
            state: "in-progress".to_owned(),
            branch: format!("upgrade-anything/{}", rung.id),
            worktree: paths.worktree(&rung.id),
            bumped: false,
            rounds_started: 0,
            base_head: None,
            evaluations: Vec::new(),
        })
    }

    pub fn save(&self, paths: &StatePaths) -> Result<()> {
        write_json(record_path(paths, &self.rung.id)?, self)
    }
}

pub(crate) fn load(paths: &StatePaths, rung: &Rung) -> Result<Option<RunRecord>> {
    let path = record_path(paths, &rung.id)?;
    if !path
        .try_exists()
        .with_context(|| format!("checking run record {}", path.display()))?
    {
        return Ok(None);
    }
    let record: RunRecord = read_json(&path)?;
    ensure!(
        record.schema == "upgrade-anything/run@1",
        "unsupported run schema in {}",
        path.display()
    );
    let expected = RunRecord::new(paths, rung)?;
    ensure!(
        record.rung == *rung
            && record.branch == expected.branch
            && record.worktree == expected.worktree,
        "saved run does not match planned rung `{}`",
        rung.id
    );
    ensure!(
        valid_state(&record.state),
        "invalid run state in {}",
        path.display()
    );
    Ok(Some(record))
}

pub(crate) fn load_id(paths: &StatePaths, id: &str) -> Result<Option<RunRecord>> {
    let path = record_path(paths, id)?;
    if !path.try_exists().context("checking saved run record")? {
        return Ok(None);
    }
    let record: RunRecord = read_json(&path)?;
    ensure!(
        record.rung.id == id,
        "saved rung id does not match its path"
    );
    load(paths, &record.rung)
}

fn valid_state(state: &str) -> bool {
    matches!(
        state,
        "in-progress"
            | "verified"
            | "failed:cheated"
            | "failed:regression"
            | "failed:needs-review"
            | "failed:unverified"
            | "failed:pre-existing-failure"
    )
}

fn record_path(paths: &StatePaths, id: &str) -> Result<PathBuf> {
    validate_rung_id(id)?;
    Ok(paths.runs.join(format!("{id}.json")))
}

pub(crate) fn validate_rung_id(id: &str) -> Result<()> {
    ensure!(!id.is_empty(), "rung id cannot be empty");
    ensure!(
        id.chars()
            .all(|character| { character.is_ascii_alphanumeric() || "@/._-!".contains(character) }),
        "rung id contains unsupported path or branch characters"
    );
    ensure!(
        Path::new(id)
            .components()
            .all(|component| matches!(component, Component::Normal(_))),
        "rung id contains an unsafe path component"
    );
    ensure!(
        !id.starts_with('/') && !id.ends_with('/') && !id.contains("//"),
        "rung id contains an empty path component"
    );
    Ok(())
}
