//! Diff each test file against its reference copy and parse the hunks into excerpts.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::gate::DiffExcerpt;
use crate::process;

pub(super) fn compare(
    repository: &Path,
    target: &Path,
    relative: &str,
) -> Result<Vec<DiffExcerpt>> {
    let output = process::output(
        Command::new("git")
            .args([
                "diff",
                "--no-index",
                "--no-ext-diff",
                "--no-textconv",
                "--no-color",
                "--diff-algorithm=myers",
                "--unified=0",
                "--",
            ])
            .arg(repository.join(relative))
            .arg(target.join(relative)),
        &format!("comparing test file {relative}"),
    )?;
    ensure!(
        output.status.success() || output.status.code() == Some(1),
        "cannot compare test file {relative}"
    );
    parse(&String::from_utf8_lossy(&output.stdout), relative)
}

fn parse(diff: &str, path: &str) -> Result<Vec<DiffExcerpt>> {
    let mut excerpts: Vec<DiffExcerpt> = Vec::new();
    for line in diff.lines() {
        if line.starts_with("@@ ") {
            excerpts.push(header(line, path)?);
        } else if let Some(excerpt) = excerpts.last_mut() {
            if let Some(line) = line.strip_prefix('-') {
                excerpt.before.push(line.to_owned());
            } else if let Some(line) = line.strip_prefix('+') {
                excerpt.after.push(line.to_owned());
            }
        }
    }
    Ok(excerpts)
}

fn header(line: &str, path: &str) -> Result<DiffExcerpt> {
    let mut fields = line.split_whitespace().skip(1);
    let before = fields.next().context("missing original diff range")?;
    let after = fields.next().context("missing current diff range")?;
    Ok(DiffExcerpt {
        path: path.to_owned(),
        before_line: range_start(before)?,
        line: range_start(after)?,
        before: Vec::new(),
        after: Vec::new(),
    })
}

fn range_start(range: &str) -> Result<usize> {
    let number = range
        .trim_start_matches(['-', '+'])
        .split(',')
        .next()
        .context("empty diff range")?;
    Ok(number
        .parse::<usize>()
        .context("invalid diff line number")?
        .max(1))
}
