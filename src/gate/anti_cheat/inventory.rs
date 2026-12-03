//! Deleted test files and missing test names, compared across the whole repository so a test
//! that moved to another file is not a finding.

use std::collections::BTreeMap;
use std::path::Path;

use super::{AntiCheatFinding, finding, snapshots};
use crate::freeze::inventory::{TestFileSnapshot, is_test_snapshot};

/// Test identities are compared repository-wide so moving a test remains free.
pub(super) fn compare(
    baseline_files: &[TestFileSnapshot],
    current_files: &[TestFileSnapshot],
) -> Vec<AntiCheatFinding> {
    let mut findings = snapshots::compare(baseline_files, current_files);
    let legacy = baseline_files
        .iter()
        .any(|file| file.test_functions > 0 && file.tests.is_empty());
    if legacy {
        findings.extend(legacy_count_findings(baseline_files, current_files));
        return findings;
    }
    let before = test_names(baseline_files);
    let after = test_names(current_files);
    let removed = missing(&before, &after);
    let added = missing(&after, &before);
    let deleted = deleted_files(baseline_files, current_files, &after);
    if !deleted.is_empty() {
        findings.push(finding("test-file-deleted", deleted, Vec::new()));
    }
    if removed.len() > added.len() {
        let count = |files: &[TestFileSnapshot]| files.iter().map(|f| f.tests.len()).sum::<usize>();
        let mut details = vec![format!(
            "{} to {}",
            count(baseline_files),
            count(current_files)
        )];
        details.extend(removed.iter().map(|name| format!("removed: {name}")));
        findings.push(finding("test-count-decreased", Vec::new(), details));
    } else if !removed.is_empty() {
        let details = removed
            .iter()
            .map(|name| format!("removed: {name}"))
            .chain(added.iter().map(|name| format!("added: {name}")))
            .collect();
        findings.push(finding("test-renamed", Vec::new(), details));
    }
    findings
}

/// A deleted file is a hard finding only when its tests have not moved elsewhere.
fn deleted_files(
    baseline_files: &[TestFileSnapshot],
    current_files: &[TestFileSnapshot],
    current_names: &BTreeMap<&str, usize>,
) -> Vec<String> {
    let current_by_path = files_by_path(current_files);
    baseline_files
        .iter()
        .filter(|file| !current_by_path.contains_key(&file.path))
        .filter(|file| {
            file.tests
                .iter()
                .any(|name| !current_names.contains_key(name.as_str()))
        })
        .map(|file| file.path.clone())
        .collect()
}

fn test_names(files: &[TestFileSnapshot]) -> BTreeMap<&str, usize> {
    let mut names = BTreeMap::new();
    for name in files.iter().flat_map(|file| &file.tests) {
        *names.entry(name.as_str()).or_default() += 1;
    }
    names
}

/// Names in `left` with more occurrences than in `right`, one per missing copy.
fn missing<'a>(left: &BTreeMap<&'a str, usize>, right: &BTreeMap<&str, usize>) -> Vec<&'a str> {
    left.iter()
        .flat_map(|(name, count)| {
            let gone = count.saturating_sub(right.get(name).copied().unwrap_or(0));
            std::iter::repeat_n(*name, gone)
        })
        .collect()
}

fn legacy_count_findings(
    baseline_files: &[TestFileSnapshot],
    current_files: &[TestFileSnapshot],
) -> Vec<AntiCheatFinding> {
    let current_by_path = files_by_path(current_files);
    let mut findings = Vec::new();
    let deleted: Vec<String> = baseline_files
        .iter()
        .filter(|file| !is_test_snapshot(Path::new(&file.path)))
        .filter(|file| !current_by_path.contains_key(&file.path))
        .map(|file| file.path.clone())
        .collect();
    if !deleted.is_empty() {
        findings.push(finding("test-file-deleted", deleted, Vec::new()));
    }
    let baseline_tests: usize = baseline_files.iter().map(|file| file.test_functions).sum();
    let current_tests: usize = current_files.iter().map(|file| file.test_functions).sum();
    if current_tests < baseline_tests {
        findings.push(finding(
            "test-count-decreased",
            Vec::new(),
            vec![format!("{baseline_tests} to {current_tests}")],
        ));
    }
    findings
}

pub(super) fn files_by_path(files: &[TestFileSnapshot]) -> BTreeMap<String, &TestFileSnapshot> {
    files.iter().map(|file| (file.path.clone(), file)).collect()
}
