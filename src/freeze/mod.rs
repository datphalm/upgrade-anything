//! `freeze`: record the baseline. Runs the tests on the untouched project and saves outcomes,
//! test-file snapshots, reference copies and, when asked, Python calls and CLI/HTTP output.

pub(crate) mod artifacts;
pub(crate) mod call_replay;
pub(crate) mod calls;
pub(crate) mod inventory;
pub(crate) mod javascript_assertions;
pub(crate) mod junit;
pub(crate) mod reference;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::oracle::{Oracle, OracleRecording, OracleRequest, RustAnything};
use crate::process;
use crate::state::{StatePaths, write_json};

use self::inventory::{TestFileSnapshot, snapshot};
use self::junit::{TestOutcome, parse_junit};
use crate::state::Canonical;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Baseline {
    pub(crate) schema: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) source_head: Option<String>,
    pub(crate) test: TestRun,
    pub(crate) test_inventory: TestInventory,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) reference: Option<reference::Reference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) source_outputs: Option<crate::oracle::source_outputs::SourceOutputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) oracle: Option<OracleRecording>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) calls: Option<calls::CallRecording>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct TestRun {
    pub(crate) command: String,
    pub(crate) exit_code: Option<i32>,
    pub(crate) outcomes: Vec<TestOutcome>,
    pub(crate) output_tail: Vec<String>,
    /// How long the baseline suite took; bounds how long the gate waits for a hung suite.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) duration_ms: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct TestInventory {
    pub(crate) files: Vec<TestFileSnapshot>,
}

pub fn run(
    repo: &Path,
    requested_command: Option<&str>,
    cli_commands: &[String],
    http_command: Option<&str>,
    force: bool,
    record_calls: bool,
) -> Result<()> {
    run_with_oracle(
        repo,
        requested_command,
        cli_commands,
        http_command,
        force,
        record_calls,
        &RustAnything,
    )
}

pub fn run_with_oracle(
    repo: &Path,
    requested_command: Option<&str>,
    cli_commands: &[String],
    http_command: Option<&str>,
    force: bool,
    record_calls: bool,
    oracle: &dyn Oracle,
) -> Result<()> {
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    let baseline = record(
        &repo,
        requested_command,
        cli_commands,
        http_command,
        force,
        record_calls,
        oracle,
    )?;
    print_summary(&StatePaths::new(&repo), &baseline);
    Ok(())
}

pub(crate) fn record(
    repo: &Path,
    requested_command: Option<&str>,
    cli_commands: &[String],
    http_command: Option<&str>,
    force: bool,
    record_calls: bool,
    oracle: &dyn Oracle,
) -> Result<Baseline> {
    let repo = repo
        .canonical()
        .with_context(|| format!("resolving repository path {}", repo.display()))?;
    warn_if_uncommitted(&repo);
    let source_head = crate::worktree::clean_head(&repo).ok().flatten();
    let test_files = snapshot(&repo)?;
    let command = match requested_command {
        Some(command) => command.to_owned(),
        None => detect_test_command(&repo, &test_files)?,
    };
    ensure!(!command.trim().is_empty(), "test command cannot be empty");
    let paths = StatePaths::new(&repo);
    prepare_baseline(&paths, force)?;
    let reference = Some(reference::record(&repo, &paths.baseline)?);
    let recorder = record_calls.then(|| calls::Recorder::new(&repo, &paths.baseline));
    if let Some(recorder) = &recorder {
        recorder.prepare()?;
    }
    let test = run_tests(
        &repo,
        command,
        &paths.baseline.join("junit.xml"),
        recorder.as_ref(),
    )?;
    let oracle = record_behavior(oracle, &repo, &paths, cli_commands, http_command)?;
    let source_outputs = crate::oracle::source_outputs::record(&repo, oracle.as_ref())?;
    let baseline = Baseline {
        schema: "upgrade-anything/baseline@1".to_owned(),
        source_head: source_head.filter(|head| {
            crate::worktree::clean_head(&repo).ok().flatten().as_ref() == Some(head)
        }),
        test,
        test_inventory: TestInventory { files: test_files },
        reference,
        source_outputs,
        oracle,
        calls: recorder.map(calls::Recorder::finish).transpose()?,
    };
    write_json(paths.baseline.join("baseline.json"), &baseline)?;
    Ok(baseline)
}

/// `go` upgrades from the last commit, so uncommitted work recorded in the baseline would
/// show up as differences the agent never made.
fn warn_if_uncommitted(repo: &Path) {
    if matches!(crate::worktree::clean_head(repo), Ok(None)) {
        anstream::eprintln!(
            "{} the checkout has uncommitted changes. `go` upgrades from the last commit, \
             so commit them and run freeze again, or the baseline will not match the upgrade.",
            crate::style::paint(crate::style::WARN, "warning:")
        );
    }
}

fn prepare_baseline(paths: &StatePaths, force: bool) -> Result<()> {
    let repository = paths.root.parent().context("finding baseline repository")?;
    crate::state::safe_path(repository, &paths.baseline)?;
    if paths.baseline.exists() {
        ensure!(force, "baseline already exists; pass --force to replace it");
        fs::remove_dir_all(&paths.baseline)
            .with_context(|| format!("replacing baseline at {}", paths.baseline.display()))?;
    }
    fs::create_dir_all(&paths.baseline)
        .with_context(|| format!("creating baseline directory {}", paths.baseline.display()))
}

fn run_tests(
    repo: &Path,
    command: String,
    junit_path: &Path,
    recorder: Option<&calls::Recorder>,
) -> Result<TestRun> {
    let executed_command = with_junit_output(&command, junit_path);
    let mut process = Command::new(crate::process::shell());
    if let Some(recorder) = recorder {
        recorder.configure(&mut process);
    }
    let started = std::time::Instant::now();
    let output = process::output(
        process
            .arg("-c")
            .arg(&executed_command)
            .current_dir(repo)
            .env("PATH", process::project_path(repo)?),
        &format!("running test command `{command}`"),
    )?;
    let duration_ms = u64::try_from(started.elapsed().as_millis()).ok();
    let outcomes = read_outcomes(junit_path)?;
    Ok(TestRun {
        command,
        exit_code: output.status.code(),
        outcomes,
        output_tail: output_tail(&output),
        duration_ms,
    })
}

fn record_behavior(
    oracle: &dyn Oracle,
    repo: &Path,
    paths: &StatePaths,
    cli_commands: &[String],
    http_command: Option<&str>,
) -> Result<Option<OracleRecording>> {
    if cli_commands.is_empty() && http_command.is_none() {
        Ok(None)
    } else {
        Ok(Some(oracle.record(&OracleRequest {
            repository: repo.to_path_buf(),
            recording_dir: paths.baseline.join("oracle"),
            cli_commands: cli_commands.to_vec(),
            http_command: http_command.map(str::to_owned),
        })?))
    }
}

fn print_summary(paths: &StatePaths, baseline: &Baseline) {
    let exit = baseline.test.exit_code.map_or_else(
        || "terminated by signal".to_owned(),
        |code| format!("exit code {code}"),
    );
    let tests = match baseline.test.outcomes.len() {
        0 => exit,
        count => format!("{count} tests, {exit}"),
    };
    let recorded = format!(
        "recorded in {} · {tests}",
        crate::state::shown(&paths.baseline)
    );
    anstream::println!("{}", crate::style::field("baseline", recorded));
    if let Some(calls) = &baseline.calls {
        anstream::println!(
            "{}",
            crate::style::field("Python calls", calls_summary(calls))
        );
    }
}

/// What the call recording will let the gate compare.
fn calls_summary(calls: &calls::CallRecording) -> String {
    if !calls.available || calls.recorded == 0 {
        return "none recorded; the gate cannot compare call behavior".to_owned();
    }
    let results = calls
        .validation
        .as_ref()
        .map_or(&[][..], |validation| validation.results.as_slice());
    let functions = results
        .iter()
        .map(|result| result.function.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let replayable = results.iter().filter(|result| result.passed).count();
    format!(
        "recorded {} to {} · {replayable} replay on this version and will be compared after the upgrade",
        crate::style::count(calls.recorded, "call"),
        crate::style::count(functions.len(), "function")
    )
}

fn detect_test_command(repo: &Path, files: &[TestFileSnapshot]) -> Result<String> {
    if files.is_empty() {
        bail!("no tests detected; pass --test-cmd to specify the test command");
    }
    let mut has_python = false;
    let mut has_unittest = false;
    let mut has_node = false;
    for file in files {
        match file.language.as_str() {
            "python" => {
                has_python = true;
                let path = repo.join(&file.path);
                let contents = fs::read_to_string(&path)
                    .with_context(|| format!("reading test file {}", path.display()))?;
                has_unittest |=
                    contents.contains("unittest.TestCase") || contents.contains("import unittest");
            }
            "javascript" | "typescript" => has_node = true,
            _ => {}
        }
    }
    if has_python {
        for python in [crate::python_runtime::SYSTEM_PYTHON, "python3", "python"] {
            if has_unittest && process::executable_on_path(python) {
                return Ok(unittest_command(repo, python));
            }
        }
        return Ok("pytest".to_owned());
    }
    if has_node && package_has_test_script(repo)? {
        return Ok("npm test".to_owned());
    }
    bail!("no test command detected; pass --test-cmd to specify the test command")
}

fn unittest_command(repo: &Path, python: &str) -> String {
    let start_directory = if repo.join("tests").is_dir() {
        "tests"
    } else {
        "."
    };
    format!("{python} -m unittest discover -s {start_directory}")
}

fn package_has_test_script(repo: &Path) -> Result<bool> {
    let path = repo.join("package.json");
    let contents =
        fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let manifest: serde_json::Value =
        serde_json::from_str(&contents).with_context(|| format!("parsing {}", path.display()))?;
    Ok(manifest
        .get("scripts")
        .and_then(|scripts| scripts.get("test"))
        .and_then(serde_json::Value::as_str)
        .is_some())
}

pub(crate) fn with_junit_output(command: &str, path: &Path) -> String {
    let is_pytest = command
        .split_whitespace()
        .any(|part| part == "pytest" || part.ends_with("/pytest") || part == "pytest.exe");
    if !is_pytest || command.contains("--junitxml") {
        return command.to_owned();
    }
    format!(
        "{command} --junitxml={}",
        process::shell_quote(&path.to_string_lossy())
    )
}

pub(crate) fn read_outcomes(path: &Path) -> Result<Vec<TestOutcome>> {
    match fs::read_to_string(path) {
        Ok(contents) => Ok(parse_junit(&contents)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error).with_context(|| format!("reading JUnit XML {}", path.display())),
    }
}

fn output_tail(output: &Output) -> Vec<String> {
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    combined
        .lines()
        .map(str::to_owned)
        .filter(|line| !line.is_empty())
        .rev()
        .take(40)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

#[cfg(test)]
mod tests;
