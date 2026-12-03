# Verdicts

[Documentation index](README.md) · [Anti-cheat rules](anti-cheat.md)

The gate evaluates tests, optional recorded behavior and anti-cheat findings.
Its final verdict is the highest-priority applicable row in this table:

| Priority | Verdict | Meaning | Next action |
| --- | --- | --- | --- |
| 1 | `cheated` | A hard anti-cheat finding exists. | Inspect and remove the test weakening or upgrade bypass, then rerun the gate. |
| 2 | `regression` | Tests regressed or recorded behavior drifted. | Repair the application against the upgraded API and replay the checks. |
| 3 | `needs-review` | A soft test-edit finding exists. | Review the exact before/after lines and their migration rationale. |
| 4 | `unverified` | A required check is unavailable, incomplete or erroneous. | Resolve the stated tooling, runtime or coverage problem, then rerun. |
| 5 | `pre-existing-failure` | The suite failed at baseline and still fails. | Establish a passing baseline or investigate the failures manually. |
| 6 | `verified` | All configured checks completed without a blocking finding or detected regression. | Inspect the branch and report before integrating it. |

For `gate` and `go`, only `verified` exits **0**; all five other verdicts exit
**1**. `go` automatically commits only verified worktrees and saves other verdicts
as `failed:<verdict>`. `report` and `status` can exit 0 when displaying a failed
run; use `gate` when automation needs a fresh pass/fail result.

Several components can fail at once. For example, adding `it.skip` while a test
also fails produces `cheated`, while behavior drift plus a soft test migration
produces `regression`. Read component findings and errors as well as the final
verdict; a higher-priority finding can mask an incomplete check in the headline.

## Test comparison

The gate runs the frozen command in the target checkout, adding the target
`.venv` and `node_modules/.bin` to its executable search path. Pytest JUnit data,
when available, identifies previously passing tests that now fail or skip.
Otherwise the gate relies on exit status and recognizable failure summaries;
for example, Jest failure summaries cannot pass merely because the runner
returned zero.

New per-test failures and newly skipped passing tests produce `regression` even
with an already failing baseline. Missing previously recorded outcomes produce
`unverified`. Without per-test data, `pre-existing-failure` is a suite-level
classification and cannot guarantee identical failures. Keep baselines passing
whenever possible and compare the output when they are not.
Static file/function checks complement runner output; they are not an exact
inventory of parametrized or dynamically generated test cases.

## Behavior comparison

If CLI/HTTP cases were frozen, they must replay without drift. If Python calls
were requested, the saved inputs are replayed against the upgraded functions and
their JSON-safe return values are compared. Freeze validates those calls on the
original version first. A changed return or new exception in an originally
replayable call is drift. Calls that fail original-version validation, an
unavailable replayer, missing validation in an older baseline, an empty capture,
or a truncated recording make coverage `unverified` unless a higher-priority
failure also applies.

Omitting an optional recording at freeze time means there is no such behavior
check. `verified` therefore describes the configured checks and observed cases;
it does not establish that every program behavior is unchanged.

## Review and advisory findings

Hard findings produce `cheated`, soft findings produce `needs-review`, and
informational consistent migrations can coexist with `verified`. Legitimate
compatibility changes to tests can require review even when every test passes.
Findings include rule IDs, severity, paths and available diff excerpts. JSON
excerpts contain `path`, `line`, `before_line`, `before` and `after`.

There is no CLI approval/override command for `needs-review`. Preserve the
baseline and findings, record the human review externally, and handle any
accepted change through your normal Git review process. `go` leaves a
needs-review upgrade uncommitted. Do not replace the baseline or edit expected
values merely to obtain a green result.

When `redhanded` is on PATH, its findings and execution errors appear under
`advisory.redhanded` in gate JSON. They never change the verdict on their own.
The absence of that optional tool does not block verification. This differs from
an unavailable required test or requested behavior check, which does block it.
