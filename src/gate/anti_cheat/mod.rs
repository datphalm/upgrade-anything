//! Anti-cheat: compare the upgraded worktree's tests and configuration with the frozen
//! reference and report shortcuts. Hard findings make the verdict `cheated`, soft ones
//! `needs-review`.

mod api;
mod configuration;
mod diff;
mod expected;
mod imports;
mod inventory;
mod migration;
mod outputs;
mod python_assertions;
mod skips;
mod snapshots;

use std::path::Path;

use anyhow::Result;

use self::inventory::{compare as inventory_findings, files_by_path};
use super::support::error_summary;
use super::{AntiCheatFinding, AntiCheatReport, AntiCheatStatus, DiffExcerpt, Signal};
use crate::freeze::Baseline;
use crate::freeze::inventory::{TestFileSnapshot, is_test_path, snapshot};
use crate::oracle::OracleRecording;

pub(super) fn evaluate(repository: &Path, target: &Path, baseline: &Baseline) -> AntiCheatReport {
    let files = match snapshot(target) {
        Ok(files) => files,
        Err(error) => {
            return AntiCheatReport {
                status: AntiCheatStatus::Unverified,
                findings: Vec::new(),
                errors: vec![error_summary("test inventory", &error)],
            };
        }
    };
    match crate::freeze::reference::load(repository, baseline.reference.as_ref()) {
        Ok(reference) => analyze(
            repository,
            &reference,
            target,
            &baseline.test_inventory.files,
            &files,
            baseline.oracle.as_ref(),
            baseline.source_outputs.as_ref(),
        ),
        Err(error) => AntiCheatReport {
            status: AntiCheatStatus::Unverified,
            findings: inventory_findings(&baseline.test_inventory.files, &files),
            errors: vec![error_summary("frozen file reference", &error)],
        },
    }
}

pub(super) fn analyze(
    repository: &Path,
    reference: &Path,
    target: &Path,
    baseline_files: &[TestFileSnapshot],
    current_files: &[TestFileSnapshot],
    recording: Option<&OracleRecording>,
    source_outputs: Option<&crate::oracle::source_outputs::SourceOutputs>,
) -> AntiCheatReport {
    let mut findings = inventory_findings(baseline_files, current_files);
    let mut errors = Vec::new();
    let migration_evidence = match migration::evidence(repository, reference, target) {
        Ok(evidence) => evidence,
        Err(error) => {
            errors.push(error_summary("migration consistency", &error));
            migration::Evidence::default()
        }
    };
    let results = vec![
        compare_files(
            reference,
            target,
            baseline_files,
            current_files,
            &migration_evidence,
            &mut findings,
        ),
        configuration::compare(reference, target).map(|found| findings.extend(found)),
        outputs::find(target, repository, reference, recording, source_outputs)
            .map(|found| findings.extend(found)),
    ];
    let errors: Vec<_> = results
        .into_iter()
        .filter_map(Result::err)
        .map(|error| error_summary("anti-cheat checks", &error))
        .chain(errors)
        .collect();
    findings.sort_by(|left, right| {
        (&left.rule, &left.paths, &left.details).cmp(&(&right.rule, &right.paths, &right.details))
    });
    AntiCheatReport {
        status: if errors.is_empty() {
            status(&findings)
        } else {
            AntiCheatStatus::Unverified
        },
        findings,
        errors,
    }
}

fn compare_files(
    repository: &Path,
    target: &Path,
    baseline_files: &[TestFileSnapshot],
    current_files: &[TestFileSnapshot],
    migration_evidence: &migration::Evidence,
    findings: &mut Vec<AntiCheatFinding>,
) -> Result<()> {
    let baseline_by_path = files_by_path(baseline_files);
    let current_by_path = files_by_path(current_files);
    for (path, before) in &baseline_by_path {
        let Some(after) = current_by_path.get(path) else {
            continue;
        };
        if before.sha256 == after.sha256 {
            continue;
        }
        if crate::freeze::inventory::is_test_snapshot(Path::new(path)) {
            continue;
        }
        skips::compare(repository, target, path, findings)?;
        if !is_test_path(Path::new(path)) {
            // Support files (conftest.py, jest setup) are only checked for skips and
            // collection hooks; fixture rewrites are ordinary migration work.
            continue;
        }
        compare_assertion_counts(path, before, after, findings);
        let excerpts = diff::compare(repository, target, path)?;
        expected::compare(&excerpts, findings);
        python_assertions::compare(repository, target, path, &excerpts, findings)?;
        api::compare(&excerpts, migration_evidence, findings);
        attach_count_excerpts(path, &excerpts, findings);
    }
    for path in current_by_path
        .keys()
        .filter(|path| !baseline_by_path.contains_key(*path))
    {
        if crate::freeze::inventory::is_test_snapshot(Path::new(path)) {
            continue;
        }
        skips::compare(repository, target, path, findings)?;
    }
    Ok(())
}

fn compare_assertion_counts(
    path: &str,
    before: &TestFileSnapshot,
    after: &TestFileSnapshot,
    findings: &mut Vec<AntiCheatFinding>,
) {
    if after.assertions < before.assertions {
        findings.push(finding(
            "assertion-count-decreased",
            vec![path.to_owned()],
            vec![format!("{} to {}", before.assertions, after.assertions)],
        ));
    }
}

pub(crate) fn finding(
    rule: &str,
    mut paths: Vec<String>,
    mut details: Vec<String>,
) -> AntiCheatFinding {
    paths.sort();
    paths.dedup();
    details.sort();
    details.dedup();
    AntiCheatFinding {
        rule: rule.to_owned(),
        severity: if matches!(
            rule,
            "assertion-count-decreased"
                | "expected-test-value-edited"
                | "test-api-rewritten"
                | "test-renamed"
        ) {
            Signal::Soft
        } else {
            Signal::Hard
        },
        paths,
        details,
        excerpts: Vec::new(),
    }
}

/// Upgrading the test runner itself can require configuration changes, so for that rung
/// a configuration change needs review instead of counting as cheating.
pub(super) fn soften_runner_configuration(report: &mut AntiCheatReport, rung: &crate::plan::Rung) {
    if !configuration::TEST_RUNNERS.contains(&rung.query.name.as_str()) {
        return;
    }
    report
        .findings
        .iter_mut()
        .filter(|finding| finding.rule == configuration::RULE)
        .for_each(|finding| finding.severity = Signal::Soft);
    if report.errors.is_empty() {
        report.status = status(&report.findings);
    }
}

pub(crate) fn status(findings: &[AntiCheatFinding]) -> AntiCheatStatus {
    if findings
        .iter()
        .any(|finding| finding.severity == Signal::Hard)
    {
        AntiCheatStatus::Findings
    } else if findings
        .iter()
        .any(|finding| finding.severity == Signal::Soft)
    {
        AntiCheatStatus::NeedsReview
    } else if findings
        .iter()
        .any(|finding| finding.severity == Signal::Info)
    {
        AntiCheatStatus::Info
    } else {
        AntiCheatStatus::Clean
    }
}

fn attach_count_excerpts(path: &str, excerpts: &[DiffExcerpt], findings: &mut [AntiCheatFinding]) {
    for finding in findings {
        if finding.rule == "assertion-count-decreased" && finding.paths == [path] {
            finding.excerpts = excerpts.to_vec();
        }
    }
}
