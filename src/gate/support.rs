//! Small helpers for the gate: temporary directories, PATH lookups, error summaries.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

pub(super) fn create_temp_directory(prefix: &str) -> Result<PathBuf> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("reading system clock")?
        .as_nanos();
    let base = std::env::temp_dir();
    for attempt in 0..100_u32 {
        let path = base.join(format!("upgrade-anything-{prefix}-{}-{attempt}", timestamp));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("creating temporary directory {}", path.display()));
            }
        }
    }
    bail!("could not create a unique temporary directory")
}

pub(super) fn error_summary(stage: &str, error: &anyhow::Error) -> String {
    format!("{stage} could not be completed: {error:#}")
}
