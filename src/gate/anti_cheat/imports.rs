//! Import changes in test files: which modules each name came from before and after, so a
//! migration that only moves an import is told apart from swapping the code under test.

use std::collections::{BTreeMap, BTreeSet};

use crate::gate::DiffExcerpt;

pub(super) fn changes_for_text(
    before: &str,
    after: &str,
    changed_after: &[String],
) -> BTreeSet<(String, String)> {
    let before = import_map(before.lines());
    let after = import_map(after.lines());
    let referenced = referenced_modules(&after, changed_after);
    let mut changes = BTreeSet::new();
    add_removed_modules(&before, &after, &referenced, &mut changes);
    add_changed_imports(&before, &after, &referenced, &mut changes);
    changes
}

pub(super) fn changes_for_excerpt(excerpt: &DiffExcerpt) -> BTreeSet<(String, String)> {
    changes_for_text(
        &excerpt.before.join("\n"),
        &excerpt.after.join("\n"),
        &excerpt.after,
    )
}

fn referenced_modules(
    imports: &BTreeMap<String, BTreeSet<String>>,
    lines: &[String],
) -> BTreeSet<String> {
    imports
        .keys()
        .filter(|module| referenced_in(module, lines))
        .cloned()
        .collect()
}

fn add_removed_modules(
    before: &BTreeMap<String, BTreeSet<String>>,
    after: &BTreeMap<String, BTreeSet<String>>,
    referenced: &BTreeSet<String>,
    changes: &mut BTreeSet<(String, String)>,
) {
    for old in before.keys().filter(|module| !after.contains_key(*module)) {
        changes.extend(referenced.iter().map(|new| (old.clone(), new.clone())));
    }
}

fn add_changed_imports(
    before: &BTreeMap<String, BTreeSet<String>>,
    after: &BTreeMap<String, BTreeSet<String>>,
    referenced: &BTreeSet<String>,
    changes: &mut BTreeSet<(String, String)>,
) {
    for (old, old_names) in before {
        let Some(new_names) = after.get(old) else {
            continue;
        };
        if old_names.difference(new_names).next().is_some() {
            add_replaced_imports(old, before, after, referenced, changes);
        }
    }
    for (new, names) in after {
        if before
            .get(new)
            .is_some_and(|old_names| names.difference(old_names).next().is_some())
        {
            changes.insert((String::new(), new.clone()));
        }
    }
}

fn add_replaced_imports(
    old: &str,
    before: &BTreeMap<String, BTreeSet<String>>,
    after: &BTreeMap<String, BTreeSet<String>>,
    referenced: &BTreeSet<String>,
    changes: &mut BTreeSet<(String, String)>,
) {
    for (new, names) in after {
        let added = before
            .get(new)
            .is_some_and(|old_names| names.difference(old_names).next().is_some());
        if new != old && added && referenced.contains(new) {
            changes.insert((old.to_owned(), new.clone()));
        }
    }
    if !changes.iter().any(|(known_old, _)| known_old == old) {
        changes.insert((old.to_owned(), String::new()));
    }
}

fn import_map<'a>(lines: impl Iterator<Item = &'a str>) -> BTreeMap<String, BTreeSet<String>> {
    let mut imports = BTreeMap::new();
    for line in lines.map(str::trim) {
        if let Some((module, names)) = javascript_import(line) {
            imports
                .entry(module)
                .or_insert_with(BTreeSet::new)
                .extend(names);
        } else if let Some((module, names)) = line
            .strip_prefix("from ")
            .and_then(|line| line.split_once(" import "))
        {
            imports
                .entry(module.trim().to_owned())
                .or_insert_with(BTreeSet::new)
                .extend(imported_names(names));
        } else if let Some(modules) = line.strip_prefix("import ") {
            for module in modules.split(',') {
                let module = module.split_whitespace().next().unwrap_or_default();
                if !module.is_empty() {
                    imports.entry(module.to_owned()).or_default();
                }
            }
        }
    }
    imports
}

/// `import x from 'm'`, `import {a, b as c} from "m"`, `import 'm'` and `const x = require('m')`.
/// The module is the string literal; the names are what the statement binds. Python imports
/// never quote their module, so they fall through to the Python forms.
fn javascript_import(line: &str) -> Option<(String, Vec<String>)> {
    let (bindings, rest) = if let Some(index) = line.find("require(") {
        let declaration = line[..index].trim_end();
        let bindings = declaration.strip_suffix('=').map_or("", |declaration| {
            let declaration = declaration.trim();
            ["const ", "let ", "var "]
                .iter()
                .find_map(|keyword| declaration.strip_prefix(keyword))
                .unwrap_or(declaration)
        });
        (bindings, &line[index + "require(".len()..])
    } else {
        let rest = line.strip_prefix("import ")?;
        rest.rsplit_once(" from ").unwrap_or(("", rest))
    };
    let module = quoted(rest.trim_start())?;
    Some((module, bound_names(bindings)))
}

fn quoted(text: &str) -> Option<String> {
    let quote = text
        .chars()
        .next()
        .filter(|quote| "'\"`".contains(*quote))?;
    let rest = &text[quote.len_utf8()..];
    rest.find(quote).map(|end| rest[..end].to_owned())
}

/// `X`, `{ a, b as c }`, `X, { a }`, `* as ns` or `{ a: b }` → the imported names.
fn bound_names(bindings: &str) -> Vec<String> {
    bindings
        .replace(['{', '}'], ",")
        .split(',')
        .filter_map(|name| {
            let name = name.split_whitespace().next()?.trim_end_matches(':');
            (!name.is_empty()).then(|| name.to_owned())
        })
        .collect()
}

fn imported_names(names: &str) -> impl Iterator<Item = String> + '_ {
    names.split(',').filter_map(|name| {
        let name = name.split_whitespace().next()?;
        (!name.is_empty()).then(|| name.to_owned())
    })
}

fn referenced_in(module: &str, lines: &[String]) -> bool {
    lines.iter().any(|line| {
        line.match_indices(module).any(|(start, _)| {
            let end = start + module.len();
            let before = line[..start].chars().next_back();
            let after = line[end..].chars().next();
            !before.is_some_and(identifier_char) && !after.is_some_and(identifier_char)
        })
    })
}

fn identifier_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

pub(super) fn all_changes_match(
    changes: &BTreeSet<(String, String)>,
    evidence: &BTreeSet<(String, String)>,
) -> bool {
    let matched: Vec<_> = changes
        .iter()
        .filter(|(old, new)| {
            evidence.iter().any(|(known_old, known_new)| {
                (old.is_empty() || module_matches(old, known_old))
                    && (new.is_empty() || module_matches(new, known_new))
            })
        })
        .collect();
    // Several imports create candidate pairings; every module must have its own evidence.
    !changes.is_empty()
        && changes.iter().all(|(old, new)| {
            matched.iter().any(|(known_old, _)| known_old == old)
                && matched.iter().any(|(_, known_new)| known_new == new)
        })
}

/// The same module, or one a submodule of the other (`a.b` in Python, `a/b` in JavaScript).
fn module_matches(actual: &str, known: &str) -> bool {
    let submodule = |rest: &str| rest.starts_with('.') || rest.starts_with('/');
    actual == known
        || actual.strip_prefix(known).is_some_and(submodule)
        || known.strip_prefix(actual).is_some_and(submodule)
}
