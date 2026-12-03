//! Behavior oracles: record CLI and HTTP output at freeze time and replay it against the
//! upgraded checkout to report drift.

mod command;
mod fake;
mod project;
mod rust_anything;
pub(crate) mod source_outputs;

use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

pub use fake::FakeOracle;
pub use rust_anything::RustAnything;

pub(crate) fn prepare_replay_project(
    repository: &std::path::Path,
    project: &std::path::Path,
) -> Result<()> {
    project::prepare_project_view(repository, project)
}

#[derive(Clone, Debug)]
pub struct OracleRequest {
    pub repository: PathBuf,
    pub recording_dir: PathBuf,
    pub cli_commands: Vec<String>,
    pub http_command: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct OracleTarget {
    pub id: String,
    pub kind: String,
    pub command: String,
    pub cases: usize,
    pub examples: usize,
    pub recorded_path: PathBuf,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct OracleRecording {
    pub schema: String,
    pub targets: Vec<OracleTarget>,
}

#[derive(Clone, Debug)]
pub struct OracleReplayRequest {
    pub recording_dir: PathBuf,
    pub recording: OracleRecording,
    pub build_command: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DriftTarget {
    pub id: String,
    pub passed: usize,
    pub total: usize,
    pub failing_cases: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct DriftReport {
    pub schema: String,
    pub drifted: bool,
    pub targets: Vec<DriftTarget>,
}

pub trait Oracle {
    fn record(&self, request: &OracleRequest) -> Result<OracleRecording>;

    fn replay(&self, request: &OracleReplayRequest) -> Result<DriftReport>;
}
