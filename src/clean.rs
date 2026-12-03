//! `clean`: remove the worktrees of one rung or of every rung. Branches stay, and an unverified
//! rung's files are checkpointed first so `go` can resume it.

use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::state::Canonical;
use crate::state::runs::validate_rung_id;
use crate::state::{StatePaths, checkpoint, runs};
use crate::worktree;

pub fn run(repo: &Path, rung: Option<&str>, all: bool) -> Result<()> {
    ensure!(
        rung.is_some() ^ all,
        "choose exactly one of --rung or --all"
    );
    if let Some(id) = rung {
        validate_rung_id(id)?;
    }
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    let paths = StatePaths::new(&repo);
    let mut removed = 0;
    for tree in worktree::list(&repo)? {
        if rung.is_some_and(|id| tree.id != id) {
            continue;
        }
        if let Some(record) = runs::load_id(&paths, &tree.id)?
            && record.state != "verified"
            && tree.path.is_dir()
        {
            checkpoint::save(&paths, &record)?;
        }
        worktree::remove(&repo, &tree.path, &tree.branch)?;
        removed += 1;
    }
    println!(
        "Removed {}; branches and saved progress are kept.",
        crate::style::count(removed, "upgrade worktree")
    );
    Ok(())
}
