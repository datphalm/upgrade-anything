# Agent integrations

[Documentation index](README.md) · [Commands](commands.md)

Install the CLI from this source checkout as in [the quick start](../README.md#quick-start).
Nothing is published yet. Install the target project's original dependencies and
test tools, configure a local Git author identity, and start from a clean commit.

## Shared skill for Claude Code, Codex and OpenCode

```sh
upgrade-anything setup --agents claude,codex,opencode --dry-run
upgrade-anything setup --agents claude,codex,opencode
```

`setup` writes the same self-contained SKILL.md under your home:

| Agent | Installed path |
| --- | --- |
| Claude Code | `.claude/skills/upgrade-anything/SKILL.md` |
| Codex (existing setup path) | `.codex/skills/upgrade-anything/SKILL.md` |
| OpenCode | `.config/opencode/skills/upgrade-anything/SKILL.md` |

Select just the agents you use. `--home <directory>` changes the installation
root (default `HOME`, or `USERPROFILE` on Windows). Rerunning setup replaces this
skill's file. Restart your client after installation. Codex CLI 0.171 discovers
`~/.codex/skills/`; current Codex documentation also names `~/.agents/skills/`.
If your Codex does not list the skill, install the same file there:

```sh
mkdir -p ~/.agents/skills/upgrade-anything
cp ~/.codex/skills/upgrade-anything/SKILL.md ~/.agents/skills/upgrade-anything/SKILL.md
```

In a new session in the project, ask “Use the upgrade-anything skill to upgrade
django to 5.” In Codex CLI you can explicitly mention `$upgrade-anything`;
Claude Code exposes the shared skill as `/upgrade-anything`. OpenCode can load
the `upgrade-anything` skill by its ID. See the short
[Codex](../integrations/codex/README.md) and
[OpenCode](../integrations/opencode/README.md) instructions.

The skill runs `upgrade-anything up <package>@<version> --rounds 0` so the current
agent performs repairs without starting another agent. It reads the summary and
report, runs `upgrade-anything status --json` to obtain the failing rung's exact
`worktree` path, and repairs only there. Zero repair rounds do not generate a
TASK.md: the plan/report contain the rung and failing checks; read an existing
task too when supplied. Run the frozen tests there. From the original root:

```sh
upgrade-anything gate --worktree <reported-worktree> --json
upgrade-anything go --resume --rung <id>
```

Run the second command only after a `verified` gate; it rechecks and commits.
Repeat `up <package>@<version> --rounds 0` to continue remaining rungs. Only
`verified` is success. Explain unresolved verdicts for human review; preserve the
baseline, tests, expected behavior and rung version. Never merge automatically.

An agent receiving an existing `TASK.md` is already repairing a rung. It works
only in the supplied worktree and returns its test results to the caller. It
must not call `up` or start a nested `go`/agent. The caller gates and commits.

## Claude Code `/upgrade` plugin

The source plugin lives in `integrations/claude-code/`, and the repository root is a
plugin marketplace. Install it once (Claude Code 2.1.275 or later):

```
/plugin install upgrade-anything --marketplace datphalm/upgrade-anything
```

Or load a local clone for one session from the project you want to upgrade:

```sh
claude --plugin-dir /absolute/path/to/upgrade-anything/integrations/claude-code
```

Then enter `/upgrade-anything:upgrade express@5`. Claude Code namespaces plugin
skills as `/plugin-name:skill-name`. To install the exact unprefixed `/upgrade`
command instead, copy the plugin skill into your project (use one form):

```sh
mkdir -p .claude/skills/upgrade
cp /absolute/path/to/upgrade-anything/integrations/claude-code/skills/upgrade/SKILL.md .claude/skills/upgrade/SKILL.md
```

Restart Claude Code, then enter `/upgrade express@5`. Both forms take one
package@version target and follow the workflow above. The plugin uses
`skills/upgrade/SKILL.md` with `disable-model-invocation: true`; only the manifest
lives in `.claude-plugin/`. It contains no hooks or automatic shell execution.
Validate it with:

```sh
claude plugin validate /absolute/path/to/upgrade-anything/integrations/claude-code
```

Checked on December 2, 2026 with Claude Code 2.1.319 on Windows: `claude plugin
validate` passed, and `claude -p --plugin-dir ... "/upgrade-anything:upgrade meow@10"`
ran `up --rounds 0`, repaired the regression in the reported worktree, gated it
`verified` and committed the rung in under a minute.

Checked the same day with Codex CLI 0.171 on Windows (free ChatGPT account):
after `setup --agents codex`, `codex exec --approve-for-me -c
sandbox_workspace_write.network_access=true "Use the upgrade-anything skill to
upgrade meow to 10."` loaded the skill, repaired in the reported worktree, gated
`verified` and committed. Codex's default `workspace-write` sandbox blocks the
network and makes `.git` read-only, so `up` cannot create its branch there; the
skill tells the agent to request approval to rerun outside the sandbox. In an
interactive Codex session, approve that request.
Offline tests verify the plugin layout and installed skill's workflow.

## Optional MCP server

```sh
upgrade-anything mcp --repo /absolute/path/to/original-project
```

The client starts this command as a subprocess. Every tool uses the fixed
original repository passed at startup. There is no per-call `repo` override.
Relative `gate.worktree` paths resolve from that original repository; absolute
paths work too. The tools reuse the CLI operations, reports and mutation lock.
They never orchestrate an agent, install upgrades, create worktrees or commit.
Use `up ... --rounds 0` from the agent's shell for orchestration.

| Tool | Optional arguments (JSON property names) | Existing report schema |
| --- | --- | --- |
| `plan` | `only`: comma-separated string; `to`: package@version string; `offline`: boolean, default false | `upgrade-anything/plan@1` |
| `freeze` | `test_cmd`: shell command string; `cli`: array of command strings; `http`: server command string; `calls`: boolean; `force`: boolean (both default false) | `upgrade-anything/baseline@1` |
| `gate` | `worktree`: string, defaults to original repository | `upgrade-anything/gate@1` |
| `status` | none | `upgrade-anything/status@1` |

Pass `{}` for defaults. Unknown arguments and incorrect types are rejected.
Plan can access package registries; set `offline: true` for cache-only operation.
Plans and baselines are also saved at the normal `.upgrade/` paths. Scanning,
`up`, `go`, `clean`, `setup` and report rendering remain CLI-only. Freeze and
gate execute project commands with the caller's normal permissions: connect only
to a project you intend to run. Existing baselines require explicit `force: true`
to replace, just as CLI freeze requires `--force`.

Results contain the existing report as JSON in `content[0].text`, and as
`structuredContent` when the negotiated revision supports it. A non-verified
gate or failed baseline test run has `isError: true` while retaining its report.
An operation/argument failure has `isError: true`, schema
`upgrade-anything/mcp-error@1`, and an `error` message; it never invents a
successful report. Malformed requests and unknown methods/tools get JSON-RPC
errors. Notifications receive no response and cannot invoke tools.

The dependency-free, hand-written server uses newline-delimited UTF-8 JSON-RPC
2.0 over stdio. It supports classic initialization and negotiates `2025-11-25`,
`2025-06-18`, `2025-03-26` or `2024-11-05`. An unsupported requested revision
gets `2025-11-25`; the client decides whether it can continue. Send `initialize`,
then `notifications/initialized`, before tools. Methods are `ping`, `tools/list`
(one complete page) and `tools/call`. Older revisions receive text-only results.
Revisions before June 2025 also accept JSON-RPC batches; modern sessions reject
batches without executing them. Notification-only legacy batches get no reply.
Stdout is reserved for protocol messages; diagnostics use stderr. Close stdin
to stop. Requests run serially. HTTP, sampling, tasks, progress and cancellation
notifications are not implemented; existing process timeouts apply. Terminate
the server if a session is stuck. Input messages are capped at 1 MiB; malformed
or oversized messages yield an error without preventing subsequent requests.

### Claude Code MCP setup

From the original project, merge this into `.mcp.json`:

```json
{
  "mcpServers": {
    "upgrade-anything": {
      "type": "stdio",
      "command": "/absolute/path/to/upgrade-anything",
      "args": ["mcp", "--repo", "/absolute/path/to/original-project"]
    }
  }
}
```

Use the executable's path, with the home directory expanded. Start Claude Code
in the project and approve the local server through its normal MCP setup;
`/mcp` shows connection state. This is separate from the optional command plugin.

### Codex MCP setup

Merge this into the project's trusted `.codex/config.toml`, or your personal
`~/.codex/config.toml` for that fixed project:

```toml
[mcp_servers.upgrade-anything]
command = "/absolute/path/to/upgrade-anything"
args = ["mcp", "--repo", "/absolute/path/to/original-project"]
tool_timeout_sec = 3600
```

Restart Codex and use `/mcp` to inspect the connection. Increase the client tool
timeout if your tests take longer. Use a separate entry for each fixed project.

### OpenCode MCP setup

OpenCode 1.x (the build environment has 1.19.6) uses names directly under `mcp`.
Merge this into the target project's `opencode.json`:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "upgrade-anything": {
      "type": "local",
      "command": ["/absolute/path/to/upgrade-anything", "mcp", "--repo", "/absolute/path/to/original-project"],
      "enabled": true,
      "timeout": 3600000
    }
  }
}
```

The current online OpenCode 2.x docs use `mcp.servers` and a timeout object.
For that version, use:

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "servers": {
      "upgrade-anything": {
        "type": "local",
        "command": ["/absolute/path/to/upgrade-anything", "mcp", "--repo", "/absolute/path/to/original-project"],
        "protocol": "legacy",
        "timeout": {"execution": 3600000}
      }
    }
  }
}
```

`protocol: legacy` selects the classic initialization this server implements.
OpenCode 2.x is absent here, so that connection remains unverified. Restart
OpenCode and run `opencode mcp list` from the target project to check its state.
Preserve other configuration entries when merging.

Local check on December 2, 2026: OpenCode 1.19.6's `opencode --pure mcp list`
reported `upgrade-anything connected` with the 1.x configuration above, using
the debug binary and an isolated repository-local HOME/XDG config/data/cache.
Model fetching, auto-update and default plugins were disabled for the check.
This verifies the real client's handshake connection; tool execution is
covered by the offline fixtures, not an authenticated model session.

## Offline checks and documentation sources

```sh
cargo test -q --test mcp --test setup --test integrations
```

Recorded requests live in `tests/fixtures/mcp/`. Tests compare reports with
CLI/saved JSON and cover failure verdicts, protocol negotiation/errors,
notifications, stdout framing, locks, message bounds and skill/plugin packaging.
They use local fixtures without network access.

Official references checked with webfetch on December 2, 2026:

- https://code.claude.com/docs/en/plugins-reference
- https://code.claude.com/docs/en/plugins/create.md
- https://code.claude.com/docs/en/skills.md
- https://developers.openai.com/codex/skills.md
- https://developers.openai.com/codex/mcp.md
- https://opencode.ai/docs/skills/
- https://opencode.ai/docs/mcp-servers/
- https://modelcontextprotocol.io/specification/2025-11-25/basic/transports
- https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle
- https://modelcontextprotocol.io/specification/2025-11-25/server/tools
- https://modelcontextprotocol.io/specification/2025-03-26/basic
