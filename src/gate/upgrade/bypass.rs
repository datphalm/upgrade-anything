//! Find a copy of the old package inside the project: vendored modules that shadow the
//! package, or imports redirected to a local copy.

use std::path::Path;

use anyhow::Result;

use super::{finding, manifest, source};
use crate::ecosystem::EcosystemKind;
use crate::freeze::inventory::is_test_path;
use crate::gate::AntiCheatFinding;
use crate::plan::Rung;
use crate::version::SubjectKind;

pub(super) fn check(
    repository: &Path,
    target: &Path,
    rung: &Rung,
) -> Result<Vec<AntiCheatFinding>> {
    if rung.query.kind == SubjectKind::Runtime {
        return Ok(Vec::new());
    }
    let module = manifest::module_name(rung);
    let mut paths = Vec::new();
    source::files(target, target, &mut paths)?;
    let contents = paths
        .iter()
        .map(|path| source::read(target, path))
        .collect::<Result<Vec<_>>>()?;
    let mut findings = Vec::new();
    for path in paths {
        if is_test_path(Path::new(&path)) {
            continue;
        }
        let active_copy = shadows_package(&path, &module, rung.query.ecosystem)
            && imports_copy(&contents, &path, &module);
        findings.extend(check_file(
            repository,
            target,
            &path,
            &module,
            rung.query.ecosystem,
            active_copy,
        )?);
    }
    Ok(findings)
}

fn check_file(
    repository: &Path,
    target: &Path,
    path: &str,
    module: &str,
    ecosystem: EcosystemKind,
    active_copy: bool,
) -> Result<Vec<AntiCheatFinding>> {
    let before = source::read(repository, path)?;
    let after = source::read(target, path)?;
    if before == after && repository.join(path).exists() {
        return Ok(Vec::new());
    }
    let mut findings = Vec::new();
    if !repository.join(path).exists() && active_copy {
        findings.push(finding(
            "rung-package-bypassed",
            vec![path.to_owned()],
            vec![format!("new local copy can shadow or vendor {module}")],
        ));
    }
    for (index, line) in after.lines().enumerate() {
        if !before.lines().any(|original| original == line)
            && replaces_package(line, module, ecosystem)
        {
            findings.push(finding(
                "rung-package-bypassed",
                vec![path.to_owned()],
                vec![format!(
                    "{path}:{} replaces the upgraded package: {}",
                    index + 1,
                    line.trim()
                )],
            ));
        }
    }
    Ok(findings)
}

fn imports_copy(contents: &[String], path: &str, module: &str) -> bool {
    let vendored = ["vendor/", "vendored/", "_vendor/"]
        .iter()
        .any(|prefix| path.starts_with(prefix));
    let import_path = path
        .trim_end_matches("/__init__.py")
        .trim_end_matches("/index.js")
        .trim_end_matches(".py")
        .trim_end_matches(".js");
    contents.iter().flat_map(|text| text.lines()).any(|line| {
        let line = line.trim_start();
        if vendored {
            let python = import_path.replace('/', ".");
            [format!("from {python} import "), format!("import {python}")]
                .iter()
                .any(|prefix| line.starts_with(prefix))
                || ['\'', '"'].iter().any(|quote| {
                    line.contains(&format!("{quote}./{import_path}{quote}"))
                        || line.contains(&format!("{quote}{import_path}{quote}"))
                })
        } else {
            line.starts_with(&format!("from {module} import "))
                || line.starts_with(&format!("from {module}."))
                || line
                    .strip_prefix(&format!("import {module}"))
                    .is_some_and(|tail| tail.is_empty() || tail.starts_with(['.', ',', ' ', ';']))
        }
    })
}

fn shadows_package(path: &str, module: &str, ecosystem: EcosystemKind) -> bool {
    if ecosystem == EcosystemKind::Python
        && [
            format!("{module}.py"),
            format!("{module}/__init__.py"),
            format!("src/{module}.py"),
            format!("src/{module}/__init__.py"),
        ]
        .contains(&path.to_owned())
    {
        return true;
    }
    ["vendor", "vendored", "_vendor"].iter().any(|directory| {
        let prefix = format!("{directory}/{module}");
        path.starts_with(&format!("{prefix}/"))
            || path == format!("{prefix}.py")
            || path == format!("{prefix}.js")
    })
}

fn replaces_package(line: &str, module: &str, ecosystem: EcosystemKind) -> bool {
    let line = line.trim_start();
    if line.starts_with('#') || line.starts_with("//") {
        return false;
    }
    let code: String = line
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    for quote in ['\'', '"'] {
        let lookup = match ecosystem {
            EcosystemKind::Python => format!("sys.modules[{quote}{module}{quote}]"),
            EcosystemKind::Node => {
                format!("require.cache[require.resolve({quote}{module}{quote})]")
            }
        };
        if code
            .strip_prefix(&lookup)
            .is_some_and(|tail| tail.starts_with('=') && !tail.starts_with("=="))
        {
            return true;
        }
    }
    code.starts_with(&format!("{module}."))
        && code.split_once('=').is_some_and(|(_, value)| {
            value.starts_with("lambda") || value.starts_with("function") || value.contains("=>")
        })
}
