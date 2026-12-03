//! CLI/HTTP drift: replay the recorded commands against the upgraded checkout through an
//! oracle and summarize what changed.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use super::support::{create_temp_directory, error_summary};
use super::{OracleReport, ReplayStatus};
use crate::oracle::{self, DriftReport, Oracle, OracleRecording, OracleReplayRequest};
use crate::state::StatePaths;

pub(super) fn evaluate(
    target: &Path,
    repository: &Path,
    recording: &OracleRecording,
    oracle: &dyn Oracle,
    runtime_error: Option<&str>,
) -> OracleReport {
    if let Some(error) = runtime_error {
        return unavailable(format!("oracle replay could not be completed: {error}"));
    }
    let error = match replay_oracle(target, repository, recording, oracle).and_then(|report| {
        validate_coverage(recording, &report)?;
        Ok(report)
    }) {
        Ok(report) => return summarize_drift(report),
        Err(error) => error_summary("oracle replay", &error),
    };
    unavailable(error)
}

fn unavailable(error: String) -> OracleReport {
    OracleReport {
        status: ReplayStatus::Unverified,
        drifted: false,
        targets: Vec::new(),
        errors: vec![error],
    }
}

fn summarize_drift(report: DriftReport) -> OracleReport {
    let mut targets = report.targets;
    for target in &mut targets {
        target.failing_cases.sort();
    }
    targets.sort_by(|left, right| left.id.cmp(&right.id));
    let drifted = report.drifted
        || targets
            .iter()
            .any(|target| target.passed != target.total || !target.failing_cases.is_empty());
    OracleReport {
        status: if drifted {
            ReplayStatus::Drifted
        } else {
            ReplayStatus::Clean
        },
        drifted,
        targets,
        errors: Vec::new(),
    }
}

fn replay_oracle(
    target: &Path,
    repository: &Path,
    recording: &OracleRecording,
    oracle: &dyn Oracle,
) -> Result<DriftReport> {
    ensure!(
        recording.schema == "upgrade-anything/oracle-recording@1",
        "unsupported oracle recording schema {}",
        recording.schema
    );
    validate_targets(recording)?;
    let staged = create_temp_directory("oracle")?;
    let stage_result = stage_recording(target, repository, recording, &staged);
    let report = match stage_result {
        Ok(()) => oracle.replay(&OracleReplayRequest {
            recording_dir: staged.clone(),
            recording: recording.clone(),
            build_command: None,
        }),
        Err(error) => Err(error),
    };
    fs::remove_dir_all(&staged)
        .with_context(|| format!("removing temporary oracle directory {}", staged.display()))?;
    report
}

fn validate_targets(recording: &OracleRecording) -> Result<()> {
    ensure!(
        !recording.targets.is_empty(),
        "oracle recording has no targets"
    );
    let mut ids = std::collections::BTreeSet::new();
    for target in &recording.targets {
        let mut components = Path::new(&target.id).components();
        ensure!(
            matches!(components.next(), Some(std::path::Component::Normal(_)))
                && components.next().is_none(),
            "unsafe oracle target id {}",
            target.id
        );
        ensure!(
            ids.insert(&target.id),
            "duplicate oracle target id {}",
            target.id
        );
        ensure!(
            target.cases > 0,
            "oracle target {} has no recorded cases",
            target.id
        );
    }
    Ok(())
}

fn validate_coverage(recording: &OracleRecording, report: &DriftReport) -> Result<()> {
    ensure!(
        report.schema == "upgrade-anything/drift@1",
        "unsupported drift schema {}",
        report.schema
    );
    ensure!(
        report.targets.len() == recording.targets.len(),
        "oracle replay target coverage does not match the recording"
    );
    for expected in &recording.targets {
        let matching = report
            .targets
            .iter()
            .filter(|actual| actual.id == expected.id)
            .collect::<Vec<_>>();
        ensure!(
            matching.len() == 1,
            "oracle replay must return exactly one result for {}",
            expected.id
        );
        let actual = matching[0];
        ensure!(
            actual.total == expected.cases,
            "oracle replay for {} covered {} of {} recorded cases",
            expected.id,
            actual.total,
            expected.cases
        );
        ensure!(
            actual.passed <= actual.total,
            "oracle replay passed count exceeds total for {}",
            expected.id
        );
    }
    Ok(())
}

fn stage_recording(
    target: &Path,
    repository: &Path,
    recording: &OracleRecording,
    staged: &Path,
) -> Result<()> {
    let baseline_oracle = StatePaths::new(repository).baseline.join("oracle");
    for target_recording in &recording.targets {
        let project = staged.join(&target_recording.id).join("project");
        oracle::prepare_replay_project(target, &project)?;
        let source_cases = baseline_oracle
            .join(&target_recording.id)
            .join("project/rust/app-cases");
        if source_cases.is_dir() {
            copy_tree(&source_cases, &project.join("rust/app-cases"))?;
        }
    }
    Ok(())
}

fn copy_tree(source: &Path, destination: &Path) -> Result<()> {
    if source.is_dir() {
        fs::create_dir_all(destination)
            .with_context(|| format!("creating copied directory {}", destination.display()))?;
        let mut entries = fs::read_dir(source)
            .with_context(|| format!("reading {}", source.display()))?
            .collect::<std::io::Result<Vec<_>>>()
            .with_context(|| format!("listing {}", source.display()))?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            copy_tree(&entry.path(), &destination.join(entry.file_name()))?;
        }
    } else {
        fs::copy(source, destination).with_context(|| {
            format!("copying {} to {}", source.display(), destination.display())
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::evaluate;
    use crate::oracle::{DriftReport, DriftTarget, FakeOracle, OracleRecording, OracleTarget};

    #[test]
    fn oracle_replay_requires_every_frozen_target_and_case() {
        let repository = tempfile::tempdir().unwrap();
        let recording = OracleRecording {
            schema: "upgrade-anything/oracle-recording@1".into(),
            targets: vec![OracleTarget {
                id: "cli-001".into(),
                kind: "cli".into(),
                command: "app".into(),
                cases: 2,
                examples: 0,
                recorded_path: Default::default(),
            }],
        };
        for (id, passed, total, expected) in [
            ("cli-001", 1, 1, "unverified"),
            ("other-target", 2, 2, "unverified"),
            ("cli-001", 3, 2, "unverified"),
            ("cli-001", 1, 2, "drifted"),
            ("cli-001", 2, 2, "clean"),
        ] {
            let oracle = FakeOracle::new(
                recording.clone(),
                DriftReport {
                    schema: "upgrade-anything/drift@1".into(),
                    drifted: false,
                    targets: vec![DriftTarget {
                        id: id.into(),
                        passed,
                        total,
                        failing_cases: Vec::new(),
                    }],
                },
            );
            let report = evaluate(
                repository.path(),
                repository.path(),
                &recording,
                &oracle,
                None,
            );
            assert_eq!(report.status, expected, "{report:?}");
        }
        let oracle = FakeOracle::new(
            recording.clone(),
            DriftReport {
                schema: "upgrade-anything/drift@1".into(),
                drifted: false,
                targets: Vec::new(),
            },
        );
        assert_eq!(
            evaluate(
                repository.path(),
                repository.path(),
                &recording,
                &oracle,
                None
            )
            .status,
            "unverified"
        );
    }
}
