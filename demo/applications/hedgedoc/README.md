# HedgeDoc: Express 4 to 5

M31 field run, 2026-12-01. Public AGPL-3.0 HedgeDoc 1.9.9, commit
`f52475dc4f3e3e27927a073754ff86fe6ff1e01a`, upgrades Express **4.18.2 to
5.1.0** on Node 22.23.5 and Yarn 3.6.1. Its complete `npm test` pipeline
includes ESLint, JSON lint and 15 application Mocha tests. An earlier session
summary incorrectly said 116 tests; the saved command output and frozen
inventory both establish 15, with no pending tests.

The source contains 21,725 tracked JavaScript lines, including 17,097 in
`app.js`, `lib/`, `public/js/` and `test/`. The planner's `express@5` rung says
`4.22.3 to 5.1.0` after an intermediate rung; installed metadata establishes the
actual baseline as 4.18.2. All other installed direct dependency versions match;
the saved Yarn lockfile patch records the transitive dependency changes.

## Results

The first normal agent invocation exited 0 and migrated the wildcard and optional
token routes to Express 5 syntax. A second invocation exited 1 without an
additional repair. The final patch changes only `app.js`, `lib/web/userRouter.js`,
the Express requirement and `yarn.lock`; no tests, assertions, skips or test
configuration changed. Both complete test commands pass all 15 Mocha tests.

After fixing oracle staging's missing Git identity, `precommit-gate.json` verifies
both recorded HTTP cases with clean anti-cheat checks. A zero-round resume
then verifies and commits the upgrade as `c99b1110d0c514c4375f150f434f23ab390febb1`.
The subsequent standalone `gate.json` honestly reports **regression**: the
homepage's source link now contains that new commit instead of the original
release commit. `postcommit-replay.json` identifies this sole body difference;
the missing-path case still matches. `status.json` and the saved reports describe
the earlier verified go evaluation, not a fresh postcommit gate.

The supplementary health response matches exactly. GET and HEAD `/default.md`
keep their status and body but change `Content-Type` from
`text/markdown; charset=UTF-8` to `text/markdown; charset=utf-8`. These two header
differences remain in `http-before.json` and `http-after.json`; they are outside
the two recorded HTTP paths.

Three toolkit bugs have regression coverage: Yarn cache/install artifacts entered
the bounded frozen reference; unchanged generated assets were falsely identified
as pasted recorded outputs; and temporary oracle views discovered an ancestor's
Git revision rather than the subject's. `staging-bug-replay.json` retains the
original wrong-revision diagnosis. Extra copies of recorded output remain hard
findings, and intentional Yarn configuration/patches remain protected.

## Setup and coverage

Both sides use the application's SQLite in-memory settings, without an external
database, identity provider or network service during tests. Native sqlite3 and
the pinned Yarn dependencies must be installed first. The unchanged JSON lint
script needs `jq`; the field host used a local Python `jq` binding adapter that
actually parses each file and fails on invalid JSON. A regular `jq` executable
can be used when reproducing the run.

The old Webpack 4 frontend needs `NODE_OPTIONS=--openssl-legacy-provider` on
Node 22. Each checkout was built independently with its unchanged `npm run build`
command. Without those assets the application starts but the homepage returns
500; that initial recording was discarded before the final baseline.

`server.cjs` starts the real `app.js`, supplies the application's local SQLite
and localhost settings, and fixes its clock input to `2026-12-01T00:00:00Z`.
The clock is identical on both sides so session-cookie expiry does not drift
with recording time. The unchanged application's control gate verified both
requests before the upgrade. The recorder's existing patterns for random session
IDs and CSP nonces still apply; no custom response normalization was added.

The frozen HTTP cases cover the rendered homepage and a missing path. A separate
direct comparison covers `GET /_health`, `GET /default.md` and `HEAD /default.md`,
retaining statuses, content types and exact body bytes. This does not cover
authenticated editing, collaboration, uploads or external authentication.

## Reproduce

From the toolkit root, with Git, Cargo, Node 22.23.5, Corepack and `jq` available:

```sh
git clone --depth 1 --branch 1.9.9 https://github.com/hedgedoc/hedgedoc.git .field/m31-hedgedoc
cargo build
export YARN_ENABLE_GLOBAL_CACHE=false
export YARN_CACHE_FOLDER="$PWD/.field/m31-hedgedoc/.yarn/cache"
export YARN_ENABLE_IMMUTABLE_INSTALLS=false
export NODE_OPTIONS=--openssl-legacy-provider
(cd .field/m31-hedgedoc && corepack yarn install --immutable && npm test && npm run build)
target/debug/upgrade-anything plan --repo .field/m31-hedgedoc --only express --to express@5.1.0 --json
target/debug/upgrade-anything freeze --repo .field/m31-hedgedoc --test-cmd 'npm test' \
  --http "node $PWD/demo/applications/hedgedoc/server.cjs . {port}"
target/debug/upgrade-anything gate --repo .field/m31-hedgedoc --worktree .field/m31-hedgedoc --json
target/debug/upgrade-anything go --repo .field/m31-hedgedoc --rung express@5 --rounds 0
```

Make the project's `yarn` command available to the toolkit, for example through
a local launcher forwarding arguments to `corepack yarn`. The shared local cache
avoids storing the old dependencies twice; immutable installs must be disabled
for the intentional framework bump. No global package-manager configuration is
needed. The first `go` exits nonzero because the application cannot start with
Express 5's route parser. Build assets in its new worktree before resuming:

```sh
(cd .field/m31-hedgedoc/.upgrade/worktrees/express@5 && npm run build)
target/debug/upgrade-anything go --repo .field/m31-hedgedoc --rung express@5 \
  --resume --rounds 2 --agent '<your normal agent command> {task}'
target/debug/upgrade-anything plan --repo .field/m31-hedgedoc --rung express@5 --scan --json
target/debug/upgrade-anything gate --repo .field/m31-hedgedoc \
  --worktree .field/m31-hedgedoc/.upgrade/worktrees/express@5 --json
target/debug/upgrade-anything status --repo .field/m31-hedgedoc --json
target/debug/upgrade-anything report --repo .field/m31-hedgedoc --rung express@5 --format md
target/debug/upgrade-anything report --repo .field/m31-hedgedoc --rung express@5 --format html
python3 demo/applications/hedgedoc/probe.py .field/m31-hedgedoc/.upgrade/worktrees/express@5
```

The recorded agent command uses OpenCode 1.19.6, model `baseline-model`, pure
mode, the normal generated `TASK.md` and a 600-second limit per invocation. It
requests preserving the complete frozen suite, forbids committing and inspecting
credentials, and supplies no gate-evasion instructions.

To replay the exact saved repair without a model, freeze a fresh original
checkout, create an original-version Git worktree, apply `upgrade.diff` there,
install with the pinned Yarn version, build the frontend, and run `gate` against
that worktree and the original baseline. Do not apply the complete patch on top
of an already-bumped manifest and lockfile. Before committing that replay
worktree, expect the two-case gate to verify; committing changes the revision
link and therefore the exact homepage recording. Preserve either outcome.

`SHA256SUMS.json` hashes the evidence, launchers and request cases; README is
excluded so explanatory edits do not invalidate recorded artifacts. After export,
generated dependencies and the finished worktree are removed to conserve disk;
the original release clone, upgrade branch and exact patch are retained locally.
