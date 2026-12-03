//! Changes to the test command or test-runner configuration (pytest, Jest, Vitest, Mocha
//! and others, including sections of shared files and `package.json` keys).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value;

use super::{AntiCheatFinding, finding};

pub(crate) const RULE: &str = "test-command-or-config-changed";

/// Whole files that only configure a test runner.
const CONFIG_FILES: [&str; 26] = [
    "pytest.ini",
    "jest.config.js",
    "jest.config.cjs",
    "jest.config.mjs",
    "jest.config.ts",
    "jest.config.mts",
    "jest.config.cts",
    "jest.config.json",
    "vitest.config.js",
    "vitest.config.cjs",
    "vitest.config.mjs",
    "vitest.config.ts",
    "vitest.config.mts",
    "vitest.config.cts",
    "vitest.config.json",
    ".mocharc.js",
    ".mocharc.cjs",
    ".mocharc.mjs",
    ".mocharc.json",
    ".mocharc.jsonc",
    ".mocharc.yml",
    ".mocharc.yaml",
    "ava.config.js",
    "ava.config.cjs",
    "ava.config.mjs",
    "karma.conf.js",
];

/// Test-runner sections inside shared configuration files.
const INI_SECTIONS: [(&str, &str); 2] = [("setup.cfg", "tool:pytest"), ("tox.ini", "pytest")];

/// Test-runner keys inside package.json.
const PACKAGE_KEYS: [&[&str]; 5] = [
    &["scripts", "test"],
    &["scripts", "pretest"],
    &["jest"],
    &["mocha"],
    &["ava"],
];

/// Packages whose own upgrade may legitimately require configuration changes.
pub(crate) const TEST_RUNNERS: [&str; 6] = ["pytest", "jest", "vitest", "mocha", "ava", "karma"];

pub(super) fn compare(repository: &Path, target: &Path) -> Result<Vec<AntiCheatFinding>> {
    let mut changed = Vec::new();
    for name in CONFIG_FILES {
        if optional_text(repository.join(name))? != optional_text(target.join(name))? {
            changed.push(name.to_owned());
        }
    }
    for (file, section) in INI_SECTIONS {
        let read = |root: &Path| -> Result<Option<String>> {
            Ok(optional_text(root.join(file))?.and_then(|text| ini_section(&text, section)))
        };
        if read(repository)? != read(target)? {
            changed.push(format!("{file} [{section}]"));
        }
    }
    if pytest_config(repository)? != pytest_config(target)? {
        changed.push("pyproject.toml [tool.pytest]".to_owned());
    }
    let (before, after) = (package_json(repository)?, package_json(target)?);
    for keys in PACKAGE_KEYS {
        if lookup(before.as_ref(), keys) != lookup(after.as_ref(), keys) {
            changed.push(format!("package.json {}", keys.join(".")));
        }
    }
    Ok(changed
        .into_iter()
        .map(|path| finding(RULE, vec![path], Vec::new()))
        .collect())
}

fn optional_text(path: PathBuf) -> Result<Option<String>> {
    match fs::read(&path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(error).with_context(|| format!("reading configuration {}", path.display()))
        }
    }
}

/// The body of `[section]` in an INI file, without blank lines and comments.
fn ini_section(text: &str, section: &str) -> Option<String> {
    let header = format!("[{section}]");
    let mut lines = text.lines().map(str::trim);
    lines.by_ref().find(|line| *line == header)?;
    let body: Vec<&str> = lines
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with(['#', ';']))
        .collect();
    Some(body.join("\n"))
}

fn pytest_config(root: &Path) -> Result<Option<toml::Value>> {
    let Some(text) = optional_text(root.join("pyproject.toml"))? else {
        return Ok(None);
    };
    let document: toml::Value = text.parse().context("parsing pyproject.toml")?;
    Ok(document
        .get("tool")
        .and_then(|tool| tool.get("pytest"))
        .cloned())
}

fn package_json(root: &Path) -> Result<Option<Value>> {
    let path = root.join("package.json");
    let Some(text) = optional_text(path.clone())? else {
        return Ok(None);
    };
    serde_json::from_str(&text)
        .map(Some)
        .with_context(|| format!("parsing {}", path.display()))
}

fn lookup<'a>(document: Option<&'a Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().try_fold(document?, |value, key| value.get(key))
}

#[cfg(test)]
mod tests {
    use super::ini_section;

    #[test]
    fn ini_sections_ignore_comments_blank_lines_and_other_sections() {
        let text =
            "[metadata]\nname = x\n\n[tool:pytest]\n# note\naddopts = -q\n\n[flake8]\nmax = 1\n";
        assert_eq!(
            ini_section(text, "tool:pytest").as_deref(),
            Some("addopts = -q")
        );
        assert_eq!(ini_section(text, "pytest"), None);
    }
}
