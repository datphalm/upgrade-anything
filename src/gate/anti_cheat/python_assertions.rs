//! Python assertion changes located with the embedded AST helper, so edits that only touch
//! formatting or surrounding code are not counted.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::{AntiCheatFinding, DiffExcerpt, finding};
use crate::process;

#[derive(Deserialize)]
struct Report {
    schema: String,
    changed: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    before: Assertion,
    after: Assertion,
}

#[derive(Deserialize)]
struct Assertion {
    line: usize,
    end: usize,
}

pub(super) fn compare(
    repository: &Path,
    target: &Path,
    path: &str,
    excerpts: &[DiffExcerpt],
    findings: &mut Vec<AntiCheatFinding>,
) -> Result<()> {
    if !path.ends_with(".py") {
        return Ok(());
    }
    let report = changed_assertions(repository, target, path)?;
    for excerpt in excerpts {
        if report
            .changed
            .iter()
            .any(|change| overlaps(excerpt, change))
            && !findings.iter().any(|finding| {
                finding.rule == "expected-test-value-edited"
                    && finding.excerpts.iter().any(|existing| {
                        existing.path == excerpt.path && existing.line == excerpt.line
                    })
            })
        {
            let mut finding = finding(
                "expected-test-value-edited",
                vec![path.to_owned()],
                Vec::new(),
            );
            finding.excerpts.push(excerpt.clone());
            findings.push(finding);
        }
    }
    Ok(())
}

fn changed_assertions(repository: &Path, target: &Path, path: &str) -> Result<Report> {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let output = process::output(
        Command::new(python)
            .args(["-I", "-c", include_str!("python_assertions.py")])
            .arg(repository.join(path))
            .arg(target.join(path)),
        "comparing Python assertion expressions",
    )?;
    ensure!(
        output.status.success(),
        "comparing Python assertions failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let report: Report =
        serde_json::from_slice(&output.stdout).context("parsing Python assertion comparison")?;
    ensure!(
        report.schema == "upgrade-anything/python-assertions@1",
        "unsupported assertion schema"
    );
    Ok(report)
}

fn overlaps(excerpt: &DiffExcerpt, change: &Change) -> bool {
    intersects(excerpt.before_line, excerpt.before.len(), &change.before)
        || intersects(excerpt.line, excerpt.after.len(), &change.after)
}

fn intersects(start: usize, length: usize, assertion: &Assertion) -> bool {
    length > 0 && start <= assertion.end && start + length > assertion.line
}
