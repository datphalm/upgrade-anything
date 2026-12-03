//! `setup`: install the shared upgrade-anything skill for Claude Code, Codex and OpenCode.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;

const SKILL: &str = include_str!("SKILL.md");

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Agent {
    Claude,
    Codex,
    Opencode,
}

impl Agent {
    fn directory(self) -> &'static str {
        match self {
            Self::Claude => ".claude/skills",
            Self::Codex => ".codex/skills",
            Self::Opencode => ".config/opencode/skills",
        }
    }
}

pub fn run(agents: &[Agent], home: Option<&Path>, dry_run: bool) -> Result<()> {
    let home = home_directory(home)?;
    ensure!(!agents.is_empty(), "select at least one agent");
    let paths = agents
        .iter()
        .map(|agent| {
            agent
                .directory()
                .split('/')
                .chain(["upgrade-anything", "SKILL.md"])
                .fold(home.clone(), |path, part| path.join(part))
        })
        .collect::<BTreeSet<_>>();
    for path in paths {
        if !dry_run {
            let parent = path
                .parent()
                .context("skill path has no parent directory")?;
            fs::create_dir_all(parent)
                .with_context(|| format!("creating skill directory {}", parent.display()))?;
            fs::write(&path, SKILL).with_context(|| format!("writing skill {}", path.display()))?;
        }
        println!("{}", path.display());
    }
    Ok(())
}

fn home_directory(home: Option<&Path>) -> Result<PathBuf> {
    let home = home
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        // Windows has no HOME outside Git Bash and similar shells.
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from));
    let home = home.context("home directory is unavailable; pass --home")?;
    ensure!(
        !home.as_os_str().is_empty(),
        "home directory is empty; pass --home"
    );
    Ok(home)
}
