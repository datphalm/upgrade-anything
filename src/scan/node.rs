//! Node usage scan through the embedded `node_scan.cjs`.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use super::RawScan;
use crate::process::{self, Cancellation};

const NODE_HELPER: &str = include_str!("node_scan.cjs");

pub(super) fn scan(
    repo: &Path,
    package: &str,
    version: &str,
    cancellation: &Cancellation,
) -> Result<RawScan> {
    let output = process::output_cancellable(
        Command::new("node")
            .args(["-e", NODE_HELPER])
            .arg(repo)
            .arg(package)
            .arg(version)
            .current_dir(repo),
        None,
        "running Node usage scan",
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "Node usage scan failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    serde_json::from_slice(&output.stdout).context("parsing Node usage scan")
}
