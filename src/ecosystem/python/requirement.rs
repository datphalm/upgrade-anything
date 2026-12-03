//! Parse one PEP 508 requirement into name and version spec, and rewrite its version pin.

use anyhow::{Result, ensure};

pub(super) fn parse(declaration: &str) -> Result<(String, String)> {
    let declaration = declaration.trim();
    let end = declaration
        .find(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '-' | '_' | '.')
        })
        .unwrap_or(declaration.len());
    let name = &declaration[..end];
    ensure!(
        name.starts_with(|character: char| character.is_ascii_alphanumeric())
            && name.ends_with(|character: char| character.is_ascii_alphanumeric()),
        "invalid Python requirement: {declaration}"
    );
    let suffix = declaration[end..].trim();
    ensure!(
        suffix.is_empty() || suffix.starts_with(['[', '<', '>', '=', '!', '~', '@', ';', '(']),
        "unsupported Python requirement: {declaration}"
    );
    let spec = if suffix.is_empty() { "*" } else { suffix };
    Ok((name.to_owned(), spec.to_owned()))
}

pub(crate) fn replace_version(declaration: &str, version: &str) -> String {
    let marker = declaration
        .find(';')
        .map(|index| &declaration[index..])
        .unwrap_or("");
    let head = declaration
        .split(';')
        .next()
        .unwrap_or(declaration)
        .trim_end();
    let end = head
        .find(|character: char| {
            !character.is_ascii_alphanumeric() && !matches!(character, '-' | '_' | '.')
        })
        .unwrap_or(head.len());
    let mut prefix_end = end;
    if head[end..].starts_with('[')
        && let Some(close) = head[end..].find(']')
    {
        prefix_end = end + close + 1;
    }
    format!("{}=={}{}", &head[..prefix_end], version, marker)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn retains_extras_markers_and_direct_references() {
        for (declaration, name, spec) in [
            (
                "requests[socks]>=2.31; python_version >= '3.10'",
                "requests",
                "[socks]>=2.31; python_version >= '3.10'",
            ),
            (
                "local-lib @ file:./vendor/local-lib",
                "local-lib",
                "@ file:./vendor/local-lib",
            ),
            ("zope.interface (>=5)", "zope.interface", "(>=5)"),
            ("  coverage  ", "coverage", "*"),
        ] {
            assert_eq!(
                parse(declaration).unwrap(),
                (name.to_owned(), spec.to_owned())
            );
        }
    }

    #[test]
    fn rejects_unnamed_or_invalid_requirements() {
        for declaration in [
            "",
            "-bad==1",
            "bad-==1",
            "https://example.org/pkg.whl",
            "./local",
            "pkg invalid",
        ] {
            assert!(parse(declaration).is_err(), "{declaration}");
        }
    }
}
