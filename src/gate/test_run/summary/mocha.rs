//! Mocha summary lines (`N passing`, `N failing`).

pub(super) fn test_count(lines: &[String]) -> Option<usize> {
    let lines = lines
        .iter()
        .map(|line| super::without_ansi_colors(line))
        .collect::<Vec<_>>();
    let (start, mut total) = lines
        .iter()
        .enumerate()
        .rev()
        .find_map(|(index, line)| passing_count(line).map(|count| (index, count)))?;
    let mut seen = [false; 2];
    for line in &lines[start + 1..] {
        let words = line.split_whitespace().collect::<Vec<_>>();
        if words.is_empty() {
            continue;
        }
        let index = match words.as_slice() {
            [_, "pending"] => 0,
            [_, "failing"] => 1,
            _ => break,
        };
        if seen[index] {
            return None;
        }
        seen[index] = true;
        total = total.checked_add(words[0].parse::<usize>().ok()?)?;
    }
    Some(total)
}

pub(super) fn reports_failure(line: &str) -> bool {
    let words = line.split_whitespace().collect::<Vec<_>>();
    matches!(words.as_slice(), [count, "failing"] if count.parse::<usize>().is_ok_and(|count| count > 0))
}

fn passing_count(line: &str) -> Option<usize> {
    let words = line.split_whitespace().collect::<Vec<_>>();
    let [count, "passing", duration] = words.as_slice() else {
        return None;
    };
    let duration = duration.strip_prefix('(')?.strip_suffix(')')?;
    let number = ["ms", "s", "m", "h", "d"]
        .into_iter()
        .find_map(|unit| duration.strip_suffix(unit))?;
    let (whole, fraction) = number
        .split_once('.')
        .map_or((number, None), |(whole, fraction)| (whole, Some(fraction)));
    whole.parse::<u64>().ok()?;
    if fraction.is_some_and(|digits| {
        digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit())
    }) {
        return None;
    }
    count.parse().ok()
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
    fn reports_mocha_passing_pending_and_failing_totals() {
        assert_eq!(count(&["  38 passing (9ms)"]), Some(38));
        assert_eq!(count(&["  0 passing (0ms)", "  2 pending"]), Some(2));
        assert_eq!(
            count(&[
                "\u{1b}[92m  38 passing\u{1b}[0m\u{1b}[90m (1s)\u{1b}[0m",
                "  2 pending",
                "  1 failing",
                "",
                "  1) request rejects invalid input:",
                "     AssertionError: expected 400 but received 404",
            ]),
            Some(41)
        );
    }

    #[test]
    fn incomplete_or_invalid_mocha_summaries_remain_unknown() {
        for lines in [
            vec!["2 pending", "1 failing"],
            vec!["38 passing"],
            vec!["38 passing (unknown)"],
            vec!["logged 38 passing (9ms)"],
            vec!["38 passing (9ms)", "unknown failing"],
            vec!["38 passing (9ms)", "1 pending", "1 pending"],
            vec!["18446744073709551615 passing (9ms)", "1 failing"],
        ] {
            assert_eq!(count(&lines), None, "{lines:?}");
        }
    }

    #[test]
    fn uses_the_last_mocha_summary_without_counting_failure_details() {
        assert_eq!(
            count(&[
                "38 passing (9ms)",
                "1 failing",
                "1) first run failed:",
                "40 passing (1m)",
                "1) an application log, not a summary:",
                "123 failing",
            ]),
            Some(40)
        );
    }

    #[test]
    fn tap_spec_fractional_durations_preserve_runner_totals() {
        assert_eq!(count(&["400 passing (12.45s)"]), Some(400));
        assert_eq!(count(&["0 passing (555.884ms)", "31 failing"]), Some(31));
        for duration in ["NaNs", "infs", "-1s", ".5s", "1.s", "1.2.3s"] {
            assert_eq!(count(&[&format!("400 passing ({duration})")]), None);
        }
    }
}
