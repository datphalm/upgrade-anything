//! `mcp`: a stdio MCP server that exposes plan, freeze, gate and status as tools.

mod protocol;
mod schema;
mod tools;
mod transport;

use std::io;
use std::path::Path;

use crate::state::Canonical;
use anyhow::{Context, Result, ensure};

pub(crate) fn run(repo: &Path) -> Result<()> {
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving MCP repository {}", repo.display()))?;
    ensure!(repo.is_dir(), "MCP repository must be a directory");
    let mut session = protocol::Session::new(repo);
    transport::serve(
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        &mut session,
    )
}
