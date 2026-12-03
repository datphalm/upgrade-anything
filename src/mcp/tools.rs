//! Run one MCP tool call against the repository and return its result as MCP content.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::gate::Verdict;
use crate::state::lock::StateLock;
use crate::{freeze, gate, oracle, plan, process, status};

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct PlanArguments {
    only: Option<String>,
    to: Option<String>,
    offline: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct FreezeArguments {
    test_cmd: Option<String>,
    cli: Vec<String>,
    http: Option<String>,
    force: bool,
    calls: bool,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct GateArguments {
    worktree: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatusArguments {}

pub(super) fn call(repo: &Path, name: &str, arguments: Value, structured: bool) -> Value {
    let (report, failed) = match execute(repo, name, arguments) {
        Ok(result) => result,
        Err(error) => (
            json!({"schema":"upgrade-anything/mcp-error@1","error":format!("{error:#}")}),
            true,
        ),
    };
    let mut result = json!({
        "content":[{"type":"text","text":report.to_string()}],
        "isError":failed
    });
    if structured {
        result["structuredContent"] = report;
    }
    result
}

fn execute(repo: &Path, name: &str, arguments: Value) -> Result<(Value, bool)> {
    anyhow::ensure!(arguments.is_object(), "tool arguments must be an object");
    match name {
        "plan" => create_plan(
            repo,
            serde_json::from_value(arguments).context("invalid plan arguments")?,
        ),
        "freeze" => record_baseline(
            repo,
            serde_json::from_value(arguments).context("invalid freeze arguments")?,
        ),
        "gate" => evaluate_gate(
            repo,
            serde_json::from_value(arguments).context("invalid gate arguments")?,
        ),
        "status" => {
            let _: StatusArguments =
                serde_json::from_value(arguments).context("invalid status arguments")?;
            Ok((serde_json::to_value(status::report(repo)?)?, false))
        }
        _ => bail!("unknown MCP tool"),
    }
}

fn create_plan(repo: &Path, args: PlanArguments) -> Result<(Value, bool)> {
    let _lock = StateLock::acquire(repo)?;
    let report = plan::create(repo, args.only.as_deref(), args.to.as_deref(), args.offline)?;
    Ok((serde_json::to_value(report)?, false))
}

fn record_baseline(repo: &Path, args: FreezeArguments) -> Result<(Value, bool)> {
    let _lock = StateLock::acquire(repo)?;
    let report = freeze::record(
        repo,
        args.test_cmd.as_deref(),
        &args.cli,
        args.http.as_deref(),
        args.force,
        args.calls,
        &oracle::RustAnything,
    )?;
    let failed = report.test.exit_code != Some(0);
    Ok((serde_json::to_value(report)?, failed))
}

fn evaluate_gate(repo: &Path, args: GateArguments) -> Result<(Value, bool)> {
    let _lock = StateLock::acquire(repo)?;
    let worktree = args.worktree.map(|path| repo.join(path));
    let report = gate::evaluate(
        repo,
        worktree.as_deref(),
        &oracle::RustAnything,
        None,
        &process::Cancellation::default(),
    )?;
    let failed = report.verdict != Verdict::Verified;
    Ok((serde_json::to_value(report)?, failed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutating_tools_respect_the_cli_lock_without_running_project_commands() {
        let directory = tempfile::tempdir().unwrap();
        let _lock = StateLock::acquire(directory.path()).unwrap();
        for name in ["plan", "freeze", "gate"] {
            let response = call(directory.path(), name, json!({}), true);
            assert_eq!(response["isError"], true);
            assert!(
                response["structuredContent"]["error"]
                    .as_str()
                    .unwrap()
                    .contains("another upgrade-anything command is running"),
                "{response}"
            );
        }
        assert!(!directory.path().join(".upgrade/plan.json").exists());
        assert!(!directory.path().join(".upgrade/baseline").exists());
    }
}
