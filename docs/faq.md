# FAQ

[Documentation index](README.md) · [Commands](commands.md) · [Limitations](limitations.md)

## What do I need to install?

Build the CLI from this repository with `cargo build --locked --release`.
Use `target/release/upgrade-anything` by its full path or put it on PATH. Project
operations require Git, a shell (`sh`), the project runtime, and the matching
package manager. Install baseline test tools yourself. Python runtime upgrades
require `uv`; Python package upgrades can fall back to venv/pip. The CLI links
the pinned rust-anything library, so its adapter needs no separate
`rust-anything` installation. `redhanded` is optional and advisory.

## Does the tool call a model or require a particular agent?

No model API is called by the toolkit. `go --agent '<agent command> {task}'`
launches the command you provide, in the upgrade worktree. That command may need
its own agent installation, authentication and network access. Without `--agent`,
`go` installs and evaluates the upgrade once. You can repair its worktree manually
and run `go --resume --rung <id>` to reevaluate it.

## Will an upgrade change or merge my original checkout?

The upgrade's source edits happen in `.upgrade/worktrees/<id>` on a separate
branch. Verified work is committed there and never merged automatically. The
baseline and state are written under the selected project's `.upgrade/`.
Commands you or your agent run retain normal filesystem permissions; worktrees
are not a security sandbox. Start with committed, matching baseline source so
the worktree created from HEAD represents what you froze.

## How should I install the baseline's Python test dependencies?

Use the project's documented environment and matching Python version. For a
project that declares a `test` extra, a Unix example is:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -e '.[test]'
upgrade-anything freeze --test-cmd ".venv/bin/python -m pytest"
```

The extra must actually exist. Keep optional dependencies and test tools in a
reproducible requirements/manifests setup for the upgrade too: `go` does not
automatically install arbitrary extras. A relative `.venv/bin/python` path refers
to each checkout's own venv; an absolute path into the baseline venv would not.
If old/new runs collect different tests, check runtime and optional dependency
parity before interpreting the result.

## Why does plan show an unexpected starting version or no upgrades?

It normally infers versions from manifests and stable release catalogs. A bare
Python dependency such as `WTForms` uses its installed metadata from the project's
`.venv` when available. Other broad constraints can start in a different group;
unbounded requirements without local evidence start at their latest satisfying
release. Inspect the manifest and plan's `starting_versions`. `--to` cannot
downgrade a starting version. Use `--only` to narrow subjects and an accurate
committed starting constraint when establishing a baseline.

## Can I run everything offline?

Planning can use `plan --offline` after online planning has cached the selected
catalogs. Missing catalogs produce errors. Package installation, runtime provisioning, agents and project tests
have their own artifact/network needs. `./demo/run.sh` from the tool checkout is
an entirely offline example with local packages and scripted agents.

## Why is the usage scan unresolved?

`plan --rung <id> --scan` does not install the target. It uses the managed
worktree if present and otherwise the source project. Install the exact rung
version in that environment, or inspect the scan included in an attempted
`go` run after installation. Wildcard imports, dynamic access, parse failures or
missing declarations can still be unresolved. Read the coverage counts and
errors alongside at-risk locations.

## Freeze succeeded, so why does gate fail?

Freeze success means the baseline was recorded, even if its tests failed.
Check the recorded test exit code and install all runners/dependencies. Gate
requires an actual passing comparison; unchanged failures remain
`pre-existing-failure`, and missing required checks become `unverified`.
Behavior drift and anti-cheat findings can also block an otherwise passing suite.

## All tests pass. Why is the result needs-review or cheated?

The gate also checks whether tests were weakened or the upgrade was bypassed.
Expected-value edits and uncorroborated test API migrations yield `needs-review`.
Test deletion, skips, test config changes or recognized dependency bypasses are
hard findings. See [every rule with an example](anti-cheat.md). Consistent API
renames can be informational when the source/notes support them and assertions
stay intact. There is no CLI approval switch; preserve the evidence and complete
human review through your normal process.

## How do I continue an interrupted or failed run?

```sh
upgrade-anything status
upgrade-anything go --resume --rung pydantic@2 --agent '<agent command> {task}' --rounds 5
```

Use your saved rung ID. `--rounds 5` means at most five repairs in total, including
completed rounds from earlier attempts. Re-supply the agent command when more
repairs are wanted. `--next` selects a new unstarted rung and does not resume a
failed one. `clean --rung <id>` can remove a managed worktree while retaining its
checkpoint/branch for a later resume; it does not reset the round budget.

## Is .upgrade/lock a stale lock that I should delete?

The lock uses an operating-system file lock. Its file can remain after a command
exits without blocking future commands. If a command says another process owns
the lock, let that operation finish or stop it deliberately before retrying.
Deleting the lock file is not the normal recovery procedure.

## Why do status/report disagree with a new standalone gate?

Status and report read saved `go` evaluations. Standalone `gate` runs fresh checks
and prints a result but does not update the saved run. To refresh saved history
for an unfinished run, reevaluate through `go --resume`. A verified saved run
cannot resume; use a fresh gate to assess any later manual edits and retain its
output separately. `report` needs a plan and can describe pending rungs even
before they have gate history.

## How do I share results or gate dependency-bot PRs?

Use `report --rung <id> --pr-body` for saved Markdown or `--format html` for a
self-contained document; redirect stdout to save it. Neither form opens a PR.
For a fresh comparison, share `gate --json` output as well. The root composite
GitHub Action handles Dependabot/Renovate PRs with separate base/head installs
and a job summary; see the [workflow example](github-action.md).
Its grouped-PR comparison does not run repair agents or select a rung for
version/bypass checks. Hosted Action execution remains unverified locally.

## What does verified actually guarantee?

The configured tests and recordings completed without a detected regression or
blocking anti-cheat finding. Identified runtime rungs also require the matching
interpreter. Coverage is limited to the recorded behavior and recognized checks.
Review component errors, coverage and the diff before integration. The
[verdict guide](verdicts.md), [limitations](limitations.md) and
[field log](../FIELD.md) define the practical scope.
