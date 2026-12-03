//! A stable SHA-256 of a directory tree, used to detect edits to the baseline during a round.

use std::fs;
use std::io::Read;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

pub(super) fn tree(root: &Path, path: &Path, hasher: &mut Sha256) -> Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    hasher.update(
        path.strip_prefix(root)
            .unwrap_or(path)
            .as_os_str()
            .as_encoded_bytes(),
    );
    hasher.update([0]);
    if metadata.is_dir() {
        hasher.update(b"directory\0");
        let mut entries = fs::read_dir(path)
            .with_context(|| format!("listing {}", path.display()))?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<std::io::Result<Vec<_>>>()
            .with_context(|| format!("listing {}", path.display()))?;
        entries.sort();
        for entry in entries {
            tree(root, &entry, hasher)?;
        }
    } else if metadata.is_symlink() {
        hasher.update(b"symlink\0");
        let link = fs::read_link(path).with_context(|| format!("reading {}", path.display()))?;
        hasher.update(link.as_os_str().as_encoded_bytes());
    } else {
        ensure!(
            metadata.is_file(),
            "cannot fingerprint non-regular file {}",
            path.display()
        );
        hasher.update(b"file\0");
        hasher.update(metadata.len().to_le_bytes());
        file(path, hasher)?;
    }
    hasher.update([0]);
    Ok(())
}

fn file(path: &Path, hasher: &mut Sha256) -> Result<()> {
    let mut file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut buffer = [0; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .with_context(|| format!("hashing {}", path.display()))?;
        if read == 0 {
            return Ok(());
        }
        hasher.update(&buffer[..read]);
    }
}
