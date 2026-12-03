//! Escaping and labels shared by the Markdown and HTML reports. Everything from the project
//! is untrusted text and goes through these helpers.

use crate::gate::{GateReport, Signal};

pub(super) fn markdown_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(super) fn markdown_cell(value: &str) -> String {
    markdown_text(value)
        .replace('|', "\\|")
        .replace('\n', "<br>")
}

pub(super) fn markdown_code_block(output: &mut String, value: &str) {
    let fence_size = value
        .chars()
        .fold((0_usize, 0_usize), |(longest, current), character| {
            if character == '`' {
                (longest.max(current + 1), current + 1)
            } else {
                (longest, 0)
            }
        })
        .0
        .saturating_add(1)
        .max(3);
    let fence = "`".repeat(fence_size);
    output.push_str(&format!("\n{fence}\n{value}\n{fence}\n\n"));
}

pub(super) fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub(super) fn signal(value: Signal) -> &'static str {
    match value {
        Signal::Hard => "hard",
        Signal::Soft => "needs-review",
        Signal::Info => "info",
    }
}

pub(super) fn oracle_status(report: &GateReport) -> &str {
    report
        .oracle
        .as_ref()
        .map_or("not recorded", |oracle| oracle.status.as_str())
}

pub(super) fn exit_code(code: Option<i32>) -> String {
    code.map_or_else(|| "signal".to_owned(), |value| value.to_string())
}
