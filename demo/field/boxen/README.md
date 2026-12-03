# Boxen / string-width field evidence

M27 field round 17, December 1, 2026. The public MIT-licensed
`sindresorhus/boxen` release `v7.1.1`, commit
`bbebe45d9aa8f2fd63448150b1ce804ce926e5a6`, upgrades installed string-width
**5.1.2 → 6.1.0** using **Node 22.23.5 / npm 10.9.9**.

The final `go` and fresh postcommit gate are **verified**: the unchanged
`npm test` command runs XO lint, all **84 AVA tests**, and tsd type checks;
all **six exact rendering cases** match. No repair agent runs. Subject commit
`bc209c5` changes only the selected version in `package.json`.

## Reproduction

Run from this toolkit's root with Cargo, Git, Node, and npm available:

```sh
cargo build --offline
git clone --depth 1 --branch v7.1.1 https://github.com/sindresorhus/boxen.git .field/boxen-repro
npm install --prefix .field/boxen-repro --package-lock=false --no-audit --no-fund
npm test --prefix .field/boxen-repro
target/debug/upgrade-anything plan --repo .field/boxen-repro \
  --only string-width --to string-width@6.1.0 --json
target/debug/upgrade-anything plan --repo .field/boxen-repro \
  --rung string-width@6 --scan --json
```

Freeze with the following absolute-path clients, replacing `<evidence>` with
the absolute path to `demo/field/boxen`:

```sh
target/debug/upgrade-anything freeze --repo .field/boxen-repro --test-cmd 'npm test' \
  --cli 'node <evidence>/cases.mjs ascii' \
  --cli 'node <evidence>/cases.mjs wide' \
  --cli 'node <evidence>/cases.mjs combining' \
  --cli 'node <evidence>/cases.mjs emoji' \
  --cli 'node <evidence>/cases.mjs ansi' \
  --cli 'node <evidence>/cases.mjs wrapping'
target/debug/upgrade-anything gate --repo .field/boxen-repro --json
target/debug/upgrade-anything go --repo .field/boxen-repro --rung string-width@6
target/debug/upgrade-anything gate --repo .field/boxen-repro \
  --worktree .field/boxen-repro/.upgrade/worktrees/string-width@6 --json
target/debug/upgrade-anything plan --repo .field/boxen-repro \
  --rung string-width@6 --scan --json
target/debug/upgrade-anything status --repo .field/boxen-repro --json
target/debug/upgrade-anything report --repo .field/boxen-repro \
  --rung string-width@6 --format md
target/debug/upgrade-anything report --repo .field/boxen-repro \
  --rung string-width@6 --format html
python3 demo/field/boxen/verify.py
```

The subject's `.npmrc` disables lockfile generation. Future registry installs
can resolve different support versions; both complete installed-package
inventories are retained. Only the selected string-width and its emoji-regex
dependency change versions; nested copies of the original versions move to
their dependent packages. No unrelated installed package version changes.
Git needs a local commit identity; the recorded run supplied a synthetic
identity per process without changing global configuration.

## Discovered defects and controls

The first successful run omitted AVA totals in JSON. `before-ava-fix/`
retains that real run and gate, with null counts. Four new offline tests failed
before the fix; `ava-before-fix.txt` retains the failures. The corrected
parser reports passed totals plus known failures, skips, and todo tests;
duplicate, overflowing, malformed, and incomplete totals remain unknown.
AVA failures cannot be hidden by a wrapper that exits zero. Five added tests
cover parsing and gate integration. The first subject branch is retained
locally as `field/before-ava-count-fix`; the final upgrade was repeated from
the unchanged original release with the rebuilt binary.

The evidence audit then found that conventional AVA `t` assertions were
missing from the inventory, and external snapshot data was unprotected.
Five more tests cover assertion counts, removed assertions, expected-value
edits, assertion `.skip` hard findings, binary snapshot edits/deletions,
unchanged inputs, and literal/comment guards. Four initially failed;
`assertions-before-fix.txt` preserves that result. The original version was
forcibly re-frozen after the fixes, then its unchanged control and the existing
upgraded branch were gated again. `before-ava-inventory-fix/` retains the
preceding baseline and results. The final baseline inventories **84 tests,
95 assertions, and 22 external snapshot/report files** across 33 files.
Neither subject branch required a source or test repair.

`source-before.json` and `source-after.json` match exactly. The upgraded
tracked-file hashes differ only for `package.json`, including unchanged
snapshot bytes and `index.test-d.ts`. Behavior clients check real output at
60 columns: ASCII boxes, CJK characters, combining marks, joined/flag emoji,
ANSI text, and wrapping/title alignment. Successful baseline stdout, empty
stderr, and exit zero are checked against each frozen recording and the
direct upgraded run. No normalization is applied.

## Evidence and limits

The bundle contains the plan, before/after scans, fresh baseline/control,
run/status/gate, Markdown/HTML reports, exact patch, all six recordings,
exact behavior comparisons, installed dependencies, original/upgraded file
hashes, command timings/exits, upstream license, failure reproductions,
and a checksum-backed offline verifier. Raw provider logs and environment
variables are excluded. Generated dependencies and the finished worktree
are removed after committing the evidence; source and both branches remain.

The scan resolves one default import; it does not enumerate every call site.
AVA assertions currently recognize the conventional `t` receiver, not arbitrary
aliases or computed/dynamic methods. Snapshot data in `snapshots/` and
`__snapshots__/` is compared by hash; binary changes require reviewing the
actual patch, and older baselines need a fresh original-version freeze for
this coverage. This is static analysis, not proof against all test rewrites.
The subject's NYC output reports zero coverage on this runtime, so only test
execution and snapshot/oracle results are claimed. Boxen's declared Node 14
floor is unchanged; string-width 6 requires Node 16, and this round verifies
only Node 22. TTY interaction, other terminal sizes, all Unicode sequences,
HTTP, Python calls, other runtimes, and other platforms remain unverified.
