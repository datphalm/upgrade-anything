//! Reuse the saved baseline when it was frozen at the current commit; record it again when not.

use std::path::Path;

use anyhow::{Context, Result};

use crate::freeze::Baseline;
use crate::state::{StatePaths, read_json};

pub(super) fn ensure_current(repo: &Path, paths: &StatePaths, source_head: &str) -> Result<()> {
    let baseline_path = paths.baseline.join("baseline.json");
    let is_current = read_json::<Baseline>(&baseline_path)
        .ok()
        .is_some_and(|baseline| {
            baseline.schema == "upgrade-anything/baseline@1"
                && baseline.source_head.as_deref() == Some(source_head)
        });
    if is_current {
        let head = source_head.get(..7).unwrap_or(source_head);
        let reused = format!("reused for HEAD {head}");
        anstream::println!("{}", crate::style::field("baseline", reused));
        return Ok(());
    }
    crate::freeze::run(repo, None, &[], None, paths.baseline.exists(), false).with_context(|| {
        format!(
            "freezing failed; install the project's test tools, or run `upgrade-anything freeze --repo {} --test-cmd '<command>' --force`",
            crate::process::shell_quote(&repo.to_string_lossy())
        )
    })
}
