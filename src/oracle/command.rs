//! Turn recorded CLI/HTTP commands into argument lists and shell lines that run inside the
//! project, keeping its working directory and environment paths.

use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::process::shell_quote;

#[derive(Default)]
struct CommandWords {
    words: Vec<String>,
    word: String,
    quote: Option<char>,
    escaped: bool,
    started: bool,
}

pub(super) fn parse_command(command: &str) -> Result<Vec<String>> {
    let mut parsed = CommandWords::default();
    for character in command.chars() {
        parsed.push(character);
    }
    if parsed.escaped || parsed.quote.is_some() {
        bail!("unterminated escape or quote in command `{command}`");
    }
    parsed.finish_word();
    if parsed.words.is_empty() {
        bail!("command cannot be empty");
    }
    Ok(parsed.words)
}

pub(super) fn project_command(project: &Path, command: &str, http: bool) -> Result<Vec<String>> {
    let mut words = parse_command(command)?;
    let program = &words[0];
    if Path::new(program).components().count() == 1 {
        let mut candidates = vec![
            crate::python_runtime::bin_directory(project).join(program),
            crate::python_runtime::bin_directory(project)
                .join(format!("{program}{}", std::env::consts::EXE_SUFFIX)),
            project.join("node_modules/.bin").join(program),
            project
                .join("node_modules/.bin")
                .join(format!("{program}{}", std::env::consts::EXE_SUFFIX)),
        ];
        if matches!(
            program.as_str(),
            "python" | "python3" | "python.exe" | "python3.exe"
        ) {
            candidates.insert(0, crate::python_runtime::interpreter(project));
        }
        if let Some(executable) = candidates.iter().find(|path| path.is_file()) {
            words[0] = shell_path(
                executable
                    .strip_prefix(project)
                    .context("making oracle executable project-relative")?,
            );
        }
    }
    let words = preserve_environment_paths(project, words);
    Ok(if http {
        words
    } else {
        preserve_working_directory(project, &words)
    })
}

fn preserve_working_directory(project: &Path, words: &[String]) -> Vec<String> {
    let command = words
        .iter()
        .map(|word| shell_quote(word))
        .collect::<Vec<_>>()
        .join(" ");
    // rust-anything gives CLI cases an empty cwd, hiding relative-file failures as behavior.
    vec![
        crate::process::shell().to_string_lossy().into_owned(),
        "-c".to_owned(),
        format!(
            "cd {} && exec {command} \"$@\"",
            shell_quote(&shell_path(project))
        ),
        "upgrade-anything-oracle".to_owned(),
    ]
}

fn preserve_environment_paths(project: &Path, words: Vec<String>) -> Vec<String> {
    let environment = crate::python_runtime::bin_directory(project);
    if !words.iter().any(|word| {
        let path = project.join(word);
        path.starts_with(&environment) && path.is_file()
    }) {
        return words;
    }
    // rust-anything canonicalizes path arguments, which bypasses a venv's pyvenv.cfg.
    let command = words
        .iter()
        .map(|word| {
            let path = project.join(word);
            let looks_like_path = word.contains('/') || word.contains('\\') || path.is_file();
            let word = if !word.starts_with('-') && looks_like_path && path.exists() {
                shell_path(&path)
            } else {
                word.clone()
            };
            shell_quote(&word)
        })
        .collect::<Vec<_>>()
        .join(" ");
    vec![
        crate::process::shell().to_string_lossy().into_owned(),
        "-c".to_owned(),
        format!("exec {command} \"$@\""),
        "upgrade-anything-oracle".to_owned(),
    ]
}

fn shell_path(path: &Path) -> String {
    let path = path.to_string_lossy();
    if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.into_owned()
    }
}

pub(super) fn replay_command(project: &Path, command: &str, http: bool) -> Result<String> {
    Ok(project_command(project, command, http)?
        .iter()
        .map(|word| shell_quote(word))
        .collect::<Vec<_>>()
        .join(" "))
}

impl CommandWords {
    fn push(&mut self, character: char) {
        if self.escaped {
            self.word.push(character);
            self.escaped = false;
            self.started = true;
            return;
        }
        match (self.quote, character) {
            (Some('\''), '\'') | (Some('"'), '"') => self.quote = None,
            (Some('\''), _) => self.word.push(character),
            (Some('"'), '\\') => self.escaped = true,
            (Some('"'), _) => self.word.push(character),
            (Some(_), character) => self.word.push(character),
            (None, '\\') => {
                self.escaped = true;
                self.started = true;
            }
            (None, '\'') | (None, '"') => {
                self.quote = Some(character);
                self.started = true;
            }
            (None, character) if character.is_whitespace() => self.finish_word(),
            (None, character) => {
                self.word.push(character);
                self.started = true;
            }
        }
    }

    fn finish_word(&mut self) {
        if self.started {
            self.words.push(std::mem::take(&mut self.word));
            self.started = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_command;

    #[test]
    fn command_parser_preserves_quoted_arguments() {
        assert_eq!(
            parse_command("python3 'scripts/my app.py' --label=\"hello world\"")
                .expect("command should parse"),
            ["python3", "scripts/my app.py", "--label=hello world"]
        );
    }

    #[test]
    fn command_parser_rejects_empty_and_unclosed_commands() {
        assert!(parse_command("  ").is_err());
        assert!(parse_command("python3 'unfinished").is_err());
    }
}
