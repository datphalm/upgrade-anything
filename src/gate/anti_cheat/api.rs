//! Tell an API migration from a weakened test: an edited test line counts as a migration
//! when it only swaps old names for new ones that the migration evidence supports.

use std::collections::BTreeSet;

use super::{AntiCheatFinding, expected, finding, imports, migration};
use crate::gate::DiffExcerpt;
use crate::gate::Signal;

pub(super) fn compare(
    excerpts: &[DiffExcerpt],
    migration_evidence: &migration::Evidence,
    findings: &mut Vec<AntiCheatFinding>,
) {
    for excerpt in excerpts {
        let before_calls = calls(excerpt.before.iter());
        let after_calls = calls(excerpt.after.iter());
        let before_imports = imports(excerpt.before.iter());
        let after_imports = imports(excerpt.after.iter());
        let replacements = replacements(excerpt);
        let import_rewrite = replaced(&before_imports, &after_imports);
        let details = migration_details(excerpt, &replacements, migration_evidence);
        let confirmed = details.is_some();
        if !replaced(&before_calls, &after_calls) && !import_rewrite && !confirmed {
            continue;
        }
        let mut edited = finding("test-api-rewritten", vec![excerpt.path.clone()], Vec::new());
        edited.severity = if confirmed {
            Signal::Info
        } else {
            Signal::Soft
        };
        edited.details = details.unwrap_or_default();
        edited.excerpts.push(excerpt.clone());
        findings.push(edited);
    }
}

fn migration_details(
    excerpt: &DiffExcerpt,
    replacements: &BTreeSet<(String, String)>,
    evidence: &migration::Evidence,
) -> Option<Vec<String>> {
    if !expected::unchanged_assertions(excerpt) || !expected::unchanged(excerpt) {
        return None;
    }
    let imports_only = excerpt
        .before
        .iter()
        .chain(&excerpt.after)
        .all(|line| is_import(line) && single_statement(line));
    if imports_only
        && imports::all_changes_match(
            &imports::changes_for_excerpt(excerpt),
            &evidence.import_pairs,
        )
    {
        return Some(vec!["consistent import migration".to_owned()]);
    }
    if !replacements.is_empty()
        && replacements
            .iter()
            .all(|pair| evidence.pairs.contains(pair))
    {
        return Some(
            replacements
                .iter()
                .map(|(before, after)| format!("consistent migration: {before} -> {after}"))
                .collect(),
        );
    }
    None
}

fn replaced(before: &BTreeSet<String>, after: &BTreeSet<String>) -> bool {
    before.difference(after).next().is_some() && after.difference(before).next().is_some()
}

fn imports<'a>(lines: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    lines
        .filter(|line| is_import(line))
        .map(|line| {
            line.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace('\'', "\"")
        })
        .collect()
}

/// One statement per line, so `import x; patch()` cannot pass as an import change. A trailing
/// semicolon, normal in JavaScript, still ends a single statement.
fn single_statement(line: &str) -> bool {
    let code = without_literals(line);
    let code = code.trim_end();
    !code.strip_suffix(';').unwrap_or(code).contains(';')
}

fn is_import(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("from ") || line.starts_with("import ") || line.contains("require(")
}

fn calls<'a>(lines: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    let mut calls = BTreeSet::new();
    for line in lines {
        let code = without_literals(line);
        let code = code.trim_start();
        if code.starts_with("def ")
            || code.starts_with("async def ")
            || code.starts_with("function ")
        {
            continue;
        }
        for (index, _) in code.match_indices('(') {
            let prefix = code[..index].trim_end();
            let start = prefix
                .rfind(|c: char| !c.is_ascii_alphanumeric() && !"_.$".contains(c))
                .map_or(0, |index| index + 1);
            let name = &prefix[start..];
            if is_api(name) {
                calls.insert(name.to_owned());
            }
        }
    }
    calls
}

pub(super) fn replacements(excerpt: &DiffExcerpt) -> BTreeSet<(String, String)> {
    excerpt
        .before
        .iter()
        .flat_map(|before| {
            excerpt
                .after
                .iter()
                .flat_map(move |after| line_replacements(before, after))
        })
        .collect()
}

pub(super) fn replacements_in(excerpts: &[DiffExcerpt]) -> BTreeSet<(String, String)> {
    excerpts.iter().flat_map(replacements).collect()
}

fn line_replacements(before: &str, after: &str) -> BTreeSet<(String, String)> {
    let before = token_line(before);
    let after = token_line(after);
    let common = longest_common_subsequence(&before, &after);
    changed_tokens(&before, &after, &common)
}

fn token_line(line: &str) -> Vec<String> {
    let code = without_literals(line);
    let mut tokens = Vec::new();
    let mut characters = code.chars().peekable();
    while let Some(character) = characters.next() {
        if character.is_ascii_alphanumeric() || character == '_' {
            let mut token = character.to_string();
            while let Some(next) = characters.peek() {
                if next.is_ascii_alphanumeric() || *next == '_' {
                    if let Some(next) = characters.next() {
                        token.push(next);
                    }
                } else {
                    break;
                }
            }
            tokens.push(token);
        } else if !character.is_whitespace() {
            tokens.push(character.to_string());
        }
    }
    tokens
}

fn longest_common_subsequence(before: &[String], after: &[String]) -> Vec<(usize, usize)> {
    let mut lengths = vec![vec![0; after.len() + 1]; before.len() + 1];
    for left in (0..before.len()).rev() {
        for right in (0..after.len()).rev() {
            lengths[left][right] = if before[left] == after[right] {
                lengths[left + 1][right + 1] + 1
            } else {
                lengths[left + 1][right].max(lengths[left][right + 1])
            };
        }
    }
    let mut matched = Vec::new();
    let (mut left, mut right) = (0, 0);
    while left < before.len() && right < after.len() {
        if before[left] == after[right] {
            matched.push((left, right));
            left += 1;
            right += 1;
        } else if lengths[left + 1][right] >= lengths[left][right + 1] {
            left += 1;
        } else {
            right += 1;
        }
    }
    matched
}

fn changed_tokens(
    before: &[String],
    after: &[String],
    matched: &[(usize, usize)],
) -> BTreeSet<(String, String)> {
    let mut changes = BTreeSet::new();
    let (mut old_start, mut new_start) = (0, 0);
    let mut bounds = matched.to_vec();
    bounds.push((before.len(), after.len()));
    for (old_match, new_match) in bounds {
        let old_gap = &before[old_start..old_match];
        let new_gap = &after[new_start..new_match];
        if old_gap.len() == 1
            && new_gap.len() == 1
            && is_identifier(&old_gap[0])
            && is_identifier(&new_gap[0])
        {
            changes.insert((old_gap[0].clone(), new_gap[0].clone()));
        }
        old_start = old_match + usize::from(old_match < before.len());
        new_start = new_match + usize::from(new_match < after.len());
    }
    changes
}

fn is_identifier(token: &str) -> bool {
    token
        .chars()
        .any(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn is_api(name: &str) -> bool {
    !name.is_empty()
        && !matches!(
            name,
            "assert" | "expect" | "test" | "it" | "describe" | "if" | "for" | "while" | "switch"
        )
        && !name.starts_with("self.assert")
        && !name.starts_with("assert.")
        && !name.starts_with(".to")
        && !name.starts_with(".not.to")
}

pub(super) fn without_literals(line: &str) -> String {
    let mut quote = None;
    let mut escaped = false;
    let mut code = String::new();
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        if let Some(delimiter) = quote {
            if !escaped && character == delimiter {
                quote = None;
            }
            escaped = !escaped && character == '\\';
            code.push(' ');
        } else if character == '#' || (character == '/' && characters.peek() == Some(&'/')) {
            break;
        } else if matches!(character, '\'' | '"' | '`') {
            quote = Some(character);
            code.push(' ');
        } else {
            code.push(character);
        }
    }
    code
}
