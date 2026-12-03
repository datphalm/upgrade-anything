# Architecture

[Documentation index](README.md) · [How it works](how-it-works.md) · [Contributing](../CONTRIBUTING.md)

This is the map for people changing the code. [How it works](how-it-works.md)
describes the behavior; this page says where that behavior lives and which rules
the code keeps.

## The pipeline

Every upgrade goes through the same four stages. `up` runs all of them, and each
stage is also its own command.

```text
plan ──► freeze ──► go (per rung) ──► gate
 │         │          │                 │
 │         │          │                 └─ compare the upgraded worktree with the baseline
 │         │          └─ worktree + branch, bump the manifest, install, agent repair rounds
 │         └─ record the baseline: tests, Python calls, CLI/HTTP output, file reference copies
 └─ detect manifests, resolve versions, write the rung ladder
```

| Stage | Command | Entry point | Writes |
| --- | --- | --- | --- |
| Plan | `plan` | `plan::create` (`src/plan/`) | `.upgrade/plan.json` |
| Freeze | `freeze` | `freeze::run` (`src/freeze/`) | `.upgrade/baseline/` |
| Go | `go` | `go::run` (`src/go/`) | `.upgrade/worktrees/<rung>`, branch `upgrade-anything/<rung>`, `.upgrade/runs/<rung>.json` |
| Gate | `gate` | `gate::run` (`src/gate/`) | gate report inside the run record |
| All of it | `up` | `up::run` (`src/up/`) | the above plus `.upgrade/reports/` |

## Modules

| Module | Responsibility |
| --- | --- |
| `main.rs` | CLI definition (clap) and dispatch. No logic beyond argument mapping. |
| `ecosystem/` | Read manifests into an `Inventory`: Python (`pyproject.toml`, requirements files, legacy `setup.py`/`setup.cfg` via `legacy.py`) and Node (`package.json`, lockfile kind). |
| `version/` | Version catalogs from PyPI, the npm registry and runtime release indexes, with an on-disk cache (`cache.rs`). `Number` is the comparable version type. |
| `plan/` | Choose subjects, infer starting versions (`installed.rs` reads the venv; `ladder.rs` builds rungs), order rungs. |
| `freeze/` | Run the baseline tests (JUnit output parsed by `junit.rs`), snapshot test files (`inventory.rs`) and the project (`reference.rs`), and record Python calls (`calls.rs`, `call_recorder.py`). |
| `oracle/` | CLI and HTTP behavior recording and replay. `RustAnything` is the real adapter (the `rust-anything` crate), `FakeOracle` the test double. |
| `go/` | One rung end to end: select it, create the worktree, bump the manifest (`manifest.rs`), install (`install.rs`), write the agent task and run repair rounds (`task.rs`), guard the baseline against edits (`guard.rs`), commit (`commit.rs`). |
| `gate/` | Evaluate an upgraded checkout: tests (`test_run.rs`), CLI/HTTP drift (`drift.rs`), call replay (`calls.rs`), anti-cheat rules (`anti_cheat/`), upgrade bypass checks (`upgrade/`), and the final `verdict.rs`. |
| `report/` | Markdown and HTML reports from a run record. |
| `scan/` | Static scan of the project's uses of the upgraded package (`python_ast.py`, `node_scan.cjs`), for the agent task and the report. |
| `up/` | The one-command flow: target parsing, preflight, baseline reuse, agent detection, summary output. |
| `state/` | `.upgrade/` paths (`StatePaths`), JSON read/write, the state lock, run records and checkpoints. |
| `process/` | Every child process: timeouts, Ctrl+C cancellation, process groups, the POSIX shell lookup. |
| `python_runtime.rs`, `node_runtime.rs` | Locate, create and verify interpreters for runtime rungs. |
| `worktree.rs` | Managed Git worktrees and branches. |
| `mcp/` | Stdio MCP server exposing plan, freeze, gate and status. |
| `setup/`, `status.rs`, `clean.rs`, `demo.rs` | The commands of the same names. |

The embedded helpers (`*.py`, `*.cjs` under `src/`) are compiled into the binary
with `include_str!` and run with the project's own interpreter. Keep them free of
third-party imports.

## State on disk

Everything lives under the project's `.upgrade/` directory. Git status checks and
upgrade commits exclude it (`worktree.rs`, `go/commit.rs`); projects usually add it
to `.gitignore` as well:

```text
.upgrade/
  plan.json             upgrade-anything/plan@1
  baseline/             baseline.json (upgrade-anything/baseline@1), call recordings,
                        a reference copy of the project's files
  runs/<rung>.json      run record: state, rounds, gate evaluations (upgrade-anything/run@1)
  worktrees/<rung>/     the upgraded checkout, on branch upgrade-anything/<rung>
  reports/              Markdown and HTML reports
  cache/                version catalogs and tool caches
```

Every JSON document carries a `schema` string such as `upgrade-anything/gate@1`.
Readers check it and refuse unknown schemas; change the version suffix when a
format changes incompatibly.

## Rules the code keeps

- **The verdict is decided in one place.** `gate::verdict::decide` combines the
  checks. A hard anti-cheat finding gives `cheated`; a test regression or replay
  drift gives `regression`; a soft finding gives `needs-review`; any check that
  could not run gives `unverified`. A check that cannot prove its result must
  report `unverified`, never pass.
- **Never compare against the live checkout.** Anti-cheat and bypass checks read
  the reference copies saved at freeze time (`freeze/reference.rs`), because the
  agent can edit the original files.
- **Attribute changes to the upgrade only.** Call replay also runs the original
  code on the upgraded checkout (the control replay); anything that changes without
  the upgrade is a coverage gap, not drift.
- **Treat project content as untrusted.** Test names, recorded values and file
  contents end up in reports, PR comments and agent tasks; escape them for the
  output format (`report/common.rs`).
- **Secrets stay out of recordings.** `call_recorder.py` skips calls to functions,
  or with arguments, whose names look like keys, tokens, secrets or passwords, and
  drops dictionary entries with such names.
- **Child processes go through `process/`**, so timeouts, cancellation and
  process-group cleanup apply everywhere.

## Conventions

- Errors use `anyhow` with context that names the failing step
  (`.with_context(|| format!("reading {}", path.display()))`).
- Production code may not `unwrap`, `expect` or `panic` (denied in `main.rs`), and
  clippy caps functions at 40 lines (`clippy.toml`). Split a long function into
  named steps instead of raising the limit.
- Unit tests sit next to the code in a `tests` module or a `tests.rs`/`tests/`
  child; end-to-end tests that run the binary are in `tests/`.
- Paths printed for the user go through `state::shown` (relative to the current
  directory when possible).
- A `//!` comment at the top of each file says what the module is responsible for.
- A module with child modules is a directory with a `mod.rs` (`go/mod.rs`, `go/install.rs`);
  a module without children is a single file.

## Extending

- **A new anti-cheat rule:** add a module under `gate/anti_cheat/`, call it from
  `anti_cheat::analyze`, choose `Signal::Hard` only when the diff alone proves the
  shortcut, and add tests in `gate/tests/` (`anti_cheat.rs`, `hard.rs`, `review.rs`), including
  a case that must *not* fire.
- **A new manifest format:** extend `ecosystem/` (detect and inventory),
  `go/manifest.rs` (bump) and `gate/upgrade/manifest.rs` (bypass check) together.
- **A new behavior oracle:** implement the `Oracle` trait in `oracle/mod.rs` and cover it
  with `FakeOracle`-style tests before wiring it into `freeze` and `gate`.
