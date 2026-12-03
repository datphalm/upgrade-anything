//! Render a report as Markdown, also used for PR descriptions and comments.

use std::collections::BTreeMap;

use crate::gate::GateReport;
use crate::plan::Rung;

use super::common::{
    exit_code, markdown_cell as cell, markdown_code_block as code_block, markdown_text as text,
    oracle_status, signal,
};
use super::{ReportDocument, ReportPage};

pub(super) fn render(document: &ReportDocument) -> String {
    let mut output = String::from("# Upgrade report\n\n## Plan overview\n\n");
    plan_table(&mut output, document);
    if document.pages.is_empty() {
        output.push_str("\nNo upgrades planned.\n");
    }
    for page in &document.pages {
        render_page(&mut output, page);
    }
    output
}

fn plan_table(output: &mut String, document: &ReportDocument) {
    output.push_str("| Rung | Ecosystem | Kind | Subject | From | To |\n");
    output.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for rung in &document.plan.rungs {
        output.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            cell(&rung.id),
            cell(&format!("{:?}", rung.query.ecosystem)),
            cell(&format!("{:?}", rung.query.kind)),
            cell(&rung.query.name),
            cell(&rung.from),
            cell(&rung.to)
        ));
    }
}

fn render_page(output: &mut String, page: &ReportPage) {
    let verdict = page
        .evaluations
        .last()
        .map_or("not evaluated", |evaluation| {
            evaluation.report.verdict.as_str()
        });
    output.push_str(&format!(
        "\n---\n\n## {}\n\n**Verdict:** {}\n\n",
        text(&page.rung.id),
        text(verdict)
    ));
    render_rung_plan(
        output,
        &page.rung,
        page.state.as_deref(),
        page.branch.as_deref(),
    );
    render_baseline(output, page);
    render_rounds(output, page);
    if let Some(report) = page.evaluations.last().map(|evaluation| &evaluation.report) {
        render_final(output, report, page.has_oracle);
    } else {
        output.push_str("## Final result\n\nNo gate evaluation is recorded for this rung.\n");
    }
}

fn render_rung_plan(output: &mut String, rung: &Rung, state: Option<&str>, branch: Option<&str>) {
    output.push_str("### Planned upgrade\n\n");
    output.push_str(&format!(
        "- Subject: {} ({:?} {:?})\n- Version: `{}` → `{}`\n- Run state: {}\n",
        text(&rung.query.name),
        rung.query.ecosystem,
        rung.query.kind,
        text(&rung.from),
        text(&rung.to),
        state.map_or("pending", |value| value)
    ));
    if let Some(url) = &rung.release_notes_url {
        output.push_str(&format!("- Release notes: `{}`\n", text(url)));
    }
    if let Some(branch) = branch {
        output.push_str(&format!("- Branch: `{}`\n", text(branch)));
    }
    output.push('\n');
}

fn render_baseline(output: &mut String, page: &ReportPage) {
    output.push_str("### Tests before upgrade\n\n");
    let Some(baseline) = &page.baseline_test else {
        output.push_str("No frozen baseline is available.\n\n");
        return;
    };
    let code = baseline.exit_code.map_or_else(
        || "terminated by signal".to_owned(),
        |value| value.to_string(),
    );
    output.push_str(&format!(
        "- Command: `{}`\n- Exit code: {}\n",
        text(&baseline.command),
        code
    ));
    let counts = outcome_counts(
        baseline
            .outcomes
            .iter()
            .map(|outcome| (outcome.outcome.as_str(), outcome.name.as_str())),
    );
    output.push_str(&format!("- Recorded outcomes: {}\n\n", counts));
    if !baseline.output_tail.is_empty() {
        output.push_str("Baseline output tail:\n");
        code_block(output, &baseline.output_tail.join("\n"));
    }
}

fn render_rounds(output: &mut String, page: &ReportPage) {
    output.push_str("### Agent rounds and gate evaluations\n\n");
    output.push_str(&format!(
        "Agent repair rounds started: {}.\n\n",
        page.rounds_started
    ));
    if page.evaluations.is_empty() {
        output.push_str(
            "No gate evaluations were saved (older run records may not include round history).\n\n",
        );
        return;
    }
    for (index, evaluation) in page.evaluations.iter().enumerate() {
        let report = &evaluation.report;
        let label = if index == 0 && evaluation.agent_round == 0 {
            "initial evaluation".to_owned()
        } else {
            format!("at agent round {}", evaluation.agent_round)
        };
        output.push_str(&format!(
            "#### Evaluation {} — {}\n\n- Verdict: {}\n- Tests: {} (baseline exit {}, current exit {})\n- Oracle: {}\n- Anti-cheat: {} ({} findings)\n\n",
            index + 1,
            label,
            text(report.verdict.as_str()),
            text(report.tests.status.as_str()),
            exit_code(report.tests.baseline_exit_code),
            exit_code(report.tests.current_exit_code),
            oracle_status(report),
            text(report.anti_cheat.status.as_str()),
            report.anti_cheat.findings.len()
        ));
        render_findings(output, report);
    }
}

fn render_final(output: &mut String, report: &GateReport, has_oracle: bool) {
    output.push_str("### Tests after upgrade\n\n");
    output.push_str(&format!(
        "- Status: {}\n- Baseline exit code: {}\n- Current exit code: {}\n",
        text(report.tests.status.as_str()),
        exit_code(report.tests.baseline_exit_code),
        exit_code(report.tests.current_exit_code)
    ));
    render_test_details(output, report);
    render_drift(output, report, has_oracle);
    render_calls(output, report);
    output.push_str("### Anti-cheat findings\n\n");
    render_findings(output, report);
    render_advisory(output, report);
    output.push_str(&format!(
        "\n### Verdict\n\n**{}**\n",
        text(report.verdict.as_str())
    ));
}

fn render_calls(output: &mut String, report: &GateReport) {
    let Some(calls) = &report.calls else {
        return;
    };
    output.push_str("### Python call replay\n\n");
    output.push_str(&format!(
        "- Status: **{}**\n- Calls replayed: {} / {} ({} comparable)\n- Recording truncated: {}\n",
        text(calls.status.as_str()),
        calls.replayed,
        calls.recorded,
        calls.comparable,
        calls.truncated
    ));
    append_bullets(output, "Call differences", &calls.failing_calls);
    append_bullets(output, "Call replay errors", &calls.errors);
    append_bullets(output, "Call coverage gaps", &calls.coverage);
    output.push('\n');
}

fn render_drift(output: &mut String, report: &GateReport, has_oracle: bool) {
    output.push_str("### Behavior drift\n\n");
    if !has_oracle {
        output.push_str("No CLI or HTTP behavior recording exists in the baseline.\n\n");
    } else if let Some(oracle) = &report.oracle {
        output.push_str(&format!(
            "Oracle status: **{}**.\n\n",
            text(oracle.status.as_str())
        ));
        for target in &oracle.targets {
            output.push_str(&format!(
                "- `{}`: {} / {} cases passed\n",
                text(&target.id),
                target.passed,
                target.total
            ));
            for case in &target.failing_cases {
                output.push_str(&format!("  - Failing case: `{}`\n", text(case)));
            }
        }
        append_bullets(output, "Oracle errors", &oracle.errors);
        output.push('\n');
    } else {
        output.push_str("Oracle replay result was not recorded.\n\n");
    }
}

fn render_advisory(output: &mut String, report: &GateReport) {
    let redhanded = &report.advisory.redhanded;
    output.push_str(&format!(
        "Advisory redhanded check: {} ({} finding(s)).\n\n",
        text(&redhanded.status),
        redhanded.finding_count
    ));
    for finding in &redhanded.findings {
        code_block(output, &finding.to_string());
    }
    append_bullets(output, "Advisory errors", &redhanded.errors);
}

fn render_test_details(output: &mut String, report: &GateReport) {
    if !report.tests.changed_tests.is_empty() {
        output.push_str("Changed or failing tests:\n");
        for test in &report.tests.changed_tests {
            output.push_str(&format!("- `{}`\n", text(test)));
        }
    }
    append_bullets(output, "Test errors", &report.tests.errors);
    if !report.tests.output_tail.is_empty() {
        output.push_str("\nUpgraded test output tail:\n");
        code_block(output, &report.tests.output_tail.join("\n"));
    }
    output.push('\n');
}

fn render_findings(output: &mut String, report: &GateReport) {
    if report.anti_cheat.findings.is_empty() {
        output.push_str("No anti-cheat findings.\n\n");
    }
    for finding in &report.anti_cheat.findings {
        output.push_str(&format!(
            "- **{} — {}** ({})\n",
            signal(finding.severity),
            text(&finding.rule),
            finding
                .paths
                .iter()
                .map(|path| text(path))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        for detail in &finding.details {
            output.push_str(&format!("  - {}\n", text(detail)));
        }
        for excerpt in &finding.excerpts {
            output.push_str(&format!(
                "  - Diff at `{}:{}` (before line {}):\n",
                text(&excerpt.path),
                excerpt.line,
                excerpt.before_line
            ));
            let before = excerpt.before.iter().map(|line| format!("- {line}"));
            let after = excerpt.after.iter().map(|line| format!("+ {line}"));
            code_block(output, &before.chain(after).collect::<Vec<_>>().join("\n"));
        }
    }
    append_bullets(output, "Anti-cheat errors", &report.anti_cheat.errors);
    output.push('\n');
}

fn outcome_counts<'a>(outcomes: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let mut counts = BTreeMap::<&str, usize>::new();
    for (outcome, _) in outcomes {
        *counts.entry(outcome).or_default() += 1;
    }
    if counts.is_empty() {
        return "unavailable".to_owned();
    }
    counts
        .into_iter()
        .map(|(name, count)| format!("{name}: {count}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn append_bullets(output: &mut String, label: &str, values: &[String]) {
    if !values.is_empty() {
        output.push_str(&format!("{label}:\n"));
        for value in values {
            output.push_str(&format!("- {}\n", text(value)));
        }
    }
}
