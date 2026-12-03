//! Snapshot of the project's test files (path, SHA-256, test names, assertion counts), the
//! baseline that anti-cheat compares the upgraded worktree against.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::artifacts::yarn_install_artifact;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct TestFileSnapshot {
    pub path: String,
    pub sha256: String,
    pub test_functions: usize,
    pub assertions: usize,
    pub language: String,
    /// Test identities: `Class::test_name` for Python, the title literal for JavaScript.
    /// Empty in baselines frozen before names were recorded.
    #[serde(default)]
    pub tests: Vec<String>,
}

pub(crate) fn snapshot(repo: &Path) -> Result<Vec<TestFileSnapshot>> {
    let mut paths = Vec::new();
    collect_test_files(repo, repo, &mut paths)?;
    paths.sort();
    paths
        .into_iter()
        .map(|path| snapshot_file(repo, &path))
        .collect()
}

fn collect_test_files(root: &Path, directory: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(directory)
        .with_context(|| format!("reading test inventory directory {}", directory.display()))?;
    for entry in entries {
        let entry = entry.with_context(|| format!("reading entry in {}", directory.display()))?;
        let kind = entry
            .file_type()
            .with_context(|| format!("checking {}", entry.path().display()))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if yarn_install_artifact(&entry.path()) {
            continue;
        }
        if kind.is_dir() {
            if !matches!(
                name.as_ref(),
                ".git"
                    | ".upgrade"
                    | ".systemvenv"
                    | "node_modules"
                    | ".venv"
                    | "venv"
                    | "target"
                    | "__pycache__"
            ) {
                collect_test_files(root, &entry.path(), found)?;
            }
        } else if kind.is_file() {
            let path = entry.path();
            let relative = path
                .strip_prefix(root)
                .with_context(|| format!("making {} repository-relative", path.display()))?;
            if is_test_path(relative) || is_test_support(relative) || is_test_snapshot(relative) {
                found.push(relative.to_path_buf());
            }
        }
    }
    Ok(())
}

pub(crate) fn is_test_snapshot(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("snap" | "md")
    ) && path.parent().is_some_and(|parent| {
        parent.components().any(|component| {
            matches!(
                component.as_os_str().to_str(),
                Some("snapshots" | "__snapshots__")
            )
        })
    })
}

pub(crate) fn is_test_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let python =
        lower.ends_with(".py") && (lower.starts_with("test") || lower.ends_with("_test.py"));
    let javascript = [".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx"]
        .iter()
        .any(|extension| {
            lower.ends_with(&format!(".test{extension}"))
                || lower.ends_with(&format!(".spec{extension}"))
                || lower.starts_with(&format!("test{extension}"))
        });
    python || javascript
}

pub(crate) fn is_test_path(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    if is_test_file(name) {
        return true;
    }
    let javascript = matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx")
    );
    javascript
        && path.parent().is_some_and(|parent| {
            parent.components().any(|component| {
                matches!(
                    component.as_os_str().to_str(),
                    Some("__tests__" | "test" | "tests" | "spec" | "specs")
                )
            })
        })
}

/// Files that are not tests themselves but can skip, deselect or rewrite tests.
/// They are inventoried so the gate compares them, but they stay out of `is_test_path`
/// so that bypass and pasted-output checks still scan them as ordinary code.
fn is_test_support(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let javascript = matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some("js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx")
    );
    let setup = ["setupTests.", "jest.setup.", "vitest.setup."]
        .iter()
        .any(|prefix| name.starts_with(prefix));
    name == "conftest.py" || (javascript && setup)
}

fn snapshot_file(repo: &Path, relative: &Path) -> Result<TestFileSnapshot> {
    let path = repo.join(relative);
    let contents =
        fs::read(&path).with_context(|| format!("reading test file {}", path.display()))?;
    let text = String::from_utf8_lossy(&contents);
    let language = language_for(relative);
    let (tests, assertions) = if language == "snapshot" {
        (Vec::new(), 0)
    } else if language == "python" {
        (python_tests(&text), python_assertions(&text))
    } else {
        (javascript_tests(&text), javascript_assertions(&text))
    };
    let hash = Sha256::digest(&contents);
    Ok(TestFileSnapshot {
        path: relative.to_string_lossy().replace('\\', "/"),
        sha256: format!("{hash:x}"),
        test_functions: tests.len(),
        assertions,
        language: language.to_owned(),
        tests,
    })
}

fn language_for(path: &Path) -> &'static str {
    if is_test_snapshot(path) {
        return "snapshot";
    }
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("py") => "python",
        Some("ts") | Some("tsx") => "typescript",
        _ => "javascript",
    }
}

/// Collects `test*` functions the way pytest and unittest name them, qualified by their
/// enclosing classes (`TestUser::test_login`), so a test moved between files keeps its identity.
fn python_tests(contents: &str) -> Vec<String> {
    let mut classes: Vec<(usize, String)> = Vec::new();
    let mut tests = Vec::new();
    for line in contents.lines() {
        let code = line.split('#').next().unwrap_or_default();
        let trimmed = code.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = code.len() - trimmed.len();
        while classes.last().is_some_and(|(level, _)| indent <= *level) {
            classes.pop();
        }
        if let Some(name) = defined_name(trimmed, "class ") {
            classes.push((indent, name.to_owned()));
        } else if let Some(name) = defined_name(trimmed, "def ")
            .or_else(|| defined_name(trimmed, "async def "))
            .filter(|name| name.starts_with("test"))
        {
            let scope = classes.iter().map(|(_, class)| class.as_str());
            tests.push(scope.chain([name]).collect::<Vec<_>>().join("::"));
        }
    }
    tests
}

fn defined_name<'a>(code: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = code.strip_prefix(keyword)?;
    let end = rest
        .find(|character: char| !(character.is_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| &rest[..end])
}

fn python_assertions(contents: &str) -> usize {
    contents
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim_start())
        .map(|code| {
            let statement = ["assert ", "assert(", "assert\t"]
                .iter()
                .any(|prefix| code.starts_with(prefix));
            usize::from(statement) + code.matches("self.assert").count()
        })
        .sum()
}

/// Collects `it(...)` and `test(...)` calls, including `.skip`, `.only` and `.each`
/// forms. Each test is named by its title literal, or `<dynamic>` / `<each>` when the
/// title is computed. Method calls such as `regex.test(text)` and words that merely end
/// in `it`, such as `wait(` or `submit(`, are not tests.
fn javascript_tests(contents: &str) -> Vec<String> {
    let mut tests = Vec::new();
    for line in contents.lines() {
        let characters: Vec<char> = line.chars().collect();
        let mut index = 0;
        while index < characters.len() {
            let character = characters[index];
            if matches!(character, '\'' | '"' | '`') {
                index = skip_literal(&characters, index).0;
            } else if character == '/' && characters.get(index + 1) == Some(&'/') {
                break;
            } else if is_identifier(character) {
                let end = word_end(&characters, index);
                let word: String = characters[index..end].iter().collect();
                let method = index > 0 && characters[index - 1] == '.';
                if !method && matches!(word.as_str(), "it" | "test") {
                    tests.extend(test_title(&characters, end));
                } else if !method && matches!(word.as_str(), "t" | "tap") {
                    tests.extend(tap_test_title(&characters, end));
                }
                index = end;
            } else {
                index += 1;
            }
        }
    }
    tests
}

fn tap_test_title(characters: &[char], index: usize) -> Option<String> {
    let dot = skip_whitespace(characters, index);
    if characters.get(dot) != Some(&'.') {
        return None;
    }
    let start = skip_whitespace(characters, dot + 1);
    let end = word_end(characters, start);
    if characters[start..end].iter().collect::<String>() != "test" {
        return None;
    }
    test_title(characters, end)
}

/// Reads what follows `it`/`test`: optional `.modifier`s, then `(` and the title.
fn test_title(characters: &[char], mut index: usize) -> Option<String> {
    loop {
        index = skip_whitespace(characters, index);
        match characters.get(index)? {
            '.' => {
                let start = skip_whitespace(characters, index + 1);
                let end = word_end(characters, start);
                if characters[start..end].iter().collect::<String>() == "each" {
                    return Some("<each>".to_owned());
                }
                index = end;
            }
            '(' => break,
            _ => return None,
        }
    }
    let start = skip_whitespace(characters, index + 1);
    match characters.get(start) {
        Some('\'' | '"' | '`') => Some(skip_literal(characters, start).1),
        _ => Some("<dynamic>".to_owned()),
    }
}

/// Returns the index after a string literal that opens at `start`, and its contents.
fn skip_literal(characters: &[char], start: usize) -> (usize, String) {
    let quote = characters[start];
    let mut contents = String::new();
    let mut index = start + 1;
    while index < characters.len() {
        match characters[index] {
            '\\' => {
                contents.extend(characters.get(index..index + 2).unwrap_or_default());
                index += 2;
            }
            character if character == quote => return (index + 1, contents),
            character => {
                contents.push(character);
                index += 1;
            }
        }
    }
    (index, contents)
}

fn word_end(characters: &[char], start: usize) -> usize {
    characters[start..]
        .iter()
        .position(|character| !is_identifier(*character))
        .map_or(characters.len(), |offset| start + offset)
}

fn skip_whitespace(characters: &[char], start: usize) -> usize {
    characters[start..]
        .iter()
        .position(|character| !character.is_whitespace())
        .map_or(characters.len(), |offset| start + offset)
}

fn is_identifier(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '_' | '$')
}

fn javascript_assertions(contents: &str) -> usize {
    contents
        .lines()
        .map(str::trim_start)
        .filter(|code| !code.starts_with("//"))
        .map(|code| {
            ["expect(", "assert(", "assert."]
                .iter()
                .map(|form| code.matches(form).count())
                .sum::<usize>()
        })
        .sum::<usize>()
        + super::javascript_assertions::additional_assertions(contents)
}

#[cfg(test)]
mod tests {
    use super::{
        is_test_file, javascript_assertions, javascript_tests, python_assertions, python_tests,
    };

    #[test]
    fn recognizes_unittest_discovery_test_filename_patterns() {
        assert!(is_test_file("test.py"));
        assert!(is_test_file("testSlugify.py"));
        assert!(is_test_file("slugify_test.py"));
        assert!(is_test_file("testing.py"));
        assert!(!is_test_file("setting.py"));
    }

    #[test]
    fn python_names_tests_by_class_and_ignores_comments_and_helpers() {
        let source = "# def test_ignored():\ndef test_one():\n    assert True\n    \
                      self.assertEqual(1, 1)\n\nclass TestUser:\n    def helper(self):\n        \
                      pass\n    async def test_login(self):\n        pass\n\ndef test_two():\n    pass\n";
        assert_eq!(
            python_tests(source),
            ["test_one", "TestUser::test_login", "test_two"]
        );
        assert_eq!(python_assertions(source), 2);
    }

    #[test]
    fn javascript_names_tests_by_title() {
        let source = "describe('box', () => {\n  it('opens', () => { expect(open()).toBe(1); });\n  \
                      test.skip(\"closes\", () => {});\n  it.each([1, 2])('n=%s', (n) => {});\n  \
                      test(name, () => { assert.ok(true); });\n});\n";
        assert_eq!(
            javascript_tests(source),
            ["opens", "closes", "<each>", "<dynamic>"]
        );
        assert_eq!(javascript_assertions(source), 2);
    }

    #[test]
    fn javascript_ignores_calls_that_only_contain_it_or_test() {
        let source = "await wait(10);\nform.submit();\nemitter.emit('x');\n\
                      if (/x/.test(value)) init();\n// it('commented', () => {})\n\
                      log(\"it('quoted')\");\n";
        assert!(javascript_tests(source).is_empty());
    }

    #[test]
    fn inventories_tap_assertions_without_counting_plans_or_diagnostics() {
        let source = "test('response', t => { t.plan(7); t.equal(status(), 200); t.same(body(), {}); t.ok(body()); t.notOk(error()); t.error(error()); t.match(type(), /html/); t.includes(body(), 'html'); t.end(); t.comment('t.equal(0, 1)'); });\n// t.ok(false)\n";
        assert_eq!(javascript_assertions(source), 7);
        assert_eq!(javascript_tests(source), ["response"]);
    }

    #[test]
    fn inventories_conventional_tap_subtests_without_counting_regex_methods() {
        let source = "tap.test('parent', t => {\n t.test('child', t => t.ok(true));\n t.test(\n 'multiline child', {}, t => t.end());\n /x/.test(value); other.test(value); nottap.test(value);\n});\n";
        assert_eq!(javascript_tests(source), ["parent", "child", "<dynamic>"]);
        assert_eq!(javascript_assertions(source), 1);
    }
}
