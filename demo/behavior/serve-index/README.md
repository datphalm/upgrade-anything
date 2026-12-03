# Real HTTP behavior: serve-index

M27 field round 3, 2026-12-01. Public MIT-licensed `expressjs/serve-index`
v1.9.1, commit `a399faa1801f02ee1885e5664ed21a9c7990b63a`, upgraded from
accepts 1.3.8 to 2.0.0. The final go, standalone gate and saved status are
**verified**: all 58 original tests and both frozen HTTP requests pass. No agent
repair was needed. Commit `c4da8de` in the subject changes one version string.

`server.cjs` exposes the real directory-listing middleware using Node's HTTP
server, following the upstream test helper's error handling. Its arguments are
the module entry point, an immutable fixture directory, and a port. It serves
the upstream `test/fixtures` corpus with icons enabled. Baseline and upgrade
must read the same directory: Git creates new mtimes in the worktree and those
timestamps appear in the generated HTML. The initial separate-directory run
reported drift only in the nine date spans. After correcting the input paths,
the complete HTML matches without output normalization or source changes.

`gate.json` is the complete final gate; `upgrade.diff` is the exact subject
patch; `metadata.json` records runtime, test inventory, dependency parity, setup
and coverage limits. `cases.json` records hashes and request details for ten
independent baseline/upgrade HTTP comparisons. All ten match in status, stable
headers and body bytes. Only `GET /` and `GET /rust-anything-missing` are in the
frozen oracle. The eight additional checks are supplementary, not saved gate
coverage. HTML hashes include this checkout's file dates and will change on a
fresh clone; compare baseline to upgrade within each reproduction.

The complete test command uses a 1 MiB Node HTTP header limit so the original
long-URL test reaches the middleware and returns its asserted 414. Default
Node 22 returns 431 before the middleware runs. The same explicit command runs
all 58 tests with unchanged assertions on both versions. Per-test JUnit results
are unavailable with Mocha 2; freeze inventories 58 names and 136 assertions.
The target scan resolves the module import, not methods on its returned object.

## Reproduce

Use Node 22.23.5, npm 10.9.9, Git, and a built toolkit. From the toolkit root,
shallow-clone the source into `.field/m27-serve-index-replay`. The following
commands do not invoke an agent or change the original source:

```sh
cargo build --offline
git clone --depth 1 --branch v1.9.1 https://github.com/expressjs/serve-index.git .field/m27-serve-index-replay
npm --prefix .field/m27-serve-index-replay install --ignore-scripts --package-lock=false --no-audit --no-fund --registry=https://registry.npmjs.org
target/debug/upgrade-anything plan --repo .field/m27-serve-index-replay --only accepts --to accepts@2.0.0
target/debug/upgrade-anything freeze --repo .field/m27-serve-index-replay \
  --test-cmd 'node --max-http-header-size=1048576 node_modules/mocha/bin/_mocha --reporter dot --bail --check-leaks test/' \
  --http "node $(pwd)/demo/behavior/serve-index/server.cjs index.js $(pwd)/.field/m27-serve-index-replay/test/fixtures {port}"
```

Keep npm installs consistent in the fresh upgrade worktree. These process-local
settings disable lifecycle scripts and lockfile generation on both sides; use
an existing Git author identity or the synthetic field-test identity below:

```sh
npm_config_ignore_scripts=true npm_config_package_lock=false \
  npm_config_registry=https://registry.npmjs.org npm_config_audit=false npm_config_fund=false \
  GIT_AUTHOR_NAME='upgrade-anything field test' GIT_AUTHOR_EMAIL=field-test@example.invalid \
  GIT_COMMITTER_NAME='upgrade-anything field test' GIT_COMMITTER_EMAIL=field-test@example.invalid \
  target/debug/upgrade-anything go --repo .field/m27-serve-index-replay --rung accepts@2 --rounds 0
target/debug/upgrade-anything plan --repo .field/m27-serve-index-replay --rung accepts@2 --scan --json
target/debug/upgrade-anything gate --repo .field/m27-serve-index-replay --worktree .field/m27-serve-index-replay/.upgrade/worktrees/accepts@2 --json
target/debug/upgrade-anything status --repo .field/m27-serve-index-replay --json
target/debug/upgrade-anything report --repo .field/m27-serve-index-replay --rung accepts@2 --format md
```

The original release has no lockfile. Non-target direct versions should match
`metadata.json`; complete transitive graphs and fixture hashes/mtimes are kept
in the ignored local field evidence. Future registry resolutions can differ.
Before removing the worktree, preserve any needed report and use `clean --rung
accepts@2` to remove generated dependencies. See [FIELD.md](../../../FIELD.md#m27-serve-index-http-replay)
for the field totals and full record.
