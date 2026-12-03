# Gate Dependabot and Renovate pull requests

[Documentation index](README.md) · [Commands](commands.md) · [Limitations](limitations.md)

The root [`action.yml`](../action.yml) gates Dependabot and Renovate PRs on a Linux
runner. It checks out the exact base commit, installs its dependencies and freezes
the test suite, then checks out the exact PR head in a separate directory, installs
its dependencies and runs `gate`. Both versions use the same install command and
the frozen test command. The action publishes the baseline, upgraded results,
anti-cheat findings with diff excerpts, and verdict to the job summary. Only
`verified` succeeds; installation failures and unavailable checks fail as
`unverified`.

To publish one sticky PR comment as well, copy both examples into
`.github/workflows/` on your default branch:

- [`dependency-gate.yml`](../examples/github/dependency-gate.yml): run the gate on
  `pull_request` with `contents: read`, then upload the `artifact-path` directory
  even when the gate fails. The example installs an npm project with a lockfile.
- [`dependency-gate-comment.yml`](../examples/github/dependency-gate-comment.yml):
  on the gate's completed `workflow_run`, download that run attempt's report and
  use the pinned [`comment` action](../comment/action.yml) with `actions: read` and
  `pull-requests: write` to create or update the comment.

Replace `<commit-sha>` in both files with
the same reviewed, pinned commit. Keep the gate workflow's name `Dependency gate`
and filename `dependency-gate.yml`, or update the comment workflow's trigger and
the comment action's `workflow-path` together. The comment workflow must exist on
the default branch. This follows GitHub's documented
[artifact handoff pattern](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run)
so Dependabot's read-only PR token needs no comment permission.

The comment shows the verdict, baseline/current test totals, finding counts and
up to ten finding locations, plus a link to the full report artifact. Totals use
JUnit outcomes or recognized Node/TAP, Jest and unittest summaries; unavailable
counts are labeled `unverified`. Artifacts expire after 14 days in the example.
Reruns update the same GitHub Actions bot comment. Older runs, changed base/head
commits and closed PRs cannot replace the current result; per-branch concurrency
serializes comment writers.

The commenting job only runs the pinned action and reads report data. It checks
the bounded JSON schema, workflow/run/attempt, artifact identity, repositories,
bot author and current PR commits against the API before posting. It escapes
finding text, shell-quotes project paths, and rejects symlinks and redirects.
It never checks out PR code, runs an artifact, installs PR dependencies or passes
PR expressions to a shell. The report remains the output of the untrusted test
job, rather than independent proof that arbitrary PR code is safe. Missing or
invalid artifacts fail the comment job without posting a verdict.

The action builds its own source with `cargo build --locked --release`; the runner
needs stable Rust and Node 22+. To use a previously installed CLI, pass its path
as `binary`. The caller supplies the project runtimes and test dependencies.
For Python, use `actions/setup-python` and, for example,
`install-command: python -m venv .venv && .venv/bin/python -m pip install -e '.[test]'`
with `test-command: .venv/bin/python -m pytest`. Keep non-target test dependencies
pinned so both runs use the same tools.

For Python projects, `record-calls: 'true'` freezes the base with `--calls`: the
base test run records your functions' inputs and return values, and the gate
replays them against the PR head's installation. A dependency bump that keeps
the tests green but changes what your code returns becomes a `regression`, and
the report lists each changed call with its arguments and both results. Calls
that need test context (a database, a request) are reported as coverage gaps.
Each checkout needs its own `.venv` from `install-command`, as in the example
above, so the replay runs on the PR head's dependencies:

```yaml
- uses: datphalm/upgrade-anything@<commit-sha>
  with:
    install-command: python -m venv .venv && .venv/bin/python -m pip install -e '.[test]'
    test-command: .venv/bin/python -m pytest
    record-calls: 'true'
```

`path` selects a project subdirectory in both checkouts. An empty `test-command`
uses automatic detection. `bot-logins` accepts a comma-separated list when using
a self-hosted Renovate account; the action checks the PR author rather than the
person who triggered a rerun. Use `pull_request`: the action rejects other event
types, including `pull_request_target`. Checkout credentials are not persisted.
The action executes the PR's installation and tests with the job's permissions.

This workflow compares the PR as a whole, including grouped dependency updates;
it does not create a version ladder or run repair agents. It uses the gate's
baseline test and diff checks, without selecting a rung for version/bypass
checks. CLI/HTTP behavior is not recorded by this action; Python calls are, with
`record-calls`. The outputs are
`verdict`, `report-path` (Markdown), `artifact-path` (the `comment.json` and
`report.md` directory), and `gate-json` when a gate report exists;
reports are published even when freezing, installation or the gate fails.
Hosted Action execution remains [unverified](limitations.md#isolation-recovery-and-platform-coverage).

Each non-verified comment ends with a local repair command, for example:

```sh
upgrade-anything go --repo '.' --next --agent 'opencode run "$(cat {task})"'
```

Prepare its local state first: check out the PR's exact base commit, install its
dependencies, run `plan --only <dependency> --to <dependency>@<PR-version>` and
`freeze`, then check out the PR branch without deleting `.upgrade/`. Inspect the
plan so `--next` selects the intended rung; for a multi-major jump, choose its
specific `--rung <id>` instead. Use your configured local agent, or replace the
`--agent` command with your own. `go` repairs in its isolated worktree and reports
a verified branch to review; it does not push changes into the bot PR. Grouped
updates may need a targeted run for each dependency. Repair agents do not run
inside either CI example.

The artifact producer and commenter are tested locally with saved PR/workflow
event fixtures and a loopback fake GitHub API; these tests never contact GitHub:

```sh
node --test scripts/test/action-pr.test.cjs scripts/test/action-security.test.cjs
```
