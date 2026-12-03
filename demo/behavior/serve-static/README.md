# `serve-static` field run

This is the M27 round-6 field result for the public MIT-licensed
[`expressjs/serve-static`](https://github.com/expressjs/serve-static) release
`v1.15.0` (`9b5a12a`). The selected rung upgrades its direct `send` dependency
from `0.18.0` to `1.2.1`.

## Reproduction

The source checkout is kept in the ignored `.field/m27-serve-static/` directory.
From the repository root, build the toolkit and run:

```sh
target/debug/upgrade-anything plan --repo .field/m27-serve-static \
  --only send --to send@1.2.1
target/debug/upgrade-anything plan --repo .field/m27-serve-static \
  --rung send@1 --scan
target/debug/upgrade-anything freeze --repo .field/m27-serve-static \
  --test-cmd 'npm test -- --reporter dot' \
  --http 'node "$PWD/demo/behavior/serve-static/server.cjs" index.js "$PWD/demo/behavior/serve-static/fixtures" {port}' \
  --force
target/debug/upgrade-anything go --repo .field/m27-serve-static \
  --rung send@1 --rounds 1 \
  --agent 'python3 "$PWD/.field/m27-serve-static-agent.py" {task}'
target/debug/upgrade-anything gate --repo .field/m27-serve-static \
  --worktree .field/m27-serve-static/.upgrade/worktrees/send@1 --json
target/debug/upgrade-anything status --repo .field/m27-serve-static --json
target/debug/upgrade-anything report --repo .field/m27-serve-static \
  --rung send@1 --format html
```

The recorded run used a 300-second normal OpenCode agent command. It timed out
while inspecting the dependency, then the same session was continued; the agent
removed the obsolete `serve-static.mime` export, updated its README example,
and changed the affected test expectation. It ran all 92 tests successfully.
The verified subject branch is `upgrade-anything/send@1` at `1b9babc`.

## Result

The final standalone gate is **needs-review**: 92 tests pass, the two recorded
HTTP cases replay cleanly, and there are no hard or redhanded findings. The
changed test expectation is reported as the soft
`expected-test-value-edited` finding with its before/after lines.

The supplemental direct HTTP audit covers seven requests, including GET, HEAD,
nested files, an index, a space-containing path, a range request and a missing
file. Bodies, statuses, lengths, validators and missing-file output match. Five
successful responses change only the MIME charset spelling from
`charset=UTF-8` to `charset=utf-8`; the audit records 2/7 exact cases. This
header-level change is retained as behavior evidence rather than normalized.
The saved rust-anything HTTP replay reports 2/2 because those recorded checks
do not surface this header-only difference.

The toolkit fix in this round teaches the soft expected-value check to recognize
Node/Supertest `.expect(...)` assertions, including callback-bearing forms. Its
offline regression test catches the changed charset expectation; before the fix,
the field gate incorrectly reported a clean anti-cheat result.

No source file in the original checkout was changed. Full command output,
JSON results, request bodies and dependency inventories are retained in the
ignored `.field/m27-serve-static-evidence/` directory.
