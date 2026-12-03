//! Rewrite one string field of a JSON manifest in place, keeping the rest of the file's
//! formatting.

use std::fs;
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::de::IgnoredAny;
use serde_json::{Deserializer, Value};

pub(super) fn replace_string(path: &Path, section: &str, field: &str, value: &str) -> Result<()> {
    let content =
        fs::read_to_string(path).with_context(|| format!("reading manifest {}", path.display()))?;
    let document: Value = serde_json::from_str(&content)
        .with_context(|| format!("parsing manifest {}", path.display()))?;
    ensure!(
        document
            .get(section)
            .and_then(|object| object.get(field))
            .is_some_and(Value::is_string),
        "package.json {section}.{field} is missing or is not a string"
    );
    let parent = member_span(&content, section)?;
    let child = member_span(&content[parent.clone()], field)?;
    let span = parent.start + child.start..parent.start + child.end;
    let replacement = serde_json::to_string(value).context("serializing Node version")?;
    let mut output = content;
    output.replace_range(span, &replacement);
    fs::write(path, output).with_context(|| format!("writing manifest {}", path.display()))
}

fn member_span(source: &str, field: &str) -> Result<Range<usize>> {
    let start = skip_whitespace(source, 0);
    ensure!(
        source.as_bytes().get(start) == Some(&b'{'),
        "expected a JSON object"
    );
    let mut cursor = skip_whitespace(source, start + 1);
    let mut found = None;
    while source.as_bytes().get(cursor) != Some(&b'}') {
        let mut keys = Deserializer::from_str(&source[cursor..]).into_iter::<String>();
        let key = keys.next().context("missing JSON property name")??;
        cursor = skip_whitespace(source, cursor + keys.byte_offset());
        ensure!(
            source.as_bytes().get(cursor) == Some(&b':'),
            "missing JSON property colon"
        );
        cursor = skip_whitespace(source, cursor + 1);
        let end = cursor + value_length(&source[cursor..])?;
        if key == field {
            ensure!(found.is_none(), "ambiguous duplicate JSON property {field}");
            found = Some(cursor..end);
        }
        cursor = skip_whitespace(source, end);
        if source.as_bytes().get(cursor) == Some(&b',') {
            cursor = skip_whitespace(source, cursor + 1);
        } else {
            break;
        }
    }
    found.with_context(|| format!("missing JSON property {field}"))
}

fn value_length(source: &str) -> Result<usize> {
    let mut values = Deserializer::from_str(source).into_iter::<IgnoredAny>();
    values.next().context("missing JSON property value")??;
    Ok(values.byte_offset())
}

fn skip_whitespace(source: &str, start: usize) -> usize {
    start
        + source.as_bytes()[start..]
            .iter()
            .take_while(|byte| byte.is_ascii_whitespace())
            .count()
}
