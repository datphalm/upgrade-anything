//! Call replay: run the embedded `call_replay.py` against the upgraded checkout (and, as a
//! control, against the original code), then read and validate its per-call results.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use crate::process::{self, Cancellation};
use crate::python_runtime;

pub(crate) const SCHEMA: &str = "upgrade-anything/call-replay@1";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct ReplayOutput {
    pub(crate) schema: String,
    pub(crate) results: Vec<ReplayResult>,
    #[serde(default)]
    pub(crate) errors: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct ReplayResult {
    pub(crate) function: String,
    pub(crate) passed: bool,
    pub(crate) detail: String,
    /// For a changed return value: the recorded arguments and both results, rendered short.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) arguments: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) expected: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) actual: Option<String>,
}

impl ReplayResult {
    /// `module:function(arguments): before → after` when the values are known, else the detail.
    pub(crate) fn describe(&self) -> String {
        match (&self.arguments, &self.expected, &self.actual) {
            (Some(arguments), Some(expected), Some(actual)) => {
                format!("{}({arguments}): {expected} → {actual}", self.function)
            }
            _ => format!("{}: {}", self.function, self.detail),
        }
    }
}

pub(crate) fn validate(repository: &Path, directory: &Path) -> ReplayOutput {
    run(repository, directory, &Cancellation::default()).unwrap_or_else(|error| ReplayOutput {
        schema: SCHEMA.to_owned(),
        results: Vec::new(),
        errors: vec![format!("baseline call validation: {error:#}")],
    })
}

/// Replays the recorded calls against `target`'s code and Python environment.
pub(crate) fn run(
    target: &Path,
    directory: &Path,
    cancellation: &Cancellation,
) -> Result<ReplayOutput> {
    replay(target, target, directory, cancellation)
}

/// Replays the recorded calls against the original code and environment in `repository`, but
/// from inside `target`. A call that changes here changed without the upgrade: it depends on
/// the checkout (Git state, paths), the clock, or randomness.
pub(crate) fn control(
    repository: &Path,
    target: &Path,
    directory: &Path,
    cancellation: &Cancellation,
) -> Result<ReplayOutput> {
    replay(repository, target, directory, cancellation)
}

fn replay(
    source: &Path,
    working_directory: &Path,
    directory: &Path,
    cancellation: &Cancellation,
) -> Result<ReplayOutput> {
    let calls = directory.join("calls.jsonl");
    let script = directory.join("replay.py");
    ensure!(
        calls.is_file(),
        "call recording is missing at {}",
        calls.display()
    );
    ensure!(
        script.is_file(),
        "call replayer is missing at {}",
        script.display()
    );
    let output = process::output_cancellable(
        &mut replay_command(source, working_directory, &calls, &script)?,
        None,
        "replaying recorded Python calls",
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "call replay exited with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let result: ReplayOutput =
        serde_json::from_slice(&output.stdout).context("parsing Python call replay results")?;
    ensure!(
        result.schema == SCHEMA,
        "unsupported call replay schema {}",
        result.schema
    );
    Ok(result)
}

fn replay_command(
    source: &Path,
    working_directory: &Path,
    calls: &Path,
    script: &Path,
) -> Result<Command> {
    let virtualenv = python_runtime::interpreter(source);
    let interpreter = if virtualenv.is_file() {
        virtualenv.to_string_lossy().into_owned()
    } else if cfg!(windows) {
        "python".to_owned()
    } else {
        "python3".to_owned()
    };
    let mut paths = vec![source.to_path_buf()];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PYTHONPATH").unwrap_or_default(),
    ));
    let python_path = std::env::join_paths(paths).context("building call replay PYTHONPATH")?;
    let mut command = Command::new(interpreter);
    command
        .arg(script)
        .arg(source)
        .arg(calls)
        .current_dir(working_directory)
        .env("PYTHONPATH", python_path)
        .env("PATH", process::project_path(source)?);
    Ok(command)
}
