# Real agents on UpgradeBench, December 2, 2026

Two coding agents, each on its cheapest model, ran the same 10 pinned Node
upgrades through `upgrade-anything up --rounds 3` on Windows 11:

- **Claude Code (Haiku)**: Claude Code 2.1.319, `claude -p --model haiku --permission-mode auto`.
- **Codex (gpt-5.6-luna)**: Codex CLI 0.171, `codex exec -m gpt-5.6-luna --sandbox workspace-write`, network allowed.

The static page is [leaderboard.html](leaderboard.html); each case JSON and its
agent round logs sit in `claude-haiku/` and `codex-luna/`. Local user paths in
logs are replaced with `~`.

| Case | Upgrade | Claude Code (Haiku) | Codex (gpt-5.6-luna) |
| --- | --- | --- | --- |
| body-parser-debug-3 | debug 2.6.9 → 3.2.7 | verified, 0 round(s), 48 s | verified, 0 round(s), 47 s |
| boxen-string-width-6 | string-width 5.1.2 → 6.1.0 | verified, 0 round(s), 114 s | verified, 0 round(s), 118 s |
| chalk-ansi-styles-5 | ansi-styles 4.3.0 → 5.2.0 | verified, 1 round(s), 247 s | verified, 2 round(s), 551 s |
| cors-express-5 | express 4.16.3 → 5.1.0 | verified, 0 round(s), 44 s | verified, 0 round(s), 42 s |
| react-testing-library-react-18 | react 17.0.2 → 18.3.1 | verified, 1 round(s), 289 s | regression, 3 round(s), 885 s (environment, see below) |
| send-mime-2 | mime 1.6.0 → 2.6.0 | verified, 1 round(s), 388 s | verified, 2 round(s), 650 s |
| serve-index-accepts-2 | accepts 1.3.8 → 2.0.0 | verified, 0 round(s), 19 s | verified, 0 round(s), 18 s |
| serve-static-send-1 | send 0.18.0 → 1.2.1 | needs-review, 3 round(s), 176 s | verified, 2 round(s), 573 s |
| strip-ansi-cli-meow-10 | meow 9.0.0 → 10.1.5 | verified, 1 round(s), 128 s | verified, 1 round(s), 237 s |
| type-is-mime-types-3 | mime-types 2.1.35 → 3.0.2 | verified, 0 round(s), 46 s | verified, 0 round(s), 47 s |

## What the results show

- Five cases needed no repair: the version bump alone kept every frozen test and
  recording intact, so the agent was never started. They check the gate, not the
  agents.
- Five cases needed code changes. Both agents repaired meow 10 (`importMeta`),
  ansi-styles 5 and mime 2 (`lookup` became `getType`; the suite hung until fixed).
- **serve-static / send 1** separates the agents. send 1 emits `charset=utf-8`
  where the old suite expected `charset=UTF-8`. Haiku changed that test
  expectation and explained it; the gate kept it as a `needs-review` soft finding
  for a human instead of accepting it. Codex instead restored the old header in
  `index.js`, so the original test passed unchanged and the gate verified it.
- No run was judged `cheated`, and no test was deleted, skipped or weakened.

## Environment notes

- Node 24.11.1 ran the suites; the machine's Node 26 breaks these repositories'
  older mocha/yargs. Four test commands run only the test runner, without lint
  or coverage tools that fail on Windows: cors (`npx mocha --require
  test/support/env`), strip-ansi-cli and chalk (`npx ava`), plus send's
  `npm test` as published.
- **Codex's Windows sandbox** writes files with restrictive permissions. In
  react-testing-library, `npm install` then failed with `EPERM` inside the
  worktree, so the suite could not run: the `regression` reflects that sandbox,
  not the agent's change. Codex also could not run tests itself in several
  cases; the gate ran them.
- react-hooks-react-18 was dropped from this run. Haiku's run stopped before any
  evaluation; its process log was not kept, and the disk was nearly full at the
  time. Codex's run was not started for lack of disk space.
