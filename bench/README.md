# UpgradeBench

UpgradeBench replays the reproducible Node dependency rungs selected from
[`FIELD.md`](../FIELD.md). Every entry in `rungs.json` pins the upstream Git
commit and records its baseline test command plus applicable CLI/HTTP cases.
The cases were selected only where FIELD.md records a passing baseline and a
reproduced workflow. `setup` records the baseline install as argument arrays;
the runner checks out each source into a temporary directory and removes it
after recording the result.

## Run one agent

Build `upgrade-anything`, install the runtimes and dependencies needed by the
selected repositories, and configure the agent using its ordinary local
configuration. Then run a case or the full list:

```sh
cargo build --release --locked
python3 bench/run.py \
  --agent 'opencode run --auto "Complete the requested upgrade from TASK.md. Preserve tests and test configuration; run the complete frozen suite." --file {task}' \
  --case body-parser-debug-3 \
  --deadline-seconds 1200 \
  --rounds 3
```

The runner uses Python's standard library only. Each case gets its own wall-clock
deadline covering clone, setup, baseline freeze and `upgrade-anything up`. A
baseline that does not pass is recorded as `unverified`; each temporary clone is
removed after its round logs are copied. Results default to
`bench/results/internal/` and use the generic label `baseline agent`. Use
`--agent-label agent-2` for another anonymous run; provider/model names and the
agent command are not stored. Case round logs are saved beside the result with
agent-command arguments redacted.

Select one or more entries with repeated `--case <id>`. `--max-cases` (default 20) caps the
number of runs. The default deadline is 20 minutes per case. The runner rejects
unpinned or non-GitHub case URLs, verifies the checked-out commit, and does not
run tests from the network. Repository installation and the tool's normal
registry resolution may access the public npm registry.

## Report

Combine one or more result files into a single static HTML page:

```sh
python3 bench/report.py bench/results/internal/*.json \
  --output bench/results/internal/leaderboard.html
```

The page reports each agent's share of `verified`, `regression`, `needs-review`,
`cheated`, and `unverified` cases, median wall time, test counts, repair rounds,
and per-case findings linked to their detail sections. It has no external assets.
Keep the generated HTML and raw results under `bench/results/internal/`.

## Case set

The set contains eleven pinned Node rungs: CORS/Express, React Hooks Testing
Library/React, body-parser/debug, strip-ansi-cli/Meow, serve-index/accepts,
Boxen/string-width, Chalk/ansi-styles, React Testing Library/React,
type-is/mime-types, serve-static/send and send/mime. The CLI and HTTP inputs for
strip-ansi-cli and serve-index are passed to `freeze` before `up`. send/mime is a
deliberately hard case: after the bump the suite hangs until `mime.lookup` calls
are migrated. Test commands run the test runner itself, without lint or coverage
wrappers that do not run on Windows.

Results from real agents (Claude Code with Haiku, Codex with gpt-5.6-luna) on
Windows are in [`results/agents/`](results/agents/README.md).
Behavior replay without an agent on 25 real Python upgrades (12 projects) is in
[`results/behavior/`](results/behavior/README.md).

The runner was validated on `strip-ansi-cli-meow-10` with a 1,200-second
per-case deadline and one repair round. It completed in 147.2 seconds with a
`verified` verdict, 2 baseline/2 upgraded tests, one repair round, and no
findings. Its saved result and redacted round log are in
[`results/internal/`](results/internal/); the result uses the generic `baseline
agent` label and records no provider or model identifier.

Run the offline runner/report tests with:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s bench -p 'test_*.py' -v
```
