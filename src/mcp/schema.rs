//! The MCP tool definitions and their input schemas.

use serde_json::{Value, json};

pub(super) fn contains(name: &str) -> bool {
    matches!(name, "freeze" | "gate" | "plan" | "status")
}

pub(super) fn definitions() -> Vec<Value> {
    vec![
        tool(
            "freeze",
            "Record the original tests and optional behavior. Runs project commands; force replaces the frozen baseline.",
            json!({
                "test_cmd":{"type":"string","description":"Override the detected test shell command."},
                "cli":{"type":"array","items":{"type":"string"},"description":"CLI behavior commands to record."},
                "http":{"type":"string","description":"HTTP server start command to record."},
                "calls":{"type":"boolean","default":false},
                "force":{"type":"boolean","default":false}
            }),
            false,
        ),
        tool(
            "gate",
            "Run frozen tests, behavior replay and anti-cheat checks. Only verified is success. Runs project commands.",
            json!({
                "worktree":{"type":"string","description":"Upgraded directory; relative to the server's original repo. Defaults to that repo."}
            }),
            false,
        ),
        tool(
            "plan",
            "Build and save version ladders for the original repo; may read public registries unless offline.",
            json!({
                "only":{"type":"string","description":"Comma-separated detected packages or runtimes."},
                "to":{"type":"string","description":"Target package@version; use only to exclude other subjects."},
                "offline":{"type":"boolean","default":false}
            }),
            false,
        ),
        tool(
            "status",
            "Read the saved plan, rung states, branches and worktrees. Does not rerun validation.",
            json!({}),
            true,
        ),
    ]
}

fn tool(name: &str, description: &str, properties: Value, read_only: bool) -> Value {
    json!({
        "name":name,
        "description":description,
        "inputSchema":{"type":"object","properties":properties,"additionalProperties":false},
        "annotations":{"readOnlyHint":read_only}
    })
}
