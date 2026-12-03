//! Python interpreters: the project's `.venv` interpreter, and creating or verifying the
//! exact Python version a runtime rung targets (with `uv` when it is available).

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, ensure};

use crate::ecosystem::EcosystemKind;
use crate::plan::Rung;
use crate::process::{self, Cancellation};
use crate::state::StatePaths;
use crate::version::SubjectKind;

/// The system Python command. On Windows `python3` is usually the Microsoft Store stub.
pub(crate) const SYSTEM_PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

pub(crate) fn target(rung: &Rung) -> Option<&str> {
    (rung.query.ecosystem == EcosystemKind::Python && rung.query.kind == SubjectKind::Runtime)
        .then_some(rung.to.as_str())
}

pub(crate) fn unavailable(
    repo: &Path,
    rung: Option<&Rung>,
    cancellation: &Cancellation,
) -> Option<String> {
    let version = rung.and_then(target)?;
    if !process::executable_on_path("uv") {
        return Some(
            "uv is required for Python runtime rungs; provision it with uv before running this rung"
                .to_owned(),
        );
    }
    verify(repo, version, cancellation)
        .err()
        .map(|error| format!("{error:#}"))
}

pub(crate) fn bin_directory(repo: &Path) -> PathBuf {
    repo.join(if cfg!(windows) {
        ".venv/Scripts"
    } else {
        ".venv/bin"
    })
}

pub(crate) fn interpreter(repo: &Path) -> PathBuf {
    bin_directory(repo).join(if cfg!(windows) {
        "python.exe"
    } else {
        "python"
    })
}

pub(crate) fn create(
    repo: &Path,
    paths: &StatePaths,
    version: &str,
    cancellation: &Cancellation,
) -> Result<()> {
    run_uv(
        repo,
        paths,
        &["python", "install", version, "--no-bin", "--no-registry"],
        "installing Python runtime",
        cancellation,
    )?;
    run_uv(
        repo,
        paths,
        &[
            "venv",
            "--allow-existing",
            "--managed-python",
            "--no-python-downloads",
            "--python",
            version,
            ".venv",
        ],
        "creating runtime virtual environment",
        cancellation,
    )?;
    verify(repo, version, cancellation)
}

fn run_uv(
    repo: &Path,
    paths: &StatePaths,
    args: &[&str],
    stage: &str,
    cancellation: &Cancellation,
) -> Result<()> {
    let output = process::output_cancellable(
        Command::new("uv")
            .args(args)
            .args(["--no-config", "--no-progress"])
            .env("UV_PYTHON_INSTALL_DIR", paths.root.join("python"))
            .env("UV_CACHE_DIR", paths.cache.join("uv"))
            .current_dir(repo),
        None,
        stage,
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "{stage} failed with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(())
}

pub(crate) fn verify(repo: &Path, version: &str, cancellation: &Cancellation) -> Result<()> {
    let python = interpreter(repo);
    let output = process::output_cancellable(
        Command::new(&python)
            .args([
                "-I",
                "-c",
                "import sys; print('.'.join(map(str, sys.version_info[:3])))",
            ])
            .current_dir(repo),
        None,
        &format!("checking Python runtime {version} at {}", python.display()),
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "checking Python runtime {version} failed with {}",
        output.status
    );
    let actual = String::from_utf8_lossy(&output.stdout);
    ensure!(
        actual.trim() == version,
        "Python runtime mismatch: rung requires {version}, virtual environment runs {}",
        actual.trim()
    );
    Ok(())
}
