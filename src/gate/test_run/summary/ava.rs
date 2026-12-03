//! AVA summary lines (`N tests passed`, `N known failures`, ...).

pub(super) fn test_count(lines: &[String]) -> Option<usize> {
    let lines = lines
        .iter()
        .map(|line| super::without_ansi_colors(line))
        .collect::<Vec<_>>();
    let start = lines.iter().rposition(|line| is_result(line))?;
    let words = lines[start].split_whitespace().collect::<Vec<_>>();
    let [count, "test" | "tests", "passed"] = words.as_slice() else {
        // AVA omits the passed count on failure, so a failed count is not a total.
        return None;
    };
    let mut total = count.parse::<usize>().ok()?;
    let mut seen = [false; 3];
    for line in &lines[start + 1..] {
        if line.trim().is_empty() {
            continue;
        }
        let Some((index, count)) = additional_count(line) else {
            break;
        };
        if seen[index] {
            return None;
        }
        seen[index] = true;
        total = total.checked_add(count.parse::<usize>().ok()?)?;
    }
    Some(total)
}

fn is_result(line: &str) -> bool {
    let words = line.split_whitespace().collect::<Vec<_>>();
    matches!(
        words.as_slice(),
        [_, "test" | "tests", "passed" | "failed", ..] | [_, "hook" | "hooks", "failed", ..]
    )
}

fn additional_count(line: &str) -> Option<(usize, &str)> {
    let words = line.split_whitespace().collect::<Vec<_>>();
    match words.as_slice() {
        [count, "known", "failure" | "failures"] => Some((0, count)),
        [count, "test" | "tests", "skipped"] => Some((1, count)),
        [count, "test" | "tests", "todo"] => Some((2, count)),
        _ => None,
    }
}

pub(super) fn reports_failure(line: &str) -> bool {
    let words = line.split_whitespace().collect::<Vec<_>>();
    match words.as_slice() {
        [count, "test" | "tests" | "hook" | "hooks", "failed"] => {
            count.parse::<usize>().is_ok_and(|count| count > 0)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::gate::test_run::summary::test_count;

    fn count(lines: &[&str]) -> Option<usize> {
        test_count(
            &lines
                .iter()
                .map(|line| (*line).to_owned())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn ava_totals_include_known_failures_skips_and_todos() {
        assert_eq!(count(&["  84 tests passed"]), Some(84));
        assert_eq!(count(&["1 test passed"]), Some(1));
        assert_eq!(count(&["0 tests passed"]), Some(0));
        assert_eq!(
            count(&[
                "\u{1b}[32m  84 tests passed\u{1b}[0m",
                "",
                "1 known failure",
                "2 tests skipped",
                "3 tests todo",
                "----------|---------|----------|---------|---------|",
                "All files | 0 | 0 | 0 | 0 |",
            ]),
            Some(90)
        );
        assert_eq!(count(&["1 test passed", "2 known failures"]), Some(3));
    }

    #[test]
    fn incomplete_or_invalid_ava_totals_remain_unknown() {
        for lines in [
            vec!["2 tests failed"],
            vec!["2 tests skipped", "1 test todo"],
            vec!["84 tests passed [12:00:00]"],
            vec!["logged 84 tests passed"],
            vec!["unknown tests passed"],
            vec!["84 tests passed", "unknown tests skipped"],
            vec!["84 tests passed", "1 test skipped", "1 test skipped"],
            vec!["18446744073709551615 tests passed", "1 test todo"],
        ] {
            assert_eq!(count(&lines), None, "{lines:?}");
        }
    }

    #[test]
    fn ava_uses_the_last_result_and_does_not_count_later_log_lines() {
        assert_eq!(
            count(&[
                "84 tests passed",
                "coverage report follows",
                "2 tests skipped",
            ]),
            Some(84)
        );
        assert_eq!(
            count(&["84 tests passed", "1 test passed", "1 test skipped"]),
            Some(2)
        );
        assert_eq!(count(&["84 tests passed", "1 test failed"]), None);
        assert_eq!(count(&["84 tests passed", "unknown tests passed"]), None);
    }
}
