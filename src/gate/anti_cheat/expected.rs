//! Edited expected values: an assertion whose expected side changed while the code under
//! test did not is a hard finding.

use super::{AntiCheatFinding, finding};
use crate::gate::DiffExcerpt;

pub(super) fn compare(excerpts: &[DiffExcerpt], findings: &mut Vec<AntiCheatFinding>) {
    for excerpt in excerpts {
        let python = excerpt.path.ends_with(".py");
        let before = values(&excerpt.before, python);
        let after = values(&excerpt.after, python);
        if !before.is_empty() && !after.is_empty() && before != after {
            let mut edited = finding(
                "expected-test-value-edited",
                vec![excerpt.path.clone()],
                Vec::new(),
            );
            edited.excerpts.push(excerpt.clone());
            findings.push(edited);
        }
    }
}

fn expected_values(lines: &[String]) -> Vec<String> {
    values(lines, false)
}

fn values(lines: &[String], native_python_uses_ast: bool) -> Vec<String> {
    let mut values: Vec<String> = lines
        .iter()
        .filter_map(|line| assertion_line(line))
        .filter(|line| !native_python_uses_ast || !is_python_assertion(line))
        .filter_map(expected_value)
        .collect();
    if !native_python_uses_ast {
        values.extend(crate::freeze::javascript_assertions::expected_values(
            &lines.join("\n"),
        ));
    }
    values
}

fn assertion_line(line: &str) -> Option<&str> {
    if is_assertion_line(line) {
        return Some(line);
    }
    let code = super::api::without_literals(line);
    let (offset, _) = code.match_indices("assert.").find(|(offset, _)| {
        code[..*offset]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_' && c != '$')
    })?;
    let characters_before = code[..offset].chars().count();
    let (offset, _) = line.char_indices().nth(characters_before)?;
    Some(&line[offset..])
}

pub(super) fn unchanged(excerpt: &crate::gate::DiffExcerpt) -> bool {
    expected_values(&excerpt.before) == expected_values(&excerpt.after)
}

pub(super) fn unchanged_assertions(excerpt: &crate::gate::DiffExcerpt) -> bool {
    assertion_count(&excerpt.before) == assertion_count(&excerpt.after)
}

fn assertion_count(lines: &[String]) -> usize {
    lines
        .iter()
        .map(|line| {
            let line = line.trim_start();
            if is_python_assertion(line) {
                1
            } else {
                line.matches("self.assert").count()
                    + line.matches("assert.").count()
                    + line.matches("expect(").count()
                    + crate::freeze::javascript_assertions::calls(line).len()
            }
        })
        .sum()
}

fn is_assertion_line(line: &str) -> bool {
    let line = line.trim_start();
    is_python_assertion(line)
        || line.starts_with("self.assert")
        || line.starts_with("assert.")
        || line.contains("expect(")
}

fn is_python_assertion(line: &str) -> bool {
    line.trim_start()
        .strip_prefix("assert")
        .is_some_and(|rest| {
            rest.starts_with('(') || rest.chars().next().is_some_and(char::is_whitespace)
        })
}

fn expected_value(line: &str) -> Option<String> {
    let line = line.trim_start();
    if let Some((_, expected)) = line.split_once("==") {
        return Some(expected.trim().to_owned());
    }
    if line.starts_with("self.assert") || line.starts_with("assert.") {
        return call_arguments(line).and_then(last_argument);
    }
    if line.contains(".expect(") {
        return supertest_expected_value(line);
    }
    let expect_end = line.find(").to")?;
    let method_start = line[expect_end..].find('(')? + expect_end;
    let close = line[method_start..].rfind(')')? + method_start;
    last_argument(&line[method_start + 1..close])
}

fn supertest_expected_value(line: &str) -> Option<String> {
    let marker = ".expect(";
    let open = line.rfind(marker)? + marker.len() - 1;
    let close = line[open..].rfind(')')? + open;
    let arguments = &line[open + 1..close];
    let last = last_argument(arguments)?;
    if is_callback(&last) {
        let (expected, _) = arguments.rsplit_once(',')?;
        return Some(expected.trim().to_owned());
    }
    Some(last)
}

fn is_callback(argument: &str) -> bool {
    argument == "done"
        || argument == "callback"
        || argument.starts_with("function")
        || argument.contains("=>")
}

fn call_arguments(line: &str) -> Option<&str> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    (close > open).then(|| &line[open + 1..close])
}

fn last_argument(arguments: &str) -> Option<String> {
    arguments
        .split(',')
        .next_back()
        .map(str::trim)
        .filter(|argument| !argument.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::expected_values;

    #[test]
    fn inline_node_assertions_detect_expected_edits_after_unicode_test_names() {
        let before = vec!["test('🤖', () => assert.equal(value(), 'before'));".to_owned()];
        let after = vec!["test('🤖', () => assert.equal(value(), 'after'));".to_owned()];
        let values = expected_values(&before);
        assert_eq!(values.len(), 1);
        assert_ne!(values, expected_values(&after));
    }

    #[test]
    fn inline_assertion_text_in_literals_comments_or_other_identifiers_is_ignored() {
        let lines = [
            "console.log(\"assert.equal(value(), 'text')\");",
            "// assert.equal(value(), 'comment');",
            "test('value', () => notassert.equal(value(), 'other'));",
        ]
        .map(str::to_owned);
        assert!(expected_values(&lines).is_empty());
    }

    #[test]
    fn supertest_expected_values_detect_header_edits_and_ignore_callbacks() {
        let before = vec![
            "request(server).expect('Content-Type', 'text/plain; charset=UTF-8')".to_owned(),
            "request(server).expect(200, done)".to_owned(),
        ];
        let after = vec![
            "request(server).expect('Content-Type', 'text/plain; charset=utf-8')".to_owned(),
            "request(server).expect(200, done)".to_owned(),
        ];
        assert_ne!(expected_values(&before), expected_values(&after));
        assert_eq!(expected_values(&before)[1], "200");
    }
}
