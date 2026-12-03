//! Terminal styling: a small, restrained palette. Results get a color and a one-character mark,
//! labels and paths are dimmed, and everything else keeps the terminal's own colors.
//!
//! Styled text is printed with `anstream::println!`, which drops the styles when the output is
//! not a terminal, when `NO_COLOR` is set, or on consoles without ANSI support, so logs, pipes
//! and CI output stay plain. Text that is also stored or returned (reports, MCP results) goes
//! through [`plain`] first.

use std::fmt::Display;

use anstyle::{AnsiColor, Color, Style};

use crate::gate::Verdict;

pub(crate) const BOLD: Style = Style::new().bold();
pub(crate) const DIM: Style = Style::new().dimmed();
pub(crate) const GOOD: Style = color(AnsiColor::Green);
pub(crate) const BAD: Style = color(AnsiColor::Red);
pub(crate) const WARN: Style = color(AnsiColor::Yellow);

/// Width of the label column in key–value output (`verdict`, `tests`, `Python calls`, ...).
pub(crate) const LABEL_WIDTH: usize = 14;

const fn color(color: AnsiColor) -> Style {
    Style::new().fg_color(Some(Color::Ansi(color)))
}

pub(crate) fn paint(style: Style, text: impl Display) -> String {
    format!("{style}{text}{style:#}")
}

/// A dimmed label padded to the label column, followed by its value.
pub(crate) fn field(label: &str, value: impl Display) -> String {
    format!("{}{value}", paint(DIM, format!("{label:<LABEL_WIDTH$}")))
}

/// `1 call`, `5 calls`: the count with the word in singular or plural (`s` appended).
pub(crate) fn count(count: usize, word: &str) -> String {
    if count == 1 {
        format!("1 {word}")
    } else {
        format!("{count} {word}s")
    }
}

/// One progress line under the rung being upgraded: `  · installing dependencies`.
pub(crate) fn step(text: impl Display) {
    anstream::println!("  {} {text}", paint(DIM, "·"));
}

/// A progress line that reports a problem, in the warning color on stderr.
pub(crate) fn warning_step(text: impl Display) {
    anstream::eprintln!("  {} {}", paint(DIM, "·"), paint(WARN, text));
}

/// The mark and color of a verdict: ✓ verified, ✗ regression or cheated, ! needs review or a
/// pre-existing failure, ? unverified.
pub(crate) fn verdict_style(verdict: Verdict) -> (&'static str, Style) {
    match verdict {
        Verdict::Verified => ("✓", GOOD),
        Verdict::Regression => ("✗", BAD),
        Verdict::Cheated => ("✗", BAD.bold()),
        Verdict::NeedsReview | Verdict::PreExistingFailure => ("!", WARN),
        Verdict::Unverified => ("?", WARN),
    }
}

/// `✓ verified`, `✗ regression`, ... in the verdict's color.
pub(crate) fn verdict(verdict: Verdict) -> String {
    let (mark, style) = verdict_style(verdict);
    paint(style, format!("{mark} {verdict}"))
}

/// A status word from a report (`passed`, `clean`, `drifted`, ...) in a matching color. Padding
/// around the word is kept, so a column can be padded before it is painted.
pub(crate) fn status(status: impl Display) -> String {
    let text = status.to_string();
    let style = match text.trim() {
        "passed" | "clean" | "verified" => GOOD,
        "regression" | "drifted" | "findings" | "cheated" => BAD,
        "unverified" | "needs-review" | "pre-existing-failure" => WARN,
        _ => Style::new(),
    };
    // Run states read `failed:<verdict>`; color them by the verdict.
    if let Some(verdict) = text.trim().strip_prefix("failed:") {
        let styled = self::status(verdict);
        return styled.replace(verdict, &text);
    }
    paint(style, text)
}

/// Whether styled text printed to stdout keeps its styles. A child process whose output is
/// captured and relayed sees a pipe, so it is told to style its output when this is true.
pub(crate) fn stdout_is_styled() -> bool {
    anstream::AutoStream::choice(&std::io::stdout()) != anstream::ColorChoice::Never
}

/// The text without styles, for output that is stored or parsed.
pub(crate) fn plain(text: &str) -> String {
    anstream::adapter::strip_str(text).to_string()
}

#[cfg(test)]
mod tests {
    use super::{field, plain, verdict};
    use crate::gate::Verdict;

    #[test]
    fn styled_text_strips_back_to_the_plain_words() {
        assert_eq!(plain(&verdict(Verdict::Verified)), "✓ verified");
        assert_eq!(plain(&verdict(Verdict::Unverified)), "? unverified");
        assert_eq!(plain(&field("tests", "passed")), "tests         passed");
        assert_eq!(super::count(1, "call"), "1 call");
        assert_eq!(super::count(5, "call"), "5 calls");
    }
}
