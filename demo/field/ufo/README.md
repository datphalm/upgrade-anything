# ufo: Vitest 2 to 3 through pnpm

Run date: 2026-12-01. Public MIT-licensed `unjs/ufo` v1.5.4, original commit
`0f15ddc67f06c7abe16ef863d71a58b0c615b477`, runs unchanged on Node v22.23.5
with its declared pnpm 9.5.0. The installed Vitest version moves from 2.0.3 to
3.2.4. The plan infers 2.1.9 from the original `^2.0.3` constraint; that is a
manifest-based planning estimate, not the installed baseline version.

Both complete `pnpm test` invocations pass 473 tests across 14 files, ESLint,
Prettier and the command's type checks. The frozen inventory separately records
54 static test functions and 60 assertions; parametrized cases account for the
larger runner total. The target scan resolves all 42 Vitest imports with no
at-risk symbol, unresolved use or parse error. No agent repair was needed.

`go` creates subject commit `f165d2c73466366d701af10c9bb842987dfa4aa0` on
`upgrade-anything/vitest@3`. Only `package.json` and `pnpm-lock.yaml` change.
All other direct dependency versions and all original tracked source bytes are
unchanged. The standalone **postcommit gate is verified**, with no anti-cheat
finding/error or redhanded advisory. The original checkout's only untracked
entry is the toolkit's `.upgrade/` state.

## Toolkit bugs exposed

- pnpm defaults to frozen-lockfile mode in CI. The deliberate manifest bump
  therefore failed to install. `go` now explicitly passes
  `pnpm install --no-frozen-lockfile`; its regenerated lockfile is committed.
- pnpm prints relevant installation errors to stdout, while the toolkit retained
  only stderr. Installation failures now retain both captured streams.
- Vitest discovered the raw frozen test copies under
  `.upgrade/baseline/reference/`, running 946 tests instead of 473. New references
  put those files under `reference/node_modules/`, a directory excluded by normal
  Node test discovery. Their SHA-256 validation, symlink checks and 64 MiB bound
  remain active, and legacy direct references still load and reject tampering.

The initial doubled baseline and failed install were retained locally. Before
continuing, the unmodified pending worktree was temporarily moved outside the
original checkout, the original baseline was refreshed with the discovery fix,
and its control gate confirmed exactly 473 tests. The worktree was restored and
the same rung resumed with zero repair rounds. `run.json` and both rendered
reports retain the failed first evaluation and the verified continuation.

Four added offline Rust regressions reproduce the pnpm flag/commit path, stdout
diagnostics, discovery contamination with a hard deleted-test check, and legacy
reference hash validation. No existing test or assertion was removed or weakened.

## Reproduction

From the upgrade-anything repository root, using Node v22.23.5 and Cargo:

```sh
cargo build --offline
git clone --depth 1 --branch v1.5.4 https://github.com/unjs/ufo.git .field/m27-ufo
npm install --prefix .field/m27-tools --cache .field/m27-tools-cache \
  --registry https://registry.npmjs.org --no-audit --no-fund --ignore-scripts \
  --package-lock=false pnpm@9.5.0
export PATH="$PWD/.field/m27-tools/node_modules/.bin:$PATH"
export CI=true
export npm_config_store_dir="$PWD/.field/m27-ufo-store"
export npm_config_cache="$PWD/.field/m27-tools-cache"
export npm_config_registry=https://registry.npmjs.org
pnpm --dir .field/m27-ufo install --frozen-lockfile
target/debug/upgrade-anything plan --repo .field/m27-ufo --only vitest --to vitest@3.2.4 --json
target/debug/upgrade-anything plan --repo .field/m27-ufo --rung vitest@3 --scan --json
target/debug/upgrade-anything freeze --repo .field/m27-ufo --test-cmd 'pnpm test'
target/debug/upgrade-anything gate --repo .field/m27-ufo --json
GIT_AUTHOR_NAME='Upgrade Anything Field Test' GIT_AUTHOR_EMAIL=field@example.invalid \
GIT_COMMITTER_NAME='Upgrade Anything Field Test' GIT_COMMITTER_EMAIL=field@example.invalid \
  target/debug/upgrade-anything go --repo .field/m27-ufo --rung vitest@3 --rounds 0
target/debug/upgrade-anything plan --repo .field/m27-ufo --rung vitest@3 --scan --json
target/debug/upgrade-anything gate --repo .field/m27-ufo \
  --worktree .field/m27-ufo/.upgrade/worktrees/vitest@3 --json
target/debug/upgrade-anything status --repo .field/m27-ufo --json
target/debug/upgrade-anything report --repo .field/m27-ufo --rung vitest@3
target/debug/upgrade-anything report --repo .field/m27-ufo --rung vitest@3 --format html
python3 demo/field/ufo/verify.py
```

A fresh run with the fixed toolkit needs no failed first attempt or refresh.
The saved patch includes the exact resolved pnpm lockfile. Registry resolution
may change future transitive versions; use `upgrade.patch` against the exact
original commit and `pnpm install --frozen-lockfile` for the recorded resolution.
Do not re-freeze while an existing upgrade worktree is discoverable beneath the
original checkout; remove it or temporarily move it first.

## Evidence and limits

`baseline.json`, both gates, the plan, scans, run/status, raw baseline output and
reports preserve the actual observations. `environment-*.json` audit every direct
dependency; `metadata.json` includes original source hashes and the two commits.
`upgrade.patch` is the exact subject diff; `LICENSE` is upstream's MIT license.
`checksums.json` and the offline `verify.py` detect changed evidence files.

This exercises a library's unchanged tests with a new test runner. The library
has no application CLI or HTTP server; no behavior oracle or Node call recording
is claimed. `@vitest/coverage-v8` stays at its original 2.0.3 and its separate
coverage command is not exercised. Node test outcomes are exit/output based
here, not per-test JUnit comparison. pnpm workspaces, other pnpm versions and
other runtimes/platforms remain unverified by this case.
