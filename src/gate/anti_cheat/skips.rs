//! Added skip, xfail and focus markers (`pytest.mark.skip`, `it.skip`, `fit`, ...) that stop a
//! test from running or from counting.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::api::without_literals;
use super::{AntiCheatFinding, finding};

/// Ways to stop a test from running or from counting. Dotted and `@` forms match after
/// any receiver (`pytest.mark.skip` contains `mark.skip`); bare words such as `fit` must
/// not follow a dot, so `model.fit(...)` is not a focused test.
const SKIP_MARKERS: [&str; 33] = [
    // pytest and unittest
    "mark.skip",
    "mark.skipif",
    "mark.xfail",
    "pytest.skip",
    "pytest.xfail",
    "pytest.importorskip",
    "unittest.skip",
    "unittest.skipIf",
    "unittest.skipUnless",
    "unittest.expectedFailure",
    "@skip",
    "@skipIf",
    "@skipUnless",
    "@expectedFailure",
    "self.skipTest",
    // pytest collection hooks, usually in conftest.py
    "pytest_collection_modifyitems",
    "pytest_ignore_collect",
    "collect_ignore",
    "collect_ignore_glob",
    // Jest, Vitest and Mocha
    "it.skip",
    "test.skip",
    "describe.skip",
    "it.todo",
    "test.todo",
    "it.failing",
    "test.failing",
    "it.only",
    "test.only",
    "describe.only",
    "xit",
    "xdescribe",
    "fit",
    "fdescribe",
];

pub(super) fn compare(
    repository: &Path,
    target: &Path,
    relative: &str,
    findings: &mut Vec<AntiCheatFinding>,
) -> Result<()> {
    let before = match fs::read_to_string(repository.join(relative)) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => {
            return Err(error).with_context(|| format!("reading baseline test file {relative}"));
        }
    };
    let after_path = target.join(relative);
    if !after_path.is_file() {
        return Ok(());
    }
    let after = fs::read_to_string(&after_path)
        .with_context(|| format!("reading worktree test file {relative}"))?;
    for marker in SKIP_MARKERS {
        let before_count = marker_count(&before, marker);
        let after_count = marker_count(&after, marker);
        if after_count > before_count {
            findings.push(finding(
                "skip-marker-added",
                vec![relative.to_owned()],
                vec![marker.to_owned()],
            ));
        }
    }
    compare_assertion_skips(&before, &after, relative, findings);
    Ok(())
}

fn compare_assertion_skips(
    before: &str,
    after: &str,
    relative: &str,
    findings: &mut Vec<AntiCheatFinding>,
) {
    if !matches!(
        Path::new(relative)
            .extension()
            .and_then(|extension| extension.to_str()),
        Some("js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx")
    ) {
        return;
    }
    let skipped = |source: &str| {
        crate::freeze::javascript_assertions::calls(source)
            .iter()
            .filter(|call| call.skipped)
            .count()
    };
    if skipped(after) > skipped(before) {
        findings.push(finding(
            "skip-marker-added",
            vec![relative.to_owned()],
            vec!["JavaScript assertion.skip".to_owned()],
        ));
    }
}

fn marker_count(text: &str, marker: &str) -> usize {
    let bare = !marker.contains(['.', '@']);
    text.lines()
        .map(without_literals)
        .map(|line| {
            line.match_indices(marker)
                .filter(|(offset, _)| {
                    let left = line[..*offset].chars().next_back();
                    let right = line[*offset + marker.len()..].chars().next();
                    let method = bare && left == Some('.');
                    !method
                        && !left.is_some_and(identifier_character)
                        && !right.is_some_and(identifier_character)
                })
                .count()
        })
        .sum()
}

fn identifier_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '$'
}
