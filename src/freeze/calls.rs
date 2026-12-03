//! Python call recording: run the baseline tests with the embedded `call_recorder.py`
//! installed, and load the recording that `gate` later replays with `call_replay.py`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::call_replay::{self, ReplayOutput};

const RECORDER: &str = include_str!("call_recorder.py");
const REPLAYER: &str = include_str!("call_replay.py");

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct CallRecording {
    pub(crate) schema: String,
    pub(crate) available: bool,
    pub(crate) recorded: usize,
    pub(crate) truncated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) validation: Option<ReplayOutput>,
}

pub(crate) struct Recorder {
    repository: PathBuf,
    directory: PathBuf,
}

impl Recorder {
    pub(crate) fn new(repository: &Path, baseline: &Path) -> Self {
        Self {
            repository: repository.to_path_buf(),
            directory: baseline.join("calls"),
        }
    }

    pub(crate) fn prepare(&self) -> Result<()> {
        fs::create_dir_all(&self.directory).with_context(|| {
            format!(
                "creating call recorder directory {}",
                self.directory.display()
            )
        })?;
        fs::write(self.directory.join("sitecustomize.py"), RECORDER)
            .with_context(|| format!("writing call recorder in {}", self.directory.display()))?;
        fs::write(self.directory.join("replay.py"), REPLAYER)
            .with_context(|| format!("writing call replayer in {}", self.directory.display()))?;
        fs::write(self.directory.join("calls.jsonl"), "")
            .with_context(|| format!("initializing call log in {}", self.directory.display()))?;
        Ok(())
    }

    pub(crate) fn configure<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        let recorder = self.directory.join("sitecustomize.py");
        let helper_dir = recorder.parent().unwrap_or(&self.directory);
        let mut python_path = OsString::from(helper_dir);
        if let Some(existing) = std::env::var_os("PYTHONPATH") {
            let mut paths = vec![helper_dir.to_path_buf()];
            paths.extend(std::env::split_paths(&existing));
            python_path = std::env::join_paths(paths).unwrap_or(python_path);
        }
        command
            .env("PYTHONPATH", python_path)
            .env("UPGRADE_ANYTHING_CALLS_ROOT", &self.repository)
            .env(
                "UPGRADE_ANYTHING_CALLS_FILE",
                self.directory.join("calls.jsonl"),
            )
    }

    pub(crate) fn finish(self) -> Result<CallRecording> {
        let metadata = self.directory.join("metadata.json");
        if !metadata.is_file() {
            fs::write(self.directory.join("calls.jsonl"), "").with_context(|| {
                format!(
                    "creating empty call recording in {}",
                    self.directory.display()
                )
            })?;
            return Ok(CallRecording {
                schema: "upgrade-anything/calls@1".to_owned(),
                available: false,
                recorded: 0,
                truncated: false,
                validation: None,
            });
        }
        let contents = fs::read_to_string(&metadata)
            .with_context(|| format!("reading call metadata {}", metadata.display()))?;
        let mut recording: CallRecording = serde_json::from_str(&contents)
            .with_context(|| format!("parsing call metadata {}", metadata.display()))?;
        anyhow::ensure!(
            recording.schema == "upgrade-anything/calls@1",
            "unsupported call recording schema {}",
            recording.schema
        );
        recording.validation = Some(call_replay::validate(&self.repository, &self.directory));
        Ok(recording)
    }
}
