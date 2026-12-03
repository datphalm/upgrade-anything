//! Changed or deleted snapshot files (`.snap` and `.md` files under `snapshots/` or
//! `__snapshots__/`).

use std::collections::BTreeMap;

use super::{AntiCheatFinding, DiffExcerpt, finding};
use crate::freeze::inventory::{TestFileSnapshot, is_test_snapshot};

pub(super) fn compare(
    before: &[TestFileSnapshot],
    after: &[TestFileSnapshot],
) -> Vec<AntiCheatFinding> {
    let after: BTreeMap<_, _> = after
        .iter()
        .map(|file| (file.path.as_str(), file))
        .collect();
    before
        .iter()
        .filter(|file| is_test_snapshot(std::path::Path::new(&file.path)))
        .filter_map(|file| {
            let current = after.get(file.path.as_str());
            if current.is_some_and(|current| current.sha256 == file.sha256) {
                return None;
            }
            let old = format!("snapshot SHA-256: {}", file.sha256);
            let new = current.map_or_else(
                || "snapshot deleted".to_owned(),
                |current| format!("snapshot SHA-256: {}", current.sha256),
            );
            let mut edited = finding(
                "expected-test-value-edited",
                vec![file.path.clone()],
                vec!["Recorded test snapshot changed; inspect its data in the patch.".to_owned()],
            );
            edited.excerpts.push(DiffExcerpt {
                path: file.path.clone(),
                before_line: 1,
                line: 1,
                before: vec![old],
                after: vec![new],
            });
            Some(edited)
        })
        .collect()
}
