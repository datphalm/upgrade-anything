//! Parse JUnit XML into per-test outcomes.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct TestOutcome {
    pub(crate) name: String,
    pub(crate) outcome: String,
}

#[derive(Debug)]
struct CurrentTest {
    name: String,
    outcome: String,
}

pub(crate) fn parse_junit(xml: &str) -> Vec<TestOutcome> {
    let mut outcomes = Vec::new();
    let mut current = None;
    let mut position = 0;
    while let Some(relative_start) = xml[position..].find('<') {
        let start = position + relative_start;
        let Some(end) = tag_end(xml, start + 1) else {
            break;
        };
        let tag = xml[start + 1..end].trim();
        position = end + 1;
        if tag.starts_with('!') || tag.starts_with('?') || tag.is_empty() {
            continue;
        }
        let closing = tag.starts_with('/');
        let body = tag.trim_start_matches('/').trim_end_matches('/').trim();
        let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
        let tag_name = &body[..name_end];
        if tag_name == "testcase" && !closing {
            current = Some(test_case(body));
            if tag.ends_with('/') {
                push_current(&mut outcomes, &mut current);
            }
        } else if let Some(test) = current.as_mut() {
            if !closing && matches!(tag_name, "failure" | "error") {
                test.outcome = "failed".to_owned();
            } else if !closing && tag_name == "skipped" && test.outcome != "failed" {
                test.outcome = "skipped".to_owned();
            } else if closing && tag_name == "testcase" {
                push_current(&mut outcomes, &mut current);
            }
        }
    }
    outcomes.sort_by(|left, right| left.name.cmp(&right.name));
    outcomes
}

fn tag_end(xml: &str, mut position: usize) -> Option<usize> {
    let mut quote = None;
    while position < xml.len() {
        let character = xml[position..].chars().next()?;
        match (quote, character) {
            (Some(expected), actual) if expected == actual => quote = None,
            (None, '\'' | '"') => quote = Some(character),
            (None, '>') => return Some(position),
            _ => {}
        }
        position += character.len_utf8();
    }
    None
}

fn test_case(tag: &str) -> CurrentTest {
    let name = attribute(tag, "name").unwrap_or_else(|| "<unnamed>".to_owned());
    let class = attribute(tag, "classname");
    CurrentTest {
        name: class.map_or(name.clone(), |class| format!("{class}::{name}")),
        outcome: "passed".to_owned(),
    }
}

fn attribute(tag: &str, key: &str) -> Option<String> {
    let mut position = tag.find(char::is_whitespace)?;
    while position < tag.len() {
        while tag[position..].starts_with(char::is_whitespace) || tag[position..].starts_with('/') {
            position += tag[position..].chars().next()?.len_utf8();
        }
        let key_start = position;
        while position < tag.len()
            && tag.as_bytes()[position] != b'='
            && !tag[position..].starts_with(char::is_whitespace)
        {
            position += tag[position..].chars().next()?.len_utf8();
        }
        let candidate = &tag[key_start..position];
        while tag[position..].starts_with(char::is_whitespace) {
            position += tag[position..].chars().next()?.len_utf8();
        }
        if !tag[position..].starts_with('=') {
            continue;
        }
        position += 1;
        while tag[position..].starts_with(char::is_whitespace) {
            position += tag[position..].chars().next()?.len_utf8();
        }
        let value = quoted_value(tag, &mut position)?;
        if candidate == key {
            return Some(value);
        }
    }
    None
}

fn quoted_value(tag: &str, position: &mut usize) -> Option<String> {
    let quote = tag[*position..].chars().next()?;
    if quote != '\'' && quote != '"' {
        return None;
    }
    *position += quote.len_utf8();
    let value_start = *position;
    while *position < tag.len() && !tag[*position..].starts_with(quote) {
        *position += tag[*position..].chars().next()?.len_utf8();
    }
    let value = decode_entities(&tag[value_start..*position]);
    *position += quote.len_utf8();
    Some(value)
}

fn decode_entities(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn push_current(outcomes: &mut Vec<TestOutcome>, current: &mut Option<CurrentTest>) {
    if let Some(test) = current.take() {
        outcomes.push(TestOutcome {
            name: test.name,
            outcome: test.outcome,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::parse_junit;

    #[test]
    fn parses_junit_outcomes_and_sorts_names() {
        let xml = r#"<testsuite><testcase classname="module.Case" name="z"><failure message="bad"/></testcase><testcase name="a"/><testcase name="skip"><skipped/></testcase></testsuite>"#;
        let results = parse_junit(xml);
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].name, "a");
        assert_eq!(results[0].outcome, "passed");
        assert_eq!(results[1].name, "module.Case::z");
        assert_eq!(results[1].outcome, "failed");
        assert_eq!(results[2].outcome, "skipped");
    }
}
