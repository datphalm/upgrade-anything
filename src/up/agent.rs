//! Find the coding agent to use (Claude Code, Codex, OpenCode or a custom command) and
//! validate a custom command.

use std::path::Path;

use anyhow::ensure;

use crate::style;

pub(super) struct Detection {
    pub name: &'static str,
    pub status: &'static str,
    pub command: Option<String>,
}

impl Detection {
    pub(super) fn print(&self) {
        if self.command.is_some() {
            let agent = format!("{} ({})", self.name, self.status);
            anstream::println!("{}", style::field("agent", agent));
        } else {
            let missing = style::paint(style::WARN, "none found; each rung is evaluated once");
            anstream::println!("{}", style::field("agent", missing));
            let hint = "pass --agent '<command containing {task}>' to enable repairs";
            anstream::println!("{}", style::field("", style::paint(style::DIM, hint)));
        }
    }

    pub(super) fn print_recovery(&self, repo: &Path, rung: &crate::plan::Rung) {
        let worktree =
            crate::state::shown(&crate::state::StatePaths::new(repo).worktrees.join(&rung.id));
        anstream::println!(
            "\n{}  Inspect the report and the worktree at {worktree}.",
            style::paint(style::BOLD, "Next")
        );
        let repo = match crate::state::shown(repo).as_str() {
            "." => String::new(),
            _ => format!(
                " --repo {}",
                crate::process::shell_quote(&repo.to_string_lossy())
            ),
        };
        println!("      Rerun up with more --rounds, or resume this rung with an agent:");
        anstream::println!(
            "      {}",
            style::paint(
                style::DIM,
                format!(
                    "upgrade-anything go{repo} --resume --rung '{}' --agent '<command containing {{task}}>'",
                    rung.id
                )
            )
        );
    }
}

struct Template {
    name: &'static str,
    command: &'static str,
    help_check: &'static str,
}

// Keep help evidence with discovery so an unavailable CLI is never described as verified.
const TEMPLATES: &[Template] = &[
    // `auto` lets the agent run the tests itself; `acceptEdits` only allows file edits.
    // The `env -u` keeps a session started from inside Claude Code from inheriting
    // the parent session's markers, which make the child report "Not logged in".
    Template {
        name: "claude",
        command: "env -u CLAUDECODE -u CLAUDE_CODE_ENTRYPOINT claude -p --permission-mode auto \"$(cat {task})\"",
        help_check: "checked with Claude Code 2.1.319: a real meow 9 to 10 repair ran the tests and verified",
    },
    // `--full-auto` was removed in Codex 0.171; `--sandbox workspace-write` works in old
    // and new releases and still lets the agent run the tests.
    Template {
        name: "codex",
        command: "codex exec --sandbox workspace-write \"$(cat {task})\"",
        help_check: "checked with Codex CLI 0.171: a real meow 9 to 10 repair ran the tests and verified",
    },
    Template {
        name: "opencode",
        command: "opencode run --auto \"$(cat {task})\"",
        help_check: "checked with `opencode run --help` (OpenCode 1.19.6)",
    },
];

pub(super) fn resolve(requested: Option<&str>) -> Detection {
    if let Some(command) = requested {
        return Detection {
            name: "custom",
            status: "user supplied",
            command: Some(command.to_owned()),
        };
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    resolve_in_path(&path)
}

pub(super) fn validate_command(command: Option<&str>) -> anyhow::Result<()> {
    if let Some(command) = command {
        ensure!(
            command.contains("{task}"),
            "--agent must contain the {{task}} placeholder; for example `--agent 'opencode run \"$(cat {{task}})\"'`"
        );
    }
    Ok(())
}

fn resolve_in_path(path: &std::ffi::OsStr) -> Detection {
    let directories = std::env::split_paths(path).collect::<Vec<_>>();
    TEMPLATES
        .iter()
        .find(|template| {
            directories
                .iter()
                .any(|directory| executable(directory, template.name))
        })
        .map_or(
            Detection {
                name: "none",
                status: "no supported CLI found on PATH",
                command: None,
            },
            |template| Detection {
                name: template.name,
                status: template.help_check,
                command: Some(template.command.to_owned()),
            },
        )
}

fn executable(directory: &Path, name: &str) -> bool {
    let path = directory.join(name);
    is_executable(&path)
        || is_executable(&directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        metadata.is_file()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    use super::{TEMPLATES, resolve_in_path, validate_command};

    #[test]
    fn detects_agents_in_documented_order_and_uses_help_checked_template() {
        let directory = tempfile::tempdir().unwrap();
        for name in ["claude", "codex", "opencode"] {
            let path = directory.path().join(name);
            fs::write(&path, "").unwrap();
            #[cfg(unix)]
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let detection = resolve_in_path(directory.path().as_os_str());
        assert_eq!(detection.name, "claude");
        assert!(detection.command.unwrap().contains("{task}"));
        fs::remove_file(directory.path().join("claude")).unwrap();
        assert_eq!(resolve_in_path(directory.path().as_os_str()).name, "codex");
        fs::remove_file(directory.path().join("codex")).unwrap();
        assert_eq!(
            resolve_in_path(directory.path().as_os_str()).name,
            "opencode"
        );
        let template = TEMPLATES
            .iter()
            .find(|template| template.name == "opencode")
            .unwrap();
        assert!(template.help_check.contains("opencode run --help"));
    }

    #[test]
    fn reports_no_agent_and_requires_task_placeholder_for_explicit_commands() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(resolve_in_path(directory.path().as_os_str()).name, "none");
        assert!(validate_command(Some("opencode run")).is_err());
        assert!(validate_command(Some("opencode run {task}")).is_ok());
        assert_eq!(
            super::resolve(Some("custom {task}")).command.as_deref(),
            Some("custom {task}")
        );
    }

    #[cfg(unix)]
    #[test]
    fn ignores_non_executable_agent_files_on_path() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("claude"), "not executable").unwrap();
        fs::set_permissions(
            directory.path().join("claude"),
            fs::Permissions::from_mode(0o644),
        )
        .unwrap();
        assert_eq!(resolve_in_path(directory.path().as_os_str()).name, "none");
    }
}
