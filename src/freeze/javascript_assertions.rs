//! A small JavaScript assertion scanner: finds `expect(...)`/`assert...` calls and their
//! expected values without a full parser, for counting and comparing assertions.

pub(crate) struct AssertionCall<'a> {
    pub method: &'a str,
    pub skipped: bool,
    arguments: usize,
}

pub(crate) fn calls(source: &str) -> Vec<AssertionCall<'_>> {
    let bytes = source.as_bytes();
    let mut calls = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if let Some(end) = literal_end(bytes, index) {
            index = end;
            continue;
        }
        if let Some(end) = comment_end(source, index) {
            index = end;
        } else {
            if bytes[index] == b't'
                && (index == 0 || !identifier(bytes[index - 1]) && bytes[index - 1] != b'.')
                && let Some(call) = parse_call(source, index)
            {
                calls.push(call);
            }
            index += 1;
        }
    }
    calls
}

fn parse_call(source: &str, offset: usize) -> Option<AssertionCall<'_>> {
    let rest = skip_trivia(source.get(offset + 1..)?).strip_prefix('.')?;
    let rest = skip_trivia(rest);
    let end = rest
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(rest.len());
    let method = &rest[..end];
    if !is_assertion(method) {
        return None;
    }
    let mut rest = skip_trivia(&rest[end..]);
    let skipped = rest.starts_with('.');
    if skipped {
        rest = skip_trivia(rest.strip_prefix('.')?);
        rest = skip_trivia(rest.strip_prefix("skip")?);
    }
    let arguments = source.len() - rest.strip_prefix('(')?.len();
    Some(AssertionCall {
        method,
        skipped,
        arguments,
    })
}

fn is_assertion(method: &str) -> bool {
    is_ava_assertion(method) || is_tap_assertion(method)
}

fn is_ava_assertion(method: &str) -> bool {
    matches!(
        method,
        "pass"
            | "fail"
            | "assert"
            | "truthy"
            | "falsy"
            | "true"
            | "false"
            | "is"
            | "not"
            | "deepEqual"
            | "notDeepEqual"
            | "like"
            | "throws"
            | "throwsAsync"
            | "notThrows"
            | "notThrowsAsync"
            | "regex"
            | "notRegex"
            | "snapshot"
    )
}

fn is_tap_assertion(method: &str) -> bool {
    matches!(
        method,
        "ok" | "notOk"
            | "error"
            | "equal"
            | "notEqual"
            | "same"
            | "notSame"
            | "strictSame"
            | "strictNotSame"
            | "match"
            | "notMatch"
            | "type"
            | "doesNotThrow"
            | "rejects"
            | "resolves"
            | "includes"
    )
}

pub(crate) fn additional_assertions(source: &str) -> usize {
    calls(source)
        .iter()
        // The existing generic assertion counter already recognizes `assert(`.
        .filter(|call| call.method != "assert" || !source[..call.arguments].ends_with("assert("))
        .count()
}

pub(crate) fn expected_values(source: &str) -> Vec<String> {
    calls(source)
        .iter()
        .filter(|call| {
            matches!(
                call.method,
                "is" | "not"
                    | "deepEqual"
                    | "notDeepEqual"
                    | "like"
                    | "throws"
                    | "throwsAsync"
                    | "regex"
                    | "notRegex"
                    | "equal"
                    | "notEqual"
                    | "same"
                    | "notSame"
                    | "strictSame"
                    | "strictNotSame"
                    | "match"
                    | "notMatch"
                    | "type"
                    | "includes"
            )
        })
        .filter_map(|call| second_argument(source, call.arguments))
        .collect()
}

fn second_argument(source: &str, mut index: usize) -> Option<String> {
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut start = None;
    while index < bytes.len() {
        if let Some(end) = comment_end(source, index) {
            index = end;
            continue;
        }
        if let Some(end) = literal_end(bytes, index) {
            index = end;
            continue;
        }
        match bytes[index] {
            b')' | b',' if depth == 0 => {
                if let Some(start) = start {
                    return Some(without_comments(&source[start..index]));
                }
                if bytes[index] == b')' {
                    return None;
                }
                start = Some(index + 1);
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.checked_sub(1)?,
            _ => (),
        }
        index += 1;
    }
    None
}

fn skip_trivia(mut source: &str) -> &str {
    loop {
        source = source.trim_start();
        match comment_end(source, 0) {
            Some(end) => source = &source[end..],
            None => return source,
        }
    }
}

fn comment_end(source: &str, index: usize) -> Option<usize> {
    let rest = source.as_bytes().get(index..)?;
    if rest.starts_with(b"//") {
        Some(index + source[index..].find('\n').unwrap_or(rest.len()))
    } else if rest.starts_with(b"/*") {
        Some(
            source[index + 2..]
                .find("*/")
                .map_or(source.len(), |end| index + end + 4),
        )
    } else {
        None
    }
}

fn without_comments(source: &str) -> String {
    let mut result = String::new();
    let mut start = 0;
    let mut index = 0;
    while index < source.len() {
        if let Some(end) = literal_end(source.as_bytes(), index) {
            index = end;
        } else if let Some(end) = comment_end(source, index) {
            result.push_str(&source[start..index]);
            result.push(' ');
            index = end;
            start = end;
        } else {
            index += 1;
        }
    }
    result.push_str(&source[start..]);
    result.trim().to_owned()
}

fn literal_end(bytes: &[u8], start: usize) -> Option<usize> {
    let quote = *bytes.get(start)?;
    if !matches!(quote, b'\'' | b'"' | b'`') {
        return None;
    }
    let mut index = start + 1;
    while index < bytes.len() {
        if bytes[index] == b'\\' {
            index += 2;
        } else if bytes[index] == quote {
            return Some(index + 1);
        } else {
            index += 1;
        }
    }
    Some(bytes.len())
}

fn identifier(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$') || byte >= 128
}

#[cfg(test)]
mod tests {
    use super::{calls, expected_values};

    #[test]
    fn ava_calls_ignore_literals_comments_and_other_receivers() {
        let source = "// t.is(0, 1)\n/* t.snapshot(x) */\nconst text = 't.pass()';\nother.t.is(0, 1); nott.is(0, 1);\nt.plan(2); t.log('x');\nt.is(value(), [1, 2], 'message'); t.snapshot(render());";
        assert_eq!(calls(source).len(), 2);
        assert_eq!(expected_values(source), ["[1, 2]"]);
        assert_eq!(
            expected_values("test('🤖', t => t.is(value(), {a: 1, b: 2}));"),
            ["{a: 1, b: 2}"]
        );
    }
}
