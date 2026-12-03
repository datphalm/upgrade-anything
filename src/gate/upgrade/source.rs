//! List and read the project's source files for the bypass checks, skipping dependency and
//! build directories.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

pub(super) fn files(root: &Path, directory: &Path, paths: &mut Vec<String>) -> Result<()> {
    let entries = fs::read_dir(directory)
        .with_context(|| format!("reading source directory {}", directory.display()))?;
    for entry in entries {
        let entry = entry.context("reading source entry")?;
        let kind = entry.file_type().context("reading source file type")?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if kind.is_dir()
            && !matches!(
                name.as_str(),
                ".git" | ".upgrade" | ".venv" | "venv" | "node_modules" | "target" | "__pycache__"
            )
        {
            files(root, &path, paths)?;
        } else if kind.is_file()
            && matches!(
                path.extension().and_then(|part| part.to_str()),
                Some("py" | "js" | "ts" | "jsx" | "tsx" | "mjs" | "cjs")
            )
        {
            paths.push(
                path.strip_prefix(root)
                    .context("making source path relative")?
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    paths.sort();
    Ok(())
}

pub(super) fn read(root: &Path, relative: &str) -> Result<String> {
    match fs::read_to_string(root.join(relative)) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(error).with_context(|| format!("reading source {relative}")),
    }
}
