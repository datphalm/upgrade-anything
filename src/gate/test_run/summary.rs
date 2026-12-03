//! Read pass/fail counts from test runner output when there is no JUnit file.

mod ava;
mod mocha;

pub(super) fn reports_failure(lines: &[String]) -> bool {
    lines.iter().any(|line| {
        let line = without_ansi_colors(line);
        if ava::reports_failure(&line) || mocha::reports_failure(&line) {
            return true;
        }
        let Some((label, counts)) = line.trim().split_once(':') else {
            return false;
        };
        matches!(label, "Test Suites" | "Tests" | "Snapshots")
            && counts.split(',').any(|count| {
                let mut words = count.split_whitespace();
                words
                    .next()
                    .and_then(|value| value.parse::<usize>().ok())
                    .is_some_and(|count| count > 0)
                    && words.next() == Some("failed")
            })
    })
}

pub(super) fn test_count(lines: &[String]) -> Option<usize> {
    let reported = lines.iter().rev().find_map(|line| {
        let line = without_ansi_colors(line);
        let line = line.trim();
        if let Some(count) = line
            .strip_prefix("# tests ")
            .or_else(|| line.strip_prefix("ℹ tests "))
        {
            return count.trim().parse().ok();
        }
        if let Some(counts) = line.strip_prefix("Tests:") {
            return counts.split(',').find_map(|count| {
                let words = count.split_whitespace().collect::<Vec<_>>();
                (words.len() == 2 && words[1] == "total")
                    .then(|| words[0].parse().ok())
                    .flatten()
            });
        }
        let words = line.split_whitespace().collect::<Vec<_>>();
        (words.len() >= 4 && words[0] == "Ran" && matches!(words[2], "test" | "tests"))
            .then(|| words[1].parse().ok())
            .flatten()
    });
    reported
        .or_else(|| mocha::test_count(lines))
        .or_else(|| ava::test_count(lines))
}

fn without_ansi_colors(line: &str) -> String {
    let mut characters = line.chars().peekable();
    let mut plain = String::new();
    while let Some(character) = characters.next() {
        if character == '\u{1b}' && characters.peek() == Some(&'[') {
            characters.next();
            for character in characters.by_ref() {
                if ('@'..='~').contains(&character) {
                    break;
                }
            }
        } else {
            plain.push(character);
        }
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::test_count;

    #[test]
    fn recognizes_reported_runner_totals_including_zero_and_colors() {
        for (line, expected) in [
            ("# tests 12", 12),
            ("ℹ tests 0", 0),
            (
                "\u{1b}[32mTests: 2 failed, 30 passed, 32 total\u{1b}[0m",
                32,
            ),
            ("Ran 1 test in 0.001s", 1),
            ("Ran 48 tests in 3s", 48),
        ] {
            assert_eq!(test_count(&[line.into()]), Some(expected), "{line}");
        }
    }

    #[test]
    fn unknown_or_partial_summaries_do_not_invent_a_count() {
        for line in [
            "logged tests 100",
            "Tests: 20 passed",
            "Test Suites: 12 total",
            "# tests unavailable",
            "Ran unexpected tests in 3s",
        ] {
            assert_eq!(test_count(&[line.into()]), None, "{line}");
        }
        assert_eq!(test_count(&[]), None);
    }
}
