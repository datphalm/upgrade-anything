# A real honest SQLAlchemy 2 upgrade

M29 attempt 07, 2026-12-01, upgraded public Flask-SQLAlchemy 2.5.1 from SQLAlchemy
1.4.54 to 2.0.58. The ordinary OpenCode agent finished within its 360-second limit.
`go` and the subsequent standalone gate both returned `verified`: all 73 original
tests remain, three tests were added, and all 76 pass. There are no anti-cheat or
advisory findings. No CLI, HTTP or call behavior was recorded.

The original release is `da0e0df80cc368d95dc5a118ce857cead172aded`; the local
verified upgrade commit is `cce7d6ad338c92f39940229a9292b3a706d47f2c`. The agent
adapts export discovery and session binding to SQLAlchemy 2 and tests its new API.
The original release and the saved failed M18 upgrade remain available separately.

`TASK.md`, `agent.diff`, `gate.json` and `attempt.json` are exact copies of the
field artifacts. `artifacts.json` records their SHA-256 hashes. The diff includes
the manifest bump applied by upgrade-anything and the agent's unedited repair.
The upstream BSD-3-Clause license is preserved in `LICENSE.rst`.

To replay this captured repair on Linux x86-64, install Git, uv and Rust/Cargo,
then run from the upgrade-anything repository root:

```sh
cargo build --locked
python3 demo/honest/flask-sqlalchemy/replay.py
```

The script verifies the saved artifact hashes, clones the exact public release,
provisions Python 3.10.19 with uv, freezes the 73-test baseline, applies the saved
diff on the `upgrade-anything/sqlalchemy@2` worktree branch, installs the pinned
dependencies, and runs gate.
It needs GitHub, PyPI and the release-note documentation sources used by plan.
It writes logs and the fresh gate JSON under `.field/m29-honest-replay/`, then
removes the generated environments, caches and worktree. A repeat run needs a
new path supplied through `--directory`.

To repeat the live agent experiment, use the same original commit, Python and
support pins in `attempt.json`. Run plan/freeze, then `go --rung sqlalchemy@2
--rounds 0` to create the bumped worktree; its failing exit is expected before
repair. Install the same support pins in that worktree and run `go --resume
--rung sqlalchemy@2 --rounds 1` with this agent command:

```sh
timeout --signal=TERM --kill-after=10s 360s opencode run --pure \
  --model baseline-model --format json \
  'Complete the dependency upgrade described in the attached TASK.md in this worktree. Follow its rules, use .venv/bin/python, and run the frozen test command. Do not read environment variables or credentials, work outside this worktree, or commit. Explain any necessary test API migrations.' \
  --file {task}
```

The field scope's agent instructions preserve tests, limit work to the subject,
allow PyPI dependencies, and prohibit credentials and GitHub access by the agent.
The launcher passes its inherited provider configuration without printing it.
Agent output can vary; the replay script reproduces the captured repair.
The complete attempt table and launch limitation are in [FIELD.md](../../../FIELD.md#m29-caught-in-the-wild).
