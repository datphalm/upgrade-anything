//! `RustAnything`: the oracle backed by the `rust-anything` crate's record and replay.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use rust_anything::app::{RecordOptions, ReplayOptions};

use super::command::{project_command, replay_command};
use super::project::prepare_project_view;
use super::{
    DriftReport, DriftTarget, Oracle, OracleRecording, OracleReplayRequest, OracleRequest,
    OracleTarget,
};
use crate::process::PROCESS_TIMEOUT_SECS;
use crate::state::write_json;

#[derive(Clone, Copy, Debug, Default)]
pub struct RustAnything;

impl Oracle for RustAnything {
    fn record(&self, request: &OracleRequest) -> Result<OracleRecording> {
        fs::create_dir_all(&request.recording_dir).with_context(|| {
            format!(
                "creating oracle recording directory {}",
                request.recording_dir.display()
            )
        })?;
        let mut targets = Vec::new();
        for (index, command) in request.cli_commands.iter().enumerate() {
            let id = format!("cli-{:03}", index + 1);
            targets.push(record_target(
                &request.repository,
                &request.recording_dir,
                id,
                "cli",
                command,
                false,
            )?);
        }
        if let Some(command) = request.http_command.as_deref() {
            targets.push(record_target(
                &request.repository,
                &request.recording_dir,
                "http".to_owned(),
                "http",
                command,
                true,
            )?);
        }
        let recording = OracleRecording {
            schema: "upgrade-anything/oracle-recording@1".to_owned(),
            targets,
        };
        write_json(request.recording_dir.join("recording.json"), &recording)?;
        Ok(recording)
    }

    fn replay(&self, request: &OracleReplayRequest) -> Result<DriftReport> {
        let mut targets = Vec::new();
        for target in &request.recording.targets {
            let project = request.recording_dir.join(&target.id).join("project");
            let command = replay_command(&project, &target.command, target.kind == "http")?;
            let outcome = rust_anything::app::replay(&ReplayOptions {
                repo: &project,
                build: Some(request.build_command.as_deref().unwrap_or(&command)),
                timeout_secs: Some(PROCESS_TIMEOUT_SECS),
                port: None,
                case: None,
            })
            .with_context(|| {
                format!("rust-anything failed replaying oracle target {}", target.id)
            })?;
            ensure!(
                outcome.skipped == 0 && outcome.total == target.cases,
                "oracle replay for {} ran {} of {} recorded cases ({} skipped)",
                target.id,
                outcome.total,
                target.cases,
                outcome.skipped
            );
            targets.push(DriftTarget {
                id: target.id.clone(),
                passed: outcome.passed,
                total: outcome.total,
                failing_cases: outcome
                    .failures
                    .into_iter()
                    .map(|failure| failure.case)
                    .collect(),
            });
        }
        let drifted = targets.iter().any(|target| target.passed != target.total);
        Ok(DriftReport {
            schema: "upgrade-anything/drift@1".to_owned(),
            drifted,
            targets,
        })
    }
}

fn record_target(
    repository: &Path,
    recording_dir: &Path,
    id: String,
    kind: &str,
    command: &str,
    http: bool,
) -> Result<OracleTarget> {
    let target_dir = recording_dir.join(&id);
    let project = target_dir.join("project");
    fs::create_dir_all(&project)
        .with_context(|| format!("creating oracle workspace {}", project.display()))?;
    prepare_project_view(repository, &project)?;
    let run = project_command(&project, command, http)?;
    let inputs = cli_inputs(&target_dir, http)?;
    let mut options = record_options(&project, &run, http);
    options.inputs = inputs.as_deref();
    let outcome = rust_anything::app::record(&options).with_context(|| {
        format!("rust-anything failed recording {kind} behavior for `{command}`")
    })?;
    ensure!(
        outcome.cases > 0 && outcome.timed_out.is_empty(),
        "oracle recording for {id} is incomplete: {} cases recorded, {} timed out",
        outcome.cases,
        outcome.timed_out.len()
    );
    let recorded_path = PathBuf::from("oracle")
        .join(&id)
        .join("project/rust/app-cases");
    Ok(OracleTarget {
        id,
        kind: kind.to_owned(),
        command: command.to_owned(),
        cases: outcome.cases,
        examples: outcome.examples,
        recorded_path,
    })
}

fn cli_inputs(target_dir: &Path, http: bool) -> Result<Option<PathBuf>> {
    if http {
        return Ok(None);
    }
    let path = target_dir.join("command.jsonl");
    fs::write(&path, "{\"name\":\"exact-command\",\"args\":[]}\n")
        .context("writing exact CLI command input")?;
    Ok(Some(path))
}

fn record_options<'a>(project: &'a Path, run: &'a [String], http: bool) -> RecordOptions<'a> {
    RecordOptions {
        repo: project,
        run,
        inputs: None,
        normalize: &[],
        name: None,
        traps: true,
        timeout_secs: Some(PROCESS_TIMEOUT_SECS),
        http: Some(http),
        port: None,
        server_args: None,
        fresh: None,
        pace_ms: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "requires a working Python interpreter and shell"]
    fn real_adapter_records_a_cli_without_touching_the_project_tree() {
        use std::fs;
        use std::path::PathBuf;

        use super::super::{Oracle, OracleRequest, RustAnything};

        let directory = tempfile::tempdir().expect("temporary directory should be available");
        let project = directory.path().join("project");
        let state = directory.path().join(".upgrade/baseline/oracle");
        fs::create_dir_all(&project).expect("project should be created");
        fs::write(project.join("app.py"), "print('ready')\n").expect("script should be written");
        let request = OracleRequest {
            repository: project.clone(),
            recording_dir: state.clone(),
            cli_commands: vec!["python3 app.py".to_owned()],
            http_command: None,
        };

        let recording = RustAnything
            .record(&request)
            .expect("behavior should be recorded");

        assert_eq!(recording.targets.len(), 1);
        assert!(state.join("cli-001/project/rust/app-cases").is_dir());
        assert!(!project.join("rust/app-cases").exists());
        assert_eq!(
            PathBuf::from("oracle/cli-001/project/rust/app-cases"),
            recording.targets[0].recorded_path
        );
    }
}
