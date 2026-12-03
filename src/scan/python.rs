//! Python usage scan through the embedded `python_ast.py`.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use super::RawScan;
use crate::process::{self, Cancellation};

const AST_HELPER: &str = include_str!("python_ast.py");

pub(super) fn scan(
    repo: &Path,
    package: &str,
    version: &str,
    cancellation: &Cancellation,
) -> Result<RawScan> {
    let interpreter = python_interpreter(repo);
    let output = process::output_cancellable(
        Command::new(&interpreter)
            .args(["-c", AST_HELPER])
            .arg(repo)
            .arg(package)
            .arg(version)
            .current_dir(repo),
        None,
        &format!("running Python AST usage scan with {interpreter}"),
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "Python AST usage scan failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    serde_json::from_slice(&output.stdout).context("parsing Python AST usage scan")
}

fn python_interpreter(repo: &Path) -> String {
    let environment = if cfg!(windows) {
        repo.join(".venv/Scripts/python.exe")
    } else {
        repo.join(".venv/bin/python")
    };
    if environment.is_file() {
        environment.to_string_lossy().into_owned()
    } else if cfg!(windows) {
        "python".to_owned()
    } else {
        "python3".to_owned()
    }
}
