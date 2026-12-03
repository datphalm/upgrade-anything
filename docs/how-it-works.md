# How it works

[Documentation index](README.md) · [Commands](commands.md) · [Verdicts](verdicts.md)

## Plan a ladder

`plan` detects the supported manifests in the selected project directory and
resolves stable versions through PyPI, the npm registry and runtime release
sources. It caches version data under `.upgrade/cache/` and writes
`.upgrade/plan.json` with schema `upgrade-anything/plan@1`.

Package ladders select the latest eligible minor/patch in each major up to the
target. Python runtime ladders use Python 3 minor releases; Node runtime ladders
use LTS majors. Rung IDs such as `pydantic@2`, `python@3.12` and `react@19` identify
steps; each rung also contains exact `from` and `to` versions. Runtimes come
first, then packages with fewer dependents among the selected packages.

Starting versions come from manifest constraints and available releases, without
reading exact lockfile resolutions. For Python packages, the version installed in
the repository's `.venv` is the starting point when the manifest allows it (a bare
requirement, or a range such as `>=4.9,<5`); that is the version the baseline tests
ran against. Without that local evidence, a range without a lower bound starts at its
latest match. A constraint with a lower bound uses the latest satisfying version
in its lowest allowed group. Inspect the plan, especially for broad constraints.
Duplicate declarations are intersected, and unsupported or incompatible
constraints produce errors.

Each rung keeps the release-notes link from the registry metadata; the agent task
points to it. `plan --offline` reads the cache only and needs previously cached
version catalogs.

`plan --rung <id> --scan` reads the existing plan and locates symbol uses in the
managed worktree when one exists, otherwise in the original project. Python uses
AST analysis and target-version introspection; Node examines imports, declarations
and exports. The exact target must be installed for resolved checks. The scan
lists at-risk locations and resolved/unresolved coverage; it never installs the
target by itself.

## Freeze the old behavior

Install the project's baseline runtime, dependencies and test tools before
`freeze`. Keep the source checkout unchanged from the Git commit that `go` will
use. Freeze records:

- The chosen test command, exit code and last 40 nonempty output lines.
- Per-test outcomes when available through pytest JUnit XML.
- A sorted test-file inventory with SHA-256 hashes and static test/assertion
  counts.
- A bounded copy of regular project files and their hashes for later source and
  configuration comparisons, independent of edits to the original checkout.
- Optional CLI/HTTP recordings from `--cli` and `--http`.
- Optional Python call recordings from `--calls`.

Artifacts live in `.upgrade/baseline/`, starting with `baseline.json` (schema
`upgrade-anything/baseline@1`). A completed `freeze` can record failing tests;
its own successful exit means that the recording was saved. Inspect the
baseline's test exit code. Replacing a baseline requires `--force` and removes
the previous baseline, so do that only when establishing an accepted new starting
point.

CLI/HTTP recording and replay use the pinned `rust-anything` 5.0.2 library. Oracle
artifacts are staged under `.upgrade/`; replay runs the upgraded program against
the original cases. No separate `rust-anything` executable is required by this
adapter.

For Python, `--calls` adds a `sitecustomize` profiler to the test environment. It
records eligible public repository functions with bounded JSON-safe arguments
and return values. Calls with sensitive-named arguments or sensitive keys in
input containers are omitted; sensitive result fields are filtered. The log is
limited to 5 MiB, with a 64 KiB per-record limit and at most 50 distinct calls
per function. On Python 3.12+ the recorder uses `sys.monitoring` and switches off
every code object outside the repository after its first call. Requested
recording that fails to initialize makes call coverage `unverified` at the gate;
a truncated recording is reported as a coverage gap.
Freeze also replays the calls on the original version and saves that validation,
setting up Django first when the tests ran with `DJANGO_SETTINGS_MODULE`.
Calls that already fail to reproduce there are coverage gaps and are not
compared; coverage is `unverified` only when no call can be compared. A changed
return or new exception in an originally replayable call remains a regression.
When calls change in a worktree, the gate replays them once more with the
original code and environment, run from inside the worktree. A function whose
original code gives a different result for any call, in that control or in the
freeze validation, depends on the checkout (Git state, paths), the clock or
randomness rather than the upgrade; all its calls are reported as coverage gaps
instead of drift.
See [recording limits](limitations.md#behavior-recording).

## Run one rung

`go --rung <id>` or `go --next` reads the saved plan and creates a Git worktree
from the original repository's HEAD:

- Directory: `.upgrade/worktrees/<rung-id>/`.
- Branch: `upgrade-anything/<rung-id>`.

It changes the selected version declaration, installs dependencies, and evaluates
tests, recorded behavior and the anti-cheat rules. Python package upgrades use
`uv` when present or venv/pip otherwise. Python runtime upgrades require `uv` and
provision the exact planned interpreter under `.upgrade/python/`. Node installs
with the package manager identified by the lockfile, or npm when no lockfile is
present. Node runtime rungs require an already installed target Node version and
verify it before installation, tests and replay.

If the gate is not verified and an agent command was supplied, `go` writes
`TASK.md` in the worktree. It includes the rung, frozen test command, install/test
failures, drift, usage scan, release-notes link, anti-cheat rules, and any
user-authored `.upgrade/RULES.md`. `{task}` in the agent command is replaced with
the task path. The agent runs in the worktree; dependencies are reinstalled and
the gate repeats after each completed repair round.

The default total budget is three repair rounds, excluding the initial
evaluation. A verified result is committed on the upgrade branch. Other results
are left for repair or review. The tool never merges the branch. Worktrees start
from HEAD rather than automatically stacking previously verified upgrade
branches. Accept changes deliberately and establish a matching plan/baseline
before evaluating further changes against a new starting point.

## Inspect and recover

`status` shows saved rung states, branches and worktree paths. `report` renders
the saved gate evaluations and agent-round history. Both describe stored results;
`gate --worktree <path>` performs a fresh evaluation against the original
repository's baseline. A standalone gate prints its report without updating a
saved `go` run.

On Ctrl+C, `go` checkpoints worktree changes and removes the worktree, retaining
the branch and run record for `go --resume`. Failed runs can also resume. The
round count is cumulative: if three rounds were already consumed, resume with a
larger `--rounds` value to allow more repairs. A hard process kill may prevent
Ctrl+C cleanup; inspect the saved state and worktree before resuming.

`clean --rung <id>` or `clean --all` removes managed worktrees, checkpointing
unfinished runs. It retains branches, baseline, cache and saved run records.
Mutating commands use an operating-system lock at `.upgrade/lock`; the mere
presence of that file does not mean a process still holds the lock. External
commands have 30-minute process-group deadlines.

## State layout

| Path under `.upgrade/` | Purpose |
| --- | --- |
| `plan.json` | Detected inventory, inferred starting versions and ordered rungs. |
| `cache/` | Version catalogs and tool caches. |
| `baseline/baseline.json` | Frozen test results, inventory and recording metadata. |
| `baseline/reference/` | Original comparison files, validated against frozen hashes. |
| `baseline/oracle/` | CLI/HTTP cases and replay workspaces. |
| `baseline/calls/` | Python call log, metadata and capture/replay helpers. |
| `runs/<rung-id>.json` | Saved state and gate evaluations (`upgrade-anything/run@1`). |
| `worktrees/<rung-id>/` | Git worktree for an upgrade. |
| `checkpoints/` | Saved changes for removed/interrupted worktrees. |
| `python/` | Managed interpreters for Python runtime upgrades. |
| `RULES.md` | Optional project instructions included in agent tasks. |
| `lock` | Cross-process state lock. |

Keep `.upgrade/` out of application commits. Generated worktree environments,
caches, bytecode and coverage output are excluded from automatic upgrade commits.
Worktree isolation does not sandbox test commands, package lifecycle scripts or
repair agents; they execute with the invoking user's permissions.
