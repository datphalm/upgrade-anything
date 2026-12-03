//! `FakeOracle`: an in-memory oracle with scripted recordings and drift, for tests.

use anyhow::Result;

use super::{DriftReport, Oracle, OracleRecording, OracleReplayRequest, OracleRequest};

#[derive(Clone, Debug)]
pub struct FakeOracle {
    pub recording: OracleRecording,
    pub drift: DriftReport,
}

impl FakeOracle {
    pub fn new(recording: OracleRecording, drift: DriftReport) -> Self {
        Self { recording, drift }
    }
}

impl Oracle for FakeOracle {
    fn record(&self, _request: &OracleRequest) -> Result<OracleRecording> {
        Ok(self.recording.clone())
    }

    fn replay(&self, _request: &OracleReplayRequest) -> Result<DriftReport> {
        Ok(self.drift.clone())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::oracle::{DriftTarget, OracleTarget};

    #[test]
    fn fake_oracle_returns_configured_recording_and_replay() {
        let recording = OracleRecording {
            schema: "upgrade-anything/oracle-recording@1".to_owned(),
            targets: vec![OracleTarget {
                id: "cli-001".to_owned(),
                kind: "cli".to_owned(),
                command: "python3 app.py".to_owned(),
                cases: 2,
                examples: 1,
                recorded_path: PathBuf::from("oracle/cli-001/rust/app-cases"),
            }],
        };
        let drift = DriftReport {
            schema: "upgrade-anything/drift@1".to_owned(),
            drifted: true,
            targets: vec![DriftTarget {
                id: "cli-001".to_owned(),
                passed: 1,
                total: 2,
                failing_cases: vec!["example-001".to_owned()],
            }],
        };
        let oracle = FakeOracle::new(recording.clone(), drift.clone());
        let request = OracleRequest {
            repository: PathBuf::from("project"),
            recording_dir: PathBuf::from(".upgrade/baseline/oracle"),
            cli_commands: vec!["python3 app.py".to_owned()],
            http_command: None,
        };
        let replay_request = OracleReplayRequest {
            recording_dir: request.recording_dir.clone(),
            recording,
            build_command: None,
        };

        assert_eq!(
            oracle.record(&request).expect("fake records"),
            oracle.recording
        );
        assert_eq!(oracle.replay(&replay_request).expect("fake replays"), drift);
    }
}
