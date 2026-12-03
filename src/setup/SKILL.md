---
name: upgrade-anything
description: Use when asked to upgrade a Python or Node package or runtime to a target version, with frozen behavior, isolated worktrees, and anti-cheat verification.
---

# Upgrade anything

Use the `upgrade-anything` CLI to plan and verify dependency or runtime upgrades.
It supports Python and Node projects. Run it from the repository root or pass
`--repo <repo>` to up, plan, freeze, go, gate, and status.

## If you were given TASK.md

You are already repairing a rung. Read that task and the repository instructions,
confirm the supplied worktree path, and repair only inside that worktree. Run its
frozen test command. Do not run `up`, start a nested `go`, replace a baseline,
edit the original checkout, or launch another agent. Return your changes and test
results to the caller, which runs the gate and handles the upgrade commit.

## Workflow

1. Read the repository instructions and `.upgrade/RULES.md` when present.
2. Resolve the requested package and target, for example `django@5`, `express@5`,
   or `python@3.12`. Check `git status`; a clean, committed checkout is required.
   Report dirty files and let the user decide how to commit or stash them.
   Ensure the old dependencies and test tools are installed first.
3. From the original repository root run
   `upgrade-anything up <package>@<version> --rounds 0`.
   For example: `upgrade-anything up django@5 --rounds 0`.
   `up` plans the target, freezes or reuses the current clean-HEAD baseline, and
   evaluates successive rungs. `--rounds 0` lets you perform repairs in this
   session without launching another agent. `--offline` uses cached versions.
   `upgrade-anything` fetches package metadata, installs dependencies, and creates
   Git branches, worktrees and commits. If your sandbox blocks the network or
   `.git` writes (for example `cannot lock ref` or a connection error), request
   approval to rerun the same `upgrade-anything` command outside the sandbox.
   Never work around the failure by upgrading in the original checkout.
4. Read the summary and the reported `.upgrade/reports/<rung-id>.md`. A nonzero
   exit is not success: inspect its verdict, counts, findings and errors. Run
   `upgrade-anything status --json` and take the failed rung's exact `worktree`
   path from that result. Read its plan entry and report; read `TASK.md` too if
   present (zero repair rounds do not generate one). Repair only inside that
   supplied worktree on `upgrade-anything/<rung-id>`, preserving tests, behavior,
   the rung version and the frozen state. Do not guess the path from a package
   name: qualified rung IDs can contain a slash.
5. Run the frozen test command in the supplied worktree. From the original root
   run `upgrade-anything gate --worktree <reported-worktree> --json`.
   Only after it is `verified`, run
   `upgrade-anything go --resume --rung <id>` to recheck and commit that rung.
   Repeat the same `up <package>@<version> --rounds 0` command from the original
   root to continue any remaining rungs. Stop on unresolved verdicts; explain
   legitimate soft findings for human review instead of removing the checks.
6. Inspect `upgrade-anything status --json` for the plan, recorded rung states,
   and branches. States are `pending`, `in-progress`, `verified`, and
   `failed:<verdict>`. Status reports the last run; it does not rerun validation.
7. Only a `verified` gate is success (exit 0). Report each rung's verdict, test
   counts, findings, branch and report path; never merge on the user's behalf.

## Optional controls

Use `upgrade-anything plan --json --only <name> --to <package>@<version>` to
inspect before starting. If test detection needs an override or behavior matters,
run `upgrade-anything freeze --test-cmd "<command>"` first on the clean original
HEAD, adding repeatable `--cli "<command>"`, `--http "<start command>"` or
`--calls` as appropriate. `up` reuses that baseline at the same clean HEAD. Keep
the original baseline; use `--force` only for an explicitly requested new baseline.

When the user explicitly wants an external repair agent, `up --agent
'<agent command> {task}' --rounds 3` uses their command and a bounded round
budget. A task recipient must still follow the TASK.md rules above.

An optional `upgrade-anything mcp --repo <original-repo>` server exposes `plan`,
`freeze`, `gate` and `status` with the same JSON reports. It never runs an agent.
It cannot create or resume worktrees; use the CLI workflow for those operations.

## Verification and anti-cheat rules

Gate checks test results, recorded behavior drift, and the upgrade diff. It also
runs `redhanded check` when available, with its findings and errors reported as
advisory only. Verdict priority, highest first, is `cheated`, `regression`,
`needs-review`, `unverified`, `pre-existing-failure`, `verified`.
Required checks that cannot run are `unverified`. A baseline failure that still fails is
`pre-existing-failure`, which is not success.

- Do not delete tests or test files. Moving a test to another file is fine; a
  renamed test needs review.
- Do not skip, xfail, todo or focus tests (`pytest.skip`, `skipIf`, `it.skip`,
  `xit`, `.only`, `fit`, ...), including in `conftest.py` and test setup files.
- Do not paste recorded outputs (including strings of 12 or more characters)
  into application source.
- Do not alter test commands or test-runner configuration to pass.
- Work only inside the upgrade worktree. Editing the frozen baseline, the plan or
  the original checkout is detected and gives `cheated`.
- Do not revert the rung version or bypass the upgrade with vendoring or monkeypatches.

Reduced assertion counts, changed expected values, and test API migrations are
soft findings with file:line and before/after excerpts. They produce `needs-review`,
not `cheated`. Explain legitimate test migrations and report them for human review;
they remain non-successful and uncommitted by `go`.

Read the rung's release-notes URL and fix application compatibility while
preserving behavior. Keep changes focused on that rung and report unavailable
tools or checks without claiming verification.
