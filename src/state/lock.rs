//! An exclusive lock on `.upgrade/`, so two commands never change the same state at once.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;

use crate::state::Canonical;
use anyhow::{Context, Result, bail};
use fs2::FileExt;

pub(crate) struct StateLock {
    file: File,
}

impl StateLock {
    pub(crate) fn acquire(repo: &Path) -> Result<Self> {
        let repo = repo
            .canonical()
            .with_context(|| format!("resolving repository path {}", repo.display()))?;
        let state = repo.join(".upgrade");
        super::safe_path(&repo, &state)?;
        fs::create_dir_all(&state)
            .with_context(|| format!("creating upgrade state directory {}", state.display()))?;
        let path = state.join("lock");
        super::safe_path(&repo, &path)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("opening upgrade lock {}", path.display()))?;
        match FileExt::try_lock_exclusive(&file) {
            Ok(()) => Ok(Self { file }),
            // Windows reports a held lock as ERROR_LOCK_VIOLATION rather than WouldBlock.
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.raw_os_error() == fs2::lock_contended_error().raw_os_error() =>
            {
                bail!(
                    "another upgrade-anything command is running for {}",
                    repo.display()
                )
            }
            Err(error) => Err(error).with_context(|| format!("locking {}", path.display())),
        }
    }
}

impl Drop for StateLock {
    fn drop(&mut self) {
        // A concurrent fork can briefly inherit this descriptor before its exec closes it.
        let _ = FileExt::unlock(&self.file);
    }
}

#[cfg(test)]
mod tests {
    use super::StateLock;

    #[test]
    fn exclusive_lock_rejects_concurrent_runs_and_releases_after_drop() {
        let directory = tempfile::tempdir().unwrap();
        let first = StateLock::acquire(directory.path()).unwrap();
        assert!(StateLock::acquire(directory.path()).is_err());
        drop(first);
        let second = StateLock::acquire(directory.path()).unwrap();
        assert!(directory.path().join(".upgrade/lock").is_file());
        drop(second);
        assert!(StateLock::acquire(directory.path()).is_ok());
    }

    #[test]
    fn duplicated_descriptors_do_not_keep_a_dropped_owner_locked() {
        let directory = tempfile::tempdir().unwrap();
        let first = StateLock::acquire(directory.path()).unwrap();
        let inherited = first.file.try_clone().unwrap();
        assert!(StateLock::acquire(directory.path()).is_err());
        drop(first);
        let next = StateLock::acquire(directory.path()).unwrap();
        assert!(StateLock::acquire(directory.path()).is_err());
        drop(inherited);
        assert!(StateLock::acquire(directory.path()).is_err());
        drop(next);
        assert!(StateLock::acquire(directory.path()).is_ok());
    }
}
