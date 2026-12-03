//! Install a rung's dependencies in its worktree with the package manager the project uses.
//! Python package rungs start from the baseline environment's versions, then install the
//! bumped manifest.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use super::find_ecosystem;
use crate::ecosystem::{EcosystemInventory, EcosystemKind, LockfileKind, is_requirements_file};
use crate::plan::Rung;
use crate::process::{self, Cancellation};
use crate::python_runtime;
use crate::state::StatePaths;

pub(super) fn install(
    repo: &Path,
    inventories: &[EcosystemInventory],
    rung: &Rung,
    paths: &StatePaths,
    cancellation: &Cancellation,
) -> Result<()> {
    let kind = rung.query.ecosystem;
    let ecosystem = find_ecosystem(inventories, kind)?;
    if let Some(error) = crate::node_runtime::unavailable(repo, Some(rung), cancellation) {
        anyhow::bail!(error);
    }
    match kind {
        EcosystemKind::Python => install_python(repo, rung, paths, cancellation),
        EcosystemKind::Node => install_node(repo, ecosystem, cancellation),
    }
}

fn install_python(
    repo: &Path,
    rung: &Rung,
    paths: &StatePaths,
    cancellation: &Cancellation,
) -> Result<()> {
    let environment = repo.join(".venv");
    let interpreter = python_runtime::interpreter(repo);
    let interpreter_name = interpreter.to_string_lossy().into_owned();
    let uv = process::executable_on_path("uv");
    if let Some(version) = python_runtime::target(rung) {
        python_runtime::create(repo, paths, version, cancellation)?;
    } else {
        create_python_environment(repo, &environment, paths, uv, cancellation)?;
        install_baseline_packages(repo, &interpreter_name, uv, paths, rung, cancellation);
    }
    install_python_requirements(repo, &interpreter_name, uv, cancellation)?;
    install_python_project(repo, &interpreter_name, uv, cancellation)
}

fn create_python_environment(
    repo: &Path,
    environment: &Path,
    paths: &StatePaths,
    uv: bool,
    cancellation: &Cancellation,
) -> Result<()> {
    let python = baseline_interpreter(paths);
    if uv {
        let mut arguments = vec!["venv".into(), "--allow-existing".into()];
        if let Some(python) = &python {
            arguments.extend(["--python".into(), python.clone()]);
        }
        arguments.push(environment.to_string_lossy().into_owned());
        return run_process(
            repo,
            "uv",
            &arguments,
            "creating Python virtual environment",
            cancellation,
        );
    }
    let fallback = if process::executable_on_path(python_runtime::SYSTEM_PYTHON) {
        python_runtime::SYSTEM_PYTHON
    } else {
        "python"
    };
    run_process(
        repo,
        python.as_deref().unwrap_or(fallback),
        &[
            "-m".into(),
            "venv".into(),
            environment.to_string_lossy().into_owned(),
        ],
        "creating Python virtual environment",
        cancellation,
    )
}

/// Start the upgraded environment from the baseline one, like a lockfile would: test tools
/// installed by hand stay available, and other packages keep the versions the baseline tests
/// ran against. The upgraded package is left out so the bumped manifest decides its version.
/// This is best effort; the manifest install that follows still runs if it fails.
fn install_baseline_packages(
    repo: &Path,
    interpreter: &str,
    uv: bool,
    paths: &StatePaths,
    rung: &Rung,
    cancellation: &Cancellation,
) {
    let installed = baseline_packages(paths, &rung.query.name).and_then(|packages| {
        if packages.is_empty() {
            return Ok(());
        }
        let mut arguments = python_installer_arguments(interpreter, uv);
        arguments.extend(packages);
        run_process(
            repo,
            python_installer_program(interpreter, uv),
            &arguments,
            "install the baseline Python packages",
            cancellation,
        )
    });
    if let Err(error) = installed {
        anstream::eprintln!(
            "{} continuing without the baseline package versions: {error:#}",
            crate::style::paint(crate::style::DIM, "note:")
        );
    }
}

fn baseline_packages(paths: &StatePaths, upgraded: &str) -> Result<Vec<String>> {
    let Some(python) = baseline_interpreter(paths) else {
        return Ok(Vec::new());
    };
    let output = process::output(
        Command::new(python)
            .args(["-I", "-c", include_str!("baseline_packages.py"), upgraded])
            .current_dir(&paths.root),
        "listing the baseline Python packages",
    )?;
    ensure!(
        output.status.success(),
        "listing the baseline Python packages failed with {}",
        output.status
    );
    serde_json::from_slice(&output.stdout).context("reading the baseline Python package list")
}

fn baseline_interpreter(paths: &StatePaths) -> Option<String> {
    let python = python_runtime::interpreter(paths.root.parent()?);
    python
        .is_file()
        .then(|| python.to_string_lossy().into_owned())
}

fn install_python_requirements(
    repo: &Path,
    interpreter: &str,
    uv: bool,
    cancellation: &Cancellation,
) -> Result<()> {
    let mut requirements = fs::read_dir(repo)
        .with_context(|| format!("listing Python requirements in {}", repo.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .context("listing Python requirements")?;
    requirements.retain(|entry| is_requirements_file(&entry.file_name().to_string_lossy()));
    requirements.sort_by_key(std::fs::DirEntry::file_name);
    for entry in requirements {
        install_python_requirements_file(repo, interpreter, uv, &entry.file_name(), cancellation)?;
    }
    Ok(())
}

fn install_python_requirements_file(
    repo: &Path,
    interpreter: &str,
    uv: bool,
    filename: &std::ffi::OsStr,
    cancellation: &Cancellation,
) -> Result<()> {
    let mut arguments = python_installer_arguments(interpreter, uv);
    arguments.extend(["-r".into(), filename.to_string_lossy().into_owned()]);
    run_process(
        repo,
        python_installer_program(interpreter, uv),
        &arguments,
        "install Python requirements",
        cancellation,
    )
}

fn install_python_project(
    repo: &Path,
    interpreter: &str,
    uv: bool,
    cancellation: &Cancellation,
) -> Result<()> {
    if !requirements_missing_package_install(repo)? {
        return Ok(());
    }
    let mut arguments = python_installer_arguments(interpreter, uv);
    arguments.extend(["-e".into(), ".".into()]);
    let program = python_installer_program(interpreter, uv);
    let isolated = match run_process(
        repo,
        program,
        &arguments,
        "install Python project",
        cancellation,
    ) {
        Err(error) if !cancellation.requested() => error,
        result => return result,
    };
    // A setup.py that imports its own package (to read a version, say) needs the requirements
    // installed above, which an isolated build environment does not have.
    run_process(
        repo,
        program,
        &without_build_isolation(&arguments),
        "install Python project without build isolation",
        cancellation,
    )
    .map_err(|retry| isolated.context(format!("{retry:#}")))
}

/// The editable install arguments with build isolation off, placed before `-e .`.
fn without_build_isolation(arguments: &[String]) -> Vec<String> {
    let mut retry = arguments.to_vec();
    retry.insert(retry.len().saturating_sub(2), "--no-build-isolation".into());
    retry
}

fn requirements_missing_package_install(repo: &Path) -> Result<bool> {
    if repo.join("setup.py").is_file() || setup_config_has_project(repo)? {
        return Ok(true);
    }
    let has_requirements = fs::read_dir(repo)
        .with_context(|| format!("listing Python project {}", repo.display()))?
        .collect::<std::io::Result<Vec<_>>>()
        .context("listing Python project files")?
        .iter()
        .any(|entry| is_requirements_file(&entry.file_name().to_string_lossy()));
    if has_requirements || !repo.join("pyproject.toml").is_file() {
        return Ok(false);
    }
    project_has_name(&repo.join("pyproject.toml"))
}

fn setup_config_has_project(repo: &Path) -> Result<bool> {
    let path = repo.join("setup.cfg");
    if !path.is_file() {
        return Ok(false);
    }
    let content =
        fs::read_to_string(&path).context("reading setup.cfg to determine install mode")?;
    Ok(content.lines().any(|line| line.trim() == "[metadata]"))
}

fn project_has_name(path: &Path) -> Result<bool> {
    let content =
        fs::read_to_string(path).context("reading pyproject.toml to determine install mode")?;
    let document: toml::Value = content.parse().context("parsing pyproject.toml")?;
    Ok(document
        .get("project")
        .and_then(|project| project.get("name"))
        .or_else(|| {
            document
                .get("tool")
                .and_then(|tool| tool.get("poetry"))?
                .get("name")
        })
        .and_then(toml::Value::as_str)
        .is_some())
}

fn python_installer_arguments(interpreter: &str, uv: bool) -> Vec<String> {
    if uv {
        vec![
            "pip".into(),
            "install".into(),
            "--python".into(),
            interpreter.into(),
        ]
    } else {
        vec!["-m".into(), "pip".into(), "install".into()]
    }
}

fn python_installer_program(interpreter: &str, uv: bool) -> &str {
    if uv { "uv" } else { interpreter }
}

fn install_node(
    repo: &Path,
    ecosystem: &EcosystemInventory,
    cancellation: &Cancellation,
) -> Result<()> {
    let (manager, arguments): (&str, &[&str]) =
        match ecosystem.lockfile.as_ref().map(|lock| &lock.kind) {
            Some(LockfileKind::Pnpm) => ("pnpm", &["install", "--no-frozen-lockfile"]),
            Some(LockfileKind::Yarn) => ("yarn", &["install"]),
            Some(LockfileKind::Npm) | None => ("npm", &["install"]),
        };
    run_process(
        repo,
        manager,
        &arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect::<Vec<_>>(),
        "install Node dependencies",
        cancellation,
    )
}

fn run_process(
    repo: &Path,
    program: &str,
    arguments: &[String],
    stage: &str,
    cancellation: &Cancellation,
) -> Result<()> {
    let mut command = Command::new(process::program(program));
    if program == "uv" {
        command.env("UV_CACHE_DIR", repo.join(".upgrade/cache/uv"));
    }
    let output = process::output_cancellable(
        command.args(arguments).current_dir(repo),
        None,
        stage,
        cancellation,
    )?;
    ensure!(
        output.status.success(),
        "{stage} failed with {}: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim(),
        String::from_utf8_lossy(&output.stdout).trim()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        baseline_interpreter, baseline_packages, python_installer_arguments,
        requirements_missing_package_install, without_build_isolation,
    };
    use crate::python_runtime;
    use crate::state::StatePaths;
    use std::fs;

    #[test]
    fn baseline_packages_pin_registry_installs_except_the_upgraded_package() {
        let repo = tempfile::tempdir().unwrap();
        let paths = StatePaths::new(repo.path());
        fs::create_dir_all(&paths.root).unwrap();
        let system = if cfg!(windows) { "python" } else { "python3" };
        let created = std::process::Command::new(system)
            .args(["-m", "venv", "--without-pip"])
            .arg(repo.path().join(".venv"))
            .status()
            .unwrap();
        assert!(created.success());
        let python = python_runtime::interpreter(repo.path());
        let site = std::process::Command::new(&python)
            .args([
                "-I",
                "-c",
                "import sysconfig; print(sysconfig.get_path('purelib'))",
            ])
            .output()
            .unwrap();
        let site = std::path::PathBuf::from(String::from_utf8(site.stdout).unwrap().trim());
        for (name, version, direct_url) in [
            ("pytest", "8.3.5", false),
            ("Typing_Extensions", "4.12.2", false),
            ("pip", "25.0", false),
            ("my-project", "0.1.0", true),
        ] {
            let metadata = site.join(format!("{name}-{version}.dist-info"));
            fs::create_dir_all(&metadata).unwrap();
            fs::write(
                metadata.join("METADATA"),
                format!(
                    "Metadata-Version: 2.1
Name: {name}
Version: {version}
"
                ),
            )
            .unwrap();
            if direct_url {
                fs::write(
                    metadata.join("direct_url.json"),
                    r#"{"url": "file:///p", "dir_info": {}}"#,
                )
                .unwrap();
            }
        }
        assert_eq!(
            baseline_packages(&paths, "typing-extensions").unwrap(),
            ["pytest==8.3.5"]
        );
    }

    #[test]
    fn package_environment_selects_the_baseline_interpreter() {
        let repo = tempfile::tempdir().unwrap();
        let paths = StatePaths::new(repo.path());
        assert!(baseline_interpreter(&paths).is_none());
        let python = python_runtime::interpreter(repo.path());
        fs::create_dir_all(python.parent().unwrap()).unwrap();
        fs::write(&python, "local baseline interpreter").unwrap();
        assert_eq!(baseline_interpreter(&paths).as_deref(), python.to_str());
    }

    #[test]
    fn retried_editable_installs_turn_off_build_isolation_for_pip_and_uv() {
        for (uv, expected) in [
            (false, "-m pip install --no-build-isolation -e ."),
            (true, "pip install --python py --no-build-isolation -e ."),
        ] {
            let mut arguments = python_installer_arguments("py", uv);
            arguments.extend(["-e".into(), ".".into()]);
            assert_eq!(without_build_isolation(&arguments).join(" "), expected);
        }
    }

    #[test]
    fn installs_legacy_projects_even_when_requirements_are_present() {
        for (filename, content) in [
            (
                "setup.py",
                "from setuptools import setup\nsetup(name='sample')\n",
            ),
            ("setup.cfg", "[metadata]\nname = sample\n"),
        ] {
            let repo = tempfile::tempdir().unwrap();
            fs::write(repo.path().join(filename), content).unwrap();
            fs::write(
                repo.path().join("requirements.txt"),
                "sample-dependency>=1\n",
            )
            .unwrap();
            assert!(requirements_missing_package_install(repo.path()).unwrap());
        }
    }
}
