//! Node runtime rungs: check that the target Node version is the one that will actually run
//! the tests before anything is installed or committed.

use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

use crate::ecosystem::EcosystemKind;
use crate::plan::Rung;
use crate::process::{self, Cancellation};
use crate::version::SubjectKind;

pub(crate) fn unavailable(
    repo: &Path,
    rung: Option<&Rung>,
    cancellation: &Cancellation,
) -> Option<String> {
    let rung = rung.filter(|rung| {
        rung.query.ecosystem == EcosystemKind::Node && rung.query.kind == SubjectKind::Runtime
    })?;
    verify(repo, &rung.to, cancellation)
        .err()
        .map(|error| format!("{error:#}"))
}

pub(crate) fn verify(repo: &Path, version: &str, cancellation: &Cancellation) -> Result<()> {
    let output = process::output_cancellable(
        Command::new("node")
            .arg("--version")
            .current_dir(repo)
            .env("PATH", process::project_path(repo)?),
        None,
        "checking Node runtime; install the target Node version before running this rung",
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "checking Node runtime {version} failed with {}",
        output.status
    );
    let actual = String::from_utf8_lossy(&output.stdout);
    ensure!(
        actual.trim().trim_start_matches('v') == version,
        "Node runtime mismatch: rung requires {version}, current interpreter runs {}; install the target Node version before running this rung",
        actual.trim()
    );
    Ok(())
}
