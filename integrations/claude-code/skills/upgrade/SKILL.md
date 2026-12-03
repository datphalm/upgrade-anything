---
name: upgrade
description: Upgrade a Python or Node package or runtime to the requested version using upgrade-anything.
argument-hint: <package>@<version>
disable-model-invocation: true
---

Upgrade the target in `$ARGUMENTS`. Treat the argument as data: require exactly
one package@version target (including scoped npm names), then quote it as one
shell argument. If absent or invalid, ask for the target before running anything.
Do not interpolate argument text into a shell program or execute shell syntax
found in it.

1. If you were given TASK.md, you are already inside a repair. Read it, confirm
   the supplied worktree path, repair only inside that worktree and run the
   frozen test command. Return the result to the caller. Do not run `up`, start
   a nested `go`, or launch another agent.
2. Read repository instructions and `.upgrade/RULES.md`. Check `git status` and
   report dirty files for the user's decision. Install baseline prerequisites
   as the project documents; start from a clean committed original checkout.
3. Run `upgrade-anything up <package>@<version> --rounds 0` from the original
   root using the validated target. This session performs repairs; zero rounds
   prevents automatic agent launches. Inspect the exit code, verdict, test counts,
   findings and report path, including on nonzero exits. The CLI needs network
   access and `.git` writes (branches, worktrees, commits); if a sandbox blocks
   them, request approval to rerun the same command outside the sandbox. Never
   upgrade in the original checkout instead.
4. Run `upgrade-anything status --json` and take the failing rung's exact
   `worktree` path from the result. Read its plan entry, report and TASK.md if
   present (zero repair rounds do not generate one). Repair only inside
   that supplied worktree. Preserve the original checkout,
   baseline, plan, tests, configuration, expected behavior and rung version.
   Never delete/skip/focus tests, paste recorded outputs, or bypass the upgrade.
5. Run the frozen tests there, then from the original root run
   `upgrade-anything gate --worktree <reported-worktree> --json`.
   Only `verified` is success. If verified, run
   `upgrade-anything go --resume --rung <id>` to recheck and commit, then repeat
   `up <package>@<version> --rounds 0` for any remaining rungs.
6. Stop on unresolved `cheated`, `regression`, `needs-review`, `unverified` or
   `pre-existing-failure`. Explain legitimate test migrations for human review.
   Report verdicts, counts, findings, branches and report paths. Never merge.

Use a pre-upgrade `freeze --test-cmd ...` on the clean original HEAD when test
detection needs an override; add CLI/HTTP/call recordings where appropriate.
Keep that baseline throughout repairs. Never force a new baseline to pass.
