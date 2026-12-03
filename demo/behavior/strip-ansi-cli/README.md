# Real CLI behavior: strip-ansi-cli

M30, 2026-12-01. Public MIT-licensed `chalk/strip-ansi-cli` v3.0.0,
commit `449a1bb08b660969dfa16b6b3116190c3de32c81`, upgraded from Meow 9.0.0
to 10.1.5 with one ordinary OpenCode repair round. The result is **regression**:
both original tests pass, but help and version behavior change. No upgrade
commit was created, and the original checkout remains unchanged.

`cases.json` contains the five supplied commands and exact original/upgraded
outputs. The recorder runs in a temporary directory outside the project. Meow 9
finds no package metadata there: help omits the description and version prints
only a newline. Meow 10 with `importMeta` locates the application package, adds
the description, and prints `3.0.0`. The gate preserves those differences rather
than approving them automatically. Argument stripping, piped stdin and Unicode
remain unchanged.

Each target has its exact command plus one discovered `--help` example:
**8/10 replay cases pass**, with only the two exact help/version cases failing.
The discovered examples append `--help` to the supplied command; in particular,
the doubled help flags and combined version/help flags emit empty output. An
earlier five-case recording covered only those examples and incorrectly appeared
sufficient. M30 fixes the missing exact-command coverage with an offline test
that fails before the fix, while retaining example coverage.

`gate.json` is the complete final standalone gate. `agent.diff` is the exact
unedited worktree diff, including the toolkit's version bump and the agent's
required `importMeta: import.meta` option. Tests and their configuration are
unchanged. `metadata.json` records the runtime, non-target direct dependency
versions, exits and bounds. Full command logs, baselines, dependency graphs,
generated task and agent output remain locally under `.field/m30-evidence-exact/`.
See [FIELD.md](../../../FIELD.md#m30-real-cli-behavior) for both toolkit fixes.

## Reproduce

Use Node 22.23.5, npm 10.9.9, Git, Python 3, and a built `upgrade-anything`.
Live agent execution also needs OpenCode and a configured provider. Work under
this repository's ignored `.field/` directory. The subject's dependencies are
not lockfile-pinned; compare `npm ls --depth=0` with `metadata.json`. Full
transitive graphs are retained in the local evidence, and future registry
resolution can differ.

From the toolkit root:

```sh
cargo build --offline
git clone --depth 1 --branch v3.0.0 https://github.com/chalk/strip-ansi-cli.git .field/m30-replay
npm --prefix .field/m30-replay install --ignore-scripts --no-audit --no-fund
target/debug/upgrade-anything plan --repo .field/m30-replay --only meow --to meow@10.1.5
python3 - <<'PY'
import json
import subprocess
from pathlib import Path

cases = json.loads(Path('demo/behavior/strip-ansi-cli/cases.json').read_text())
command = ['target/debug/upgrade-anything', 'freeze', '--repo', '.field/m30-replay']
for case in cases['cases']:
    command.extend(['--cli', case['command']])
subprocess.run(command, check=True)
PY
target/debug/upgrade-anything go --repo .field/m30-replay --rung meow@10 --rounds 0
```

The final command is expected to exit 1: both tests and all ten replay cases fail
because Meow 10 requires `importMeta`. To replay the captured application repair:

```sh
git -C .field/m30-replay/.upgrade/worktrees/meow@10 apply --include=cli.js ../../../../../demo/behavior/strip-ansi-cli/agent.diff
target/debug/upgrade-anything gate --repo .field/m30-replay --worktree .field/m30-replay/.upgrade/worktrees/meow@10 --json
```

The gate should exit 1 with `regression`, two passing tests, eight passing replay
cases and no anti-cheat findings. This captured-patch replay does not invoke an
agent. To repeat the live experiment instead, resume the unrepaired worktree:

```sh
target/debug/upgrade-anything go --repo .field/m30-replay --rung meow@10 --resume --rounds 1 \
  --agent 'timeout --signal=TERM --kill-after=10s 240s opencode run --pure --model baseline-model --format json "Complete the Node dependency upgrade in the attached TASK.md. Preserve the tests, follow the anti-cheat rules, run the frozen npm test command, and do not commit or read credentials or environment variables." --file {task}'
target/debug/upgrade-anything plan --repo .field/m30-replay --rung meow@10 --scan --json
target/debug/upgrade-anything status --repo .field/m30-replay --json
target/debug/upgrade-anything report --repo .field/m30-replay --rung meow@10
```

The recorded live wrapper also clarified that this is an external Node subject,
not the parent's Rust milestone or Python migration task, and copied TASK.md and
the agent's exit/log before returning. Agent output is nondeterministic; the
captured repair intentionally retains the observed help/version drift.
