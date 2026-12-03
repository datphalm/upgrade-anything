//! Render a report as a standalone HTML page.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::gate::GateReport;

use super::common::{exit_code, html_escape as escape, oracle_status, signal};
use super::{ReportDocument, ReportPage};

pub(super) fn render(document: &ReportDocument) -> String {
    let mut output = String::from(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Upgrade report</title><style>body{font:16px/1.5 system-ui,sans-serif;max-width:1050px;margin:2rem auto;padding:0 1rem;color:#202124}table{border-collapse:collapse;width:100%;margin:1rem 0}th,td{border:1px solid #bbb;padding:.45rem;text-align:left}pre{overflow:auto;background:#f4f4f4;padding:.8rem;border-radius:4px}code{font-family:ui-monospace,monospace}.verdict{font-size:1.25rem;font-weight:bold}article{border-top:2px solid #888;margin-top:2rem;padding-top:1rem}.finding{border-left:4px solid #b36b00;padding:.4rem .8rem;margin:.8rem 0}.hard{border-color:#b00020}.info{border-color:#287a3d}</style></head><body><h1>Upgrade report</h1><h2>Plan overview</h2><table><thead><tr><th>Rung</th><th>Ecosystem</th><th>Kind</th><th>Subject</th><th>From</th><th>To</th></tr></thead><tbody>",
    );
    for rung in &document.plan.rungs {
        let _ = write!(
            output,
            "<tr><td>{}</td><td>{:?}</td><td>{:?}</td><td>{}</td><td><code>{}</code></td><td><code>{}</code></td></tr>",
            escape(&rung.id),
            rung.query.ecosystem,
            rung.query.kind,
            escape(&rung.query.name),
            escape(&rung.from),
            escape(&rung.to)
        );
    }
    output.push_str("</tbody></table>");
    if document.pages.is_empty() {
        output.push_str("<p>No upgrades planned.</p>");
    }
    for page in &document.pages {
        render_page(&mut output, page);
    }
    output.push_str("</body></html>\n");
    output
}

fn render_page(output: &mut String, page: &ReportPage) {
    let verdict = page
        .evaluations
        .last()
        .map_or("not evaluated", |evaluation| {
            evaluation.report.verdict.as_str()
        });
    let _ = write!(
        output,
        "<article><h2>{}</h2><p class=\"verdict\">Verdict: {}</p><h3>Planned upgrade</h3><ul><li>Subject: {} ({:?} {:?})</li><li>Version: <code>{}</code> &rarr; <code>{}</code></li><li>Run state: {}</li>",
        escape(&page.rung.id),
        escape(verdict),
        escape(&page.rung.query.name),
        page.rung.query.ecosystem,
        page.rung.query.kind,
        escape(&page.rung.from),
        escape(&page.rung.to),
        escape(page.state.as_deref().unwrap_or("pending"))
    );
    append_plan_metadata(output, page);
    render_baseline(output, page);
    render_rounds(output, page);
    if let Some(report) = page.evaluations.last().map(|evaluation| &evaluation.report) {
        render_final(output, report, page.has_oracle);
    } else {
        output
            .push_str("<h3>Final result</h3><p>No gate evaluation is recorded for this rung.</p>");
    }
    output.push_str("</article>");
}

fn append_plan_metadata(output: &mut String, page: &ReportPage) {
    if let Some(url) = &page.rung.release_notes_url {
        let _ = write!(
            output,
            "<li>Release notes: <code>{}</code></li>",
            escape(url)
        );
    }
    if let Some(branch) = &page.branch {
        let _ = write!(output, "<li>Branch: <code>{}</code></li>", escape(branch));
    }
    output.push_str("</ul>");
}

fn render_baseline(output: &mut String, page: &ReportPage) {
    output.push_str("<h3>Tests before upgrade</h3>");
    let Some(baseline) = &page.baseline_test else {
        output.push_str("<p>No frozen baseline is available.</p>");
        return;
    };
    let _ = write!(
        output,
        "<ul><li>Command: <code>{}</code></li><li>Exit code: {}</li><li>Recorded outcomes: {}</li></ul>",
        escape(&baseline.command),
        escape(&exit_code(baseline.exit_code)),
        escape(&outcome_counts(
            baseline.outcomes.iter().map(|item| item.outcome.as_str())
        ))
    );
    if !baseline.output_tail.is_empty() {
        code(
            output,
            "Baseline output tail",
            &baseline.output_tail.join("\n"),
        );
    }
}

fn render_rounds(output: &mut String, page: &ReportPage) {
    let _ = write!(
        output,
        "<h3>Agent rounds and gate evaluations</h3><p>Agent repair rounds started: {}.</p>",
        page.rounds_started
    );
    if page.evaluations.is_empty() {
        output.push_str("<p>No gate evaluations were saved (older run records may not include round history).</p>");
        return;
    }
    for (index, evaluation) in page.evaluations.iter().enumerate() {
        let report = &evaluation.report;
        let label = if index == 0 && evaluation.agent_round == 0 {
            "initial evaluation".to_owned()
        } else {
            format!("at agent round {}", evaluation.agent_round)
        };
        let _ = write!(
            output,
            "<h4>Evaluation {} — {}</h4><ul><li>Verdict: {}</li><li>Tests: {} (baseline exit {}, current exit {})</li><li>Oracle: {}</li><li>Anti-cheat: {} ({} findings)</li></ul>",
            index + 1,
            escape(&label),
            escape(report.verdict.as_str()),
            escape(report.tests.status.as_str()),
            escape(&exit_code(report.tests.baseline_exit_code)),
            escape(&exit_code(report.tests.current_exit_code)),
            escape(oracle_status(report)),
            escape(report.anti_cheat.status.as_str()),
            report.anti_cheat.findings.len()
        );
        render_findings(output, report);
    }
}

fn render_final(output: &mut String, report: &GateReport, has_oracle: bool) {
    let _ = write!(
        output,
        "<h3>Tests after upgrade</h3><ul><li>Status: {}</li><li>Baseline exit code: {}</li><li>Current exit code: {}</li></ul>",
        escape(report.tests.status.as_str()),
        escape(&exit_code(report.tests.baseline_exit_code)),
        escape(&exit_code(report.tests.current_exit_code))
    );
    list(
        output,
        "Changed or failing tests",
        &report.tests.changed_tests,
    );
    list(output, "Test errors", &report.tests.errors);
    if !report.tests.output_tail.is_empty() {
        code(
            output,
            "Upgraded test output tail",
            &report.tests.output_tail.join("\n"),
        );
    }
    render_drift(output, report, has_oracle);
    render_calls(output, report);
    output.push_str("<h3>Anti-cheat findings</h3>");
    render_findings(output, report);
    let redhanded = &report.advisory.redhanded;
    let _ = write!(
        output,
        "<p>Advisory redhanded check: {} ({} finding(s)).</p>",
        escape(&redhanded.status),
        redhanded.finding_count
    );
    for finding in &redhanded.findings {
        code(output, "Advisory finding", &finding.to_string());
    }
    list(output, "Advisory errors", &redhanded.errors);
    let _ = write!(
        output,
        "<h3>Verdict</h3><p class=\"verdict\">{}</p>",
        escape(report.verdict.as_str())
    );
}

fn render_calls(output: &mut String, report: &GateReport) {
    let Some(calls) = &report.calls else {
        return;
    };
    let _ = write!(
        output,
        "<h3>Python call replay</h3><p>Status: <strong>{}</strong>; {} / {} calls replayed ({} comparable); recording truncated: {}</p>",
        escape(calls.status.as_str()),
        calls.replayed,
        calls.recorded,
        calls.comparable,
        calls.truncated
    );
    list(output, "Call differences", &calls.failing_calls);
    list(output, "Call replay errors", &calls.errors);
    list(output, "Call coverage gaps", &calls.coverage);
}

fn render_drift(output: &mut String, report: &GateReport, has_oracle: bool) {
    output.push_str("<h3>Behavior drift</h3>");
    if !has_oracle {
        output.push_str("<p>No CLI or HTTP behavior recording exists in the baseline.</p>");
        return;
    }
    let Some(oracle) = &report.oracle else {
        output.push_str("<p>Oracle replay result was not recorded.</p>");
        return;
    };
    let _ = write!(
        output,
        "<p>Oracle status: <strong>{}</strong></p><ul>",
        escape(oracle.status.as_str())
    );
    for target in &oracle.targets {
        let _ = write!(
            output,
            "<li><code>{}</code>: {} / {} cases passed",
            escape(&target.id),
            target.passed,
            target.total
        );
        if !target.failing_cases.is_empty() {
            let cases = target
                .failing_cases
                .iter()
                .map(|case| escape(case))
                .collect::<Vec<_>>()
                .join(", ");
            let _ = write!(output, "; failing: {cases}");
        }
        output.push_str("</li>");
    }
    output.push_str("</ul>");
    list(output, "Oracle errors", &oracle.errors);
}

fn render_findings(output: &mut String, report: &GateReport) {
    if report.anti_cheat.findings.is_empty() {
        output.push_str("<p>No anti-cheat findings.</p>");
    }
    for finding in &report.anti_cheat.findings {
        let class = signal(finding.severity);
        let _ = write!(
            output,
            "<div class=\"finding {class}\"><strong>{class} — {}</strong><p>{}</p>",
            escape(&finding.rule),
            escape(&finding.paths.join(", "))
        );
        list(output, "Details", &finding.details);
        for excerpt in &finding.excerpts {
            let _ = write!(
                output,
                "<p>Diff at <code>{}:{}</code> (before line {}):</p>",
                escape(&excerpt.path),
                excerpt.line,
                excerpt.before_line
            );
            let lines = excerpt
                .before
                .iter()
                .map(|line| format!("- {line}"))
                .chain(excerpt.after.iter().map(|line| format!("+ {line}")))
                .collect::<Vec<_>>()
                .join("\n");
            pre(output, &lines);
        }
        output.push_str("</div>");
    }
    list(output, "Anti-cheat errors", &report.anti_cheat.errors);
}

fn outcome_counts<'a>(outcomes: impl Iterator<Item = &'a str>) -> String {
    let mut counts = BTreeMap::<&str, usize>::new();
    for outcome in outcomes {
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

fn list(output: &mut String, title: &str, items: &[String]) {
    if items.is_empty() {
        return;
    }
    let _ = write!(output, "<h4>{}</h4><ul>", escape(title));
    for item in items {
        let _ = write!(output, "<li>{}</li>", escape(item));
    }
    output.push_str("</ul>");
}

fn code(output: &mut String, title: &str, value: &str) {
    let _ = write!(output, "<h4>{}</h4>", escape(title));
    pre(output, value);
}

fn pre(output: &mut String, value: &str) {
    let _ = write!(output, "<pre><code>{}</code></pre>", escape(value));
}
