//! Legacy Python packaging: read and bump `install_requires` in `setup.py`/`setup.cfg`
//! through the embedded `legacy.py`, which parses the files without executing them.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::requirement::parse;
use crate::ecosystem::{EcosystemKind, Package, Runtime};
use crate::process;
use crate::version::canonical_name;

#[derive(Deserialize)]
struct Metadata {
    schema: String,
    fields: Vec<Field>,
}

#[derive(Deserialize)]
struct Field {
    manifest: String,
    field: String,
    value: String,
    span: [usize; 2],
    quoted: bool,
}

pub(super) fn detect(repo: &Path) -> Result<Option<(Vec<Package>, Option<Runtime>)>> {
    if !repo.join("setup.py").is_file() && !repo.join("setup.cfg").is_file() {
        return Ok(None);
    }
    let mut packages = Vec::new();
    let mut runtime = None;
    for field in inspect(repo)?.fields {
        if field.field == "python_requires" {
            runtime = Some(Runtime {
                spec: field.value,
                manifest: field.manifest.into(),
                field: "python_requires".to_owned(),
            });
        } else {
            let (name, spec) = parse(&field.value)?;
            packages.push(Package {
                name,
                spec,
                manifest: field.manifest.into(),
                section: "install_requires".to_owned(),
            });
        }
    }
    Ok(
        (!packages.is_empty() || runtime.is_some() || repo.join("setup.py").is_file())
            .then_some((packages, runtime)),
    )
}

pub(crate) fn bump(path: &Path, name: Option<&str>, version: &str) -> Result<()> {
    let repo = path.parent().context("legacy manifest has no parent")?;
    let filename = path
        .file_name()
        .context("legacy manifest has no filename")?;
    let fields = inspect(repo)?.fields.into_iter().filter(|field| {
        Path::new(&field.manifest) == Path::new(filename)
            && match name {
                Some(name) => parse(&field.value)
                    .is_ok_and(|(found, _)| canonical_name(EcosystemKind::Python, &found) == name),
                None => field.field == "python_requires",
            }
    });
    let mut replacements = Vec::new();
    for field in fields {
        let value = name.map_or_else(
            || format!("=={version}"),
            |_| super::replace_version(&field.value, version),
        );
        replacements.push((field.span, value, field.quoted));
    }
    replace_spans(path, replacements)
}

fn replace_spans(path: &Path, mut replacements: Vec<([usize; 2], String, bool)>) -> Result<()> {
    ensure!(
        !replacements.is_empty(),
        "legacy manifest entry was not found"
    );
    let mut content = fs::read_to_string(path)
        .with_context(|| format!("reading legacy manifest {}", path.display()))?;
    replacements.sort_by_key(|(span, _, _)| std::cmp::Reverse(span[0]));
    for ([start, end], value, quoted) in replacements {
        let original = content
            .get(start..end)
            .context("invalid legacy manifest span")?;
        let value = if quoted {
            quote_python_string(&value, original)?
        } else {
            value
        };
        content.replace_range(start..end, &value);
    }
    fs::write(path, content).with_context(|| format!("writing legacy manifest {}", path.display()))
}

fn quote_python_string(value: &str, original: &str) -> Result<String> {
    if original.starts_with('\'') && !original.starts_with("'''") {
        let escaped = value
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('\r', "\\r")
            .replace('\n', "\\n")
            .replace('\t', "\\t");
        return Ok(format!("'{escaped}'"));
    }
    serde_json::to_string(value).context("quoting setup.py dependency")
}

fn inspect(repo: &Path) -> Result<Metadata> {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let output = process::output(
        Command::new(python)
            .args(["-I", "-c", include_str!("legacy.py")])
            .arg(repo),
        "inspecting setup.py/setup.cfg metadata with Python",
    )?;
    ensure!(
        output.status.success(),
        "inspecting setup.py/setup.cfg failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let metadata: Metadata =
        serde_json::from_slice(&output.stdout).context("parsing setup.py/setup.cfg metadata")?;
    ensure!(
        metadata.schema == "upgrade-anything/python-legacy@1",
        "unsupported legacy metadata schema"
    );
    Ok(metadata)
}
