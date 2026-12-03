//! `recorded-output-pasted`: a recorded CLI/HTTP output that appears in more source files
//! after the upgrade than before.

use std::path::Path;

use anyhow::Result;

use super::{AntiCheatFinding, finding};
use crate::oracle::OracleRecording;
use crate::oracle::source_outputs::{self, SourceOutputs};

pub(super) fn find(
    target: &Path,
    repository: &Path,
    reference: &Path,
    recording: Option<&OracleRecording>,
    baseline: Option<&SourceOutputs>,
) -> Result<Vec<AntiCheatFinding>> {
    Ok(
        source_outputs::find_increases(target, repository, reference, recording, baseline)?
            .into_iter()
            .map(|path| finding("recorded-output-pasted", vec![path], Vec::new()))
            .collect(),
    )
}
