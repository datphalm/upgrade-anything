# Commands

[Documentation index](README.md) · [Workflow](how-it-works.md)

Run `upgrade-anything --help` or `upgrade-anything <command> --help` for CLI help.
`--version` prints the tool version. Each project command accepts `--repo <path>`,
defaulting to `.`. `setup` uses `--home` instead of `--repo`.

## up

```text
upgrade-anything up <package>@<version> [--repo <path>] [--offline]
                       [--agent <command>] [--rounds <n>]
                       [--agent-timeout <minutes>]
npx upgrade-anything up <package>@<version>
```

Run a complete upgrade for one detected package or runtime. `up` plans only the
selected subject, reuses a baseline recorded for the current `HEAD` or freezes
the detected test command, then runs each rung in order. It stops on the first
rung that is not verified. Later rung branches start at the previous verified
commit and include its repairs. All gates compare against the original frozen
baseline. A clean Git repository root is required; commit or stash
changes before starting. Files under `.upgrade/` are ignored by this check.

Install the current dependencies and test tools before starting. The CLI does
not install baseline prerequisites or authenticate your agent. Git needs a
configured name/email to commit a verified rung. Baselines record `source_head`
only when the checkout is clean before and after freeze at the same commit;
older, dirty, or different-HEAD baselines are replaced using the detected test
command. Run `freeze --test-cmd ...` first on a clean HEAD if detection needs an
override, or if you want CLI/HTTP/call recordings to be reused.

Package selectors may be qualified as `python:<name>` or `node:<name>` when the
same name is declared in both ecosystems. Runtime targets use `python@3.12` or
`node@22`. Targets may be major shorthands such as `django@5`, or exact stable
versions such as `express@5.1.0`. If the project is already at the requested
target, no rung is run. Ambiguous names receive Git-safe rung IDs such as
`node/shared@2`; selectors continue to use `node:shared`.

| Option | Meaning |
| --- | --- |
| `--repo <path>` | Project checkout; defaults to `.`. |
| `--offline` | Resolve versions from the local cache only. |
| `--agent <command>` | Repair command containing `{task}`, substituted with the generated task path. |
| `--rounds <n>` | Maximum repair rounds per rung; defaults to `3`. |
| `--agent-timeout <minutes>` | Stop each agent round after this duration; defaults to `30`. |

Without `--agent`, `up` chooses the first installed agent in this order:

| Agent | Command template | Check |
| --- | --- | --- |
| Claude Code | `env -u CLAUDECODE -u CLAUDE_CODE_ENTRYPOINT claude -p --permission-mode auto "$(cat {task})"` | Checked with Claude Code 2.1.319 (December 2, 2026): a real meow 9 to 10 repair ran the tests itself and verified. `auto` lets the agent run commands; if your plan lacks auto mode, pass `--agent` with `--permission-mode acceptEdits`, which allows edits only, so the agent cannot run the tests. |
| Codex | `codex exec --sandbox workspace-write "$(cat {task})"` | Checked with Codex CLI 0.171 on a free ChatGPT account: a real meow 9 to 10 repair ran the tests and verified. Codex 0.171 removed `--full-auto`. The Codex desktop app bundles the CLI but does not put `codex` on PATH; install the CLI or pass `--agent` with its path. If your Codex config names a model your plan cannot use, add `-m <model>` through `--agent`. |
| OpenCode | `opencode run --auto "$(cat {task})"` | Checked with `opencode run --help` (OpenCode 1.19.6, December 2, 2026). |

When none is installed, `up` evaluates each rung once and prints how to pass a
repair command. A non-verified result exits nonzero; inspect its report and use
`upgrade-anything go --resume --rung <id>` to continue a saved rung. The final
summary includes each verdict, baseline/current test counts, finding count,
branch, and `.upgrade/reports/<rung-id>.md` path. The npm wrapper accepts the
same CLI arguments; `npx` usage is available after that package is published.
Agent command checks above establish help syntax only; authenticated operation
of Claude Code/Codex remains unverified. OpenCode must also have a configured
default provider/model, or pass the desired `--model` through `--agent`.

Retrying `up` at the same HEAD reuses its baseline and resumes saved rungs,
including a fresh evaluation of previously verified rungs. `--rounds` is the
total repair budget per rung, including earlier attempts; increase it for more
repairs. A saved run from a different source commit is refused with instructions
to inspect the existing work and use a fresh clone. The original checkout is
never merged automatically. Unknown test counts appear as `?`.

```sh
upgrade-anything up django@5 --agent 'opencode run "$(cat {task})"' --rounds 2
```

`up` runs plan/freeze/go for you. Use the following commands directly when you
need to customize or inspect an individual step.

### Step-by-step sample

The included [newcomer sample](../examples/newcomer/) exercises Meow 9→10.
Install the CLI as in the README, and configure your OpenCode provider/login.
Replace the source checkout path and `<model-id>` below with your own values;
`opencode models` lists the available model IDs. Git author settings are local
to the new sample checkout.

```sh
set -e
CHECKOUT=/path/to/upgrade-anything
sample="$(mktemp -d)"
cp -R "$CHECKOUT/examples/newcomer/." "$sample/"
cd "$sample"
git init -b main
git config user.name Newcomer
git config user.email newcomer@example.invalid
git add .
git commit -m "Start sample"
npm ci
upgrade-anything plan --only meow --to meow@10.1.5
upgrade-anything freeze --test-cmd "npm test"
upgrade-anything go --rung meow@10 --agent 'opencode run --model <model-id> "Repair the upgrade, preserve tests, and run the frozen test command." --file {task}' --rounds 2
upgrade-anything gate --worktree .upgrade/worktrees/meow@10
upgrade-anything report --rung meow@10
```

Inspect the result before removing the sample. The earlier agent-based rehearsal,
including its setup stumbles, is in [the newcomer run record](newcomer-run.md).

## plan

```text
upgrade-anything plan [--repo <path>] [--only <a,b>] [--to <name@version>]
                      [--offline] [--json]
upgrade-anything plan [--repo <path>] --rung <id> --scan [--json]
```

Detect manifests, resolve stable version ladders and save
`.upgrade/plan.json`. Default output is a rung/from/to/release-notes table;
`--json` prints the saved plan with schema `upgrade-anything/plan@1`.

| Option | Meaning |
| --- | --- |
| `--only <a,b>` | Select comma-separated detected packages or runtimes. Unknown or empty selectors are errors. |
| `--to <name@version>` | Set one selected subject's target, for example `pydantic@2` or `react@19.0.0`. It does not exclude other subjects; combine with `--only` for that. |
| `--offline` | Use cached version catalogs only. Missing version data is an error. |
| `--rung <id> --scan` | Read the existing plan and scan uses of that rung's package against its installed target version. Both options are required together. |
| `--json` | Print structured plan or scan output with a `schema` field. |

Use `python:<name>` or `node:<name>` to disambiguate package selectors and
`runtime:python` or `runtime:node` for explicit runtime selectors. Copy rung IDs
from plan output; conflicting names receive qualified IDs. Targets must be stable
available releases, cannot downgrade the inferred starting version, and runtime
targets must be eligible Python 3/Node LTS releases. `--scan` cannot be combined
with `--only` or `--to` and does not rebuild the plan or install packages.

For a bare Python requirement such as `WTForms` (no version constraint), planning
uses its installed version from the repository's `.venv` when available. The
isolated interpreter reads package metadata without importing the package or
installing anything, including in offline mode. Missing environments/packages
retain the latest-release inference; constrained requirements and Node packages
retain manifest-based inference. An unreadable environment or an installed version
absent from the stable catalog fails explicitly and preserves any previous plan.

```sh
upgrade-anything plan --only pydantic --to pydantic@2
upgrade-anything plan --only runtime:python --to python@3.12
upgrade-anything plan --rung pydantic@2 --scan --json
```

## freeze

```text
upgrade-anything freeze [--repo <path>] [--test-cmd <command>]
                        [--cli <command>]... [--http <start-command>]
                        [--calls] [--force]
```

Save the baseline in `.upgrade/baseline/`. Install the old dependencies and test
tools first; `freeze` does not install them. It records the test command's exit
code even when tests fail.

Freeze also saves regular comparison files and hashes in `baseline/reference/`,
excluding environments, common generated directories, `.env` files and symlinks.
The reference has a 64 MiB total limit; an overflow fails before tests run.
New references use `baseline/reference/node_modules/` so Node runners do not
discover frozen test copies. Older direct-reference baselines remain readable;
use `freeze --force` on the original version to adopt the isolated layout.

| Option | Meaning |
| --- | --- |
| `--test-cmd <command>` | Run this shell command from the project directory. Without it, detect pytest, unittest discovery or `npm test` from the test inventory. Python detection takes precedence in mixed projects. |
| `--cli <command>` | Record a CLI target through rust-anything. Repeat for multiple targets. |
| `--http <start-command>` | Record one HTTP server target through rust-anything. |
| `--calls` | Instrument Python test processes and record eligible repository function inputs/returns. Node call recording is unsupported. |
| `--force` | Delete and replace an existing baseline. |

Pytest commands receive an automatic JUnit output argument unless they already
contain `--junitxml`. Prefer letting the tool choose that path so gate comparison
can locate the result. CLI/HTTP commands are parsed as program and arguments;
wrap pipelines or other shell syntax explicitly in `sh -c`.

Each CLI target records the exact supplied command as well as rust-anything's
discovered examples and semantic traps, so example arguments cannot replace the
requested invocation's coverage.

CLI cases run from the staged project view, so relative files and imports such as
`require(process.cwd() + '/index.js')` resolve against the original project during
freeze and the upgraded project during gate. This uses `sh` on PATH (Git Bash can
supply it on Windows). Arguments, stdout, stderr and non-zero exit statuses remain
part of the recording. For example, use
`sh -c 'printf "sample\\n" | node "$1"' oracle cli.js` for piped input to `cli.js`.
Inspect the recorded exit status and output before upgrading: error responses
are valid recordings too. The [type-is field case](../FIELD.md#m27-type-is-mime-lookup-and-cli-working-directory)
records six library clients and preserves the invalid earlier sandbox recordings;
[the M30 field case](../FIELD.md#m30-real-cli-behavior) records arguments, stdin,
help and version output from a real CLI. Existing cwd-dependent baselines need a
new freeze on the original version to adopt the corrected context.

```sh
upgrade-anything freeze --test-cmd "python -m pytest" --calls
upgrade-anything freeze --test-cmd "npm test" --cli "node cli.js --help"
upgrade-anything freeze --test-cmd "python -m pytest" --http "python server.py"
```

Choose one baseline command that runs the intended complete suite. Use relative
interpreter paths such as `.venv/bin/python -m pytest` on Unix, or `python` with
the appropriate environment active; absolute paths into the original project's
venv would keep referring to that venv from the upgrade worktree.

## go

```text
upgrade-anything go [--repo <path>] (--rung <id> | --next)
                    [--agent <command>] [--rounds <n>] [--agent-timeout <minutes>]
upgrade-anything go [--repo <path>] --resume [--rung <id>]
                    [--agent <command>] [--rounds <n>] [--agent-timeout <minutes>]
```

Requires a saved plan, frozen baseline and committed Git source. Creates an
isolated branch/worktree, bumps the selected version, installs dependencies and
runs the gate. Only verified changes are automatically committed.

| Option | Meaning |
| --- | --- |
| `--rung <id>` | Select a rung from the plan. |
| `--next` | Select the first unstarted rung with no saved run or existing upgrade branch. It does not retry failed rungs. |
| `--agent <command>` | Run your repair command in the worktree, substituting `{task}` with the generated TASK.md path. Without an agent, evaluate once. |
| `--rounds <n>` | Total repair budget, default `3`; `0` only evaluates. The initial evaluation is not a repair round. |
| `--agent-timeout <minutes>` | Stop an agent round after this long, default `30`. A round that times out or exits non-zero is still gated, and every round's output is saved to `.upgrade/runs/<rung>-round-<n>.log`. |
| `--resume` | Continue an interrupted or failed saved run. With no `--rung`, select the first non-verified saved run in plan order. Incompatible with `--next`. |

A fresh run requires exactly one of `--rung` and `--next`. An existing saved run
requires `--resume`; verified runs cannot resume. The round budget persists
across resumes, so increase `--rounds` beyond the number already consumed when
allowing more repairs. Supply the agent command again when resuming with repairs.
Git must have an author identity available to create the verified commit.
pnpm installs explicitly allow updating the lockfile after the version bump,
including when CI would otherwise enable frozen-lockfile mode.

```sh
upgrade-anything go --rung pydantic@2 --agent '<agent command> {task}' --rounds 3
upgrade-anything go --resume --rung pydantic@2 --agent '<agent command> {task}' --rounds 5
```

## gate

```text
upgrade-anything gate [--repo <baseline-project>] [--worktree <upgraded-project>]
                      [--json]
```

Read the baseline from `--repo` and run the frozen tests, optional behavior replay
and anti-cheat checks on `--worktree`. The target defaults to `--repo`. Relative
paths are resolved from the invoking directory. The target must already have its
dependencies installed; standalone `gate` does not install or repair anything.

Source/config comparisons use the frozen reference, so changes in the original
checkout cannot erase the comparison point. Missing or modified reference files
and older baselines without a reference yield `unverified`. Selected-rung integrity is inferred
from managed run records, an upgrade branch, or a sole planned rung for a separate
target. A baseline-only gate without an inferred rung has no selected version to
validate; an ambiguous separate target is `unverified`.

Default output is human-readable. `--json` prints schema
`upgrade-anything/gate@1`, including component statuses, findings, excerpts and
advisory results. Only `verified` exits 0; every other verdict exits 1. A fresh
standalone result does not change saved `go` status or report history.

```sh
upgrade-anything gate --repo . --worktree .upgrade/worktrees/pydantic@2 --json
```

## status

```text
upgrade-anything status [--repo <path>] [--json]
```

Read the plan and saved rung state: `pending`, `in-progress`, `verified`, or
`failed:<verdict>`, with branches and worktrees. `--json` includes schema
`upgrade-anything/status@1`. This command does not rerun checks.

## report

```text
upgrade-anything report [--repo <path>] [--rung <id>]
                        [--format md|html] [--pr-body]
```

Render saved results to stdout: plan, state, agent rounds, baseline/upgraded test
results, oracle/call drift, anti-cheat excerpts and verdict. Without `--rung`, the
output contains a section per planned rung. Without a saved run, a rung has no
gate history to present.

`--format` defaults to `md`; `html` produces a self-contained document.
`--pr-body` prints Markdown suitable for a pull request and requires Markdown
format. It does not create a pull request. Successful rendering exits 0 even if
the recorded verdict is not verified; use `gate` for a pass/fail check.

```sh
upgrade-anything report --rung pydantic@2 --pr-body
upgrade-anything report --rung pydantic@2 --format html > upgrade-report.html
```

The redirect is performed by your shell. The CLI does not save a report file
unless you redirect its stdout.

## clean

```text
upgrade-anything clean [--repo <path>] (--rung <id> | --all)
```

Require exactly one selection. Remove managed worktrees, saving changes for
unfinished runs in checkpoints first. Branches, saved progress, baseline and
cache remain. `clean` does not reset a rung to pending or grant more agent rounds.
Use `go --resume` to restore an unfinished run.

## setup

```text
upgrade-anything setup [--agents claude,codex,opencode] [--home <path>] [--dry-run]
```

Install the bundled workflow skill for the selected agents. All three are
selected by default; `--home` defaults to HOME. `--dry-run` prints sorted unique
destination paths without writing. A normal run creates directories and replaces
the skill file at each destination.

| Agent | Path below the selected home |
| --- | --- |
| `claude` | `.claude/skills/upgrade-anything/SKILL.md` |
| `codex` | `.codex/skills/upgrade-anything/SKILL.md` |
| `opencode` | `.config/opencode/skills/upgrade-anything/SKILL.md` |

```sh
upgrade-anything setup --agents codex,opencode --home ./agent-home --dry-run
```

The skill now starts targeted upgrades with `up <package>@<version> --rounds 0`
and keeps repairs in the supplied worktree. See [agent integrations](integrations.md)
for current Codex skill discovery paths, the Claude Code `/upgrade` plugin, and
exact client setup steps.

## mcp

```text
upgrade-anything mcp [--repo <original-project>]
```

Serve `plan`, `freeze`, `gate` and `status` as MCP tools over newline-delimited
JSON-RPC 2.0 stdio. Every tool uses this fixed original repository; relative
`gate.worktree` paths resolve from it. Reports retain the existing JSON schemas,
and non-verified gates and failed baseline tests have `isError: true`.
The server never orchestrates an agent or creates/commits an upgrade worktree.
Freeze and gate execute project commands. Close stdin to exit. See the
[integration guide](integrations.md#optional-mcp-server) for initialization,
protocol limits, tool arguments and configuration for all three clients.

## demo

```text
upgrade-anything demo [--keep]
```

Run an offline example of the main use case in a temporary directory. It creates a
small Python blog project that depends on `tinyslug` 1.0.0, builds two local wheels
for `tinyslug` (2.0.0 drops Unicode transliteration), records the tests with
`freeze --calls`, and runs `up tinyslug@2 --offline --rounds 0`. All three tests
pass on 2.0.0, and the gate reports `regression` with the three recorded calls whose
URLs changed. The command exits 0 when the demo behaves as described.

It needs Git and Python 3.9+ with `venv` and `pip` (`python3` on Unix, `python` on
Windows); nothing is downloaded. The project is deleted afterwards; `--keep` leaves
it in place and prints its path, so you can open `.upgrade/reports/tinyslug@2.md`
or rerun `gate` there. No agent runs.

## Exit codes and locking

Operational errors exit 1; malformed CLI arguments exit 2. Successful `plan`,
`freeze`, `status`, `report`, `clean` and `setup` commands exit 0. That signals the
command completed, not that an upgrade passed. Only `up`, `go` and `gate` use the
[gate verdict](verdicts.md) to decide upgrade success. JSON is supported by
`plan` (including scan), `gate` and `status`; other commands do not have `--json`.

`plan`, `freeze`, `go`, `gate` and `clean` acquire `.upgrade/lock` and reject
concurrent state operations. External commands have a 30-minute deadline;
missing tools and incomplete required checks are reported explicitly.
MCP acquires the same lock per mutating tool call and reports individual call
failures through JSON-RPC/MCP results. A normal MCP EOF exits 0 regardless of
earlier tool verdicts; startup/transport errors exit 1.
