# http-server: MIME API migration and TAP coverage

M27 field round 22, December 2, 2026. The subject is the public MIT-licensed
[`http-party/http-server`](https://github.com/http-party/http-server) release
`v14.1.1`, commit `af0ac3e4b9bd5fff55337aee32bf37f6116c7b4f`. The selected
dependency rung is **mime 1.6.0 → 2.6.0**. The upgrade uses one ordinary, bounded
OpenCode repair with model `baseline-model`; its exact task and patch are
retained. The original checkout is preserved separately from the worktree.

## Result: needs-review

The normal agent exited zero after migrating `lookup` to `getType`, keeping the
octet-stream fallback, forcing custom definition overrides, and adding the
22-line `load-mime-types.js` helper for the removed file-loading API. It uses the
actual MIME 2 package; no package method is monkeypatched. The manifest and npm
lockfile both select 2.6.0. Only five subject files changed, including that new
helper and the necessary direct-API test migration.

The refreshed control verifies, while resumed go and the independent final gate
both retain **needs-review**: all **400 assertions pass**, all **117 recorded
oracle cases match**, and the nine direct HTTP interactions match exactly.
There are **two soft findings** for the changed file-loader test and its
missing-file assertion. Three ordinary `lookup` → `getType` rewrites are
informational because matching source evidence exists. There are no hard or
advisory findings, assertion removals, changed expectations or gate errors.
No approval override was applied, no second agent ran, and no subject commit
was created. The saved run remains `failed:needs-review`.

The final static inventory records **70 test identities and 245 assertions**;
these are distinct from TAP's 400 executed passing assertions. The final scan
resolves all **18 uses** without parse errors. Both environments retain the
same non-MIME package names/versions. npm relocates the unchanged development
dependency `send`'s MIME 1.6.0 from the old shared root into
`send/node_modules/mime`; the application's root package is MIME 2.6.0.

## Test setup and behavior coverage

The runtime is **Node 18.20.8**, with npm **10.9.9**. The complete frozen command is:

```sh
npm test -- --no-coverage --jobs=1 --timeout=20
```

The old TAP/coverage stack fails on the host's Node 22. Node 18 with coverage
still produces failures in instrumented subprocesses. Disabling coverage retains
the whole suite. Parallel TAP jobs also contend for the suite's fixed ports;
serial execution removes that collision. The final original-version baseline
and independent control both exit zero and report **400 passing assertions**.
No project test script or assertion is changed to establish the baseline.

The five frozen CLI/client targets are help, version, default serving, a custom
MIME-types file and a custom MIME-types object. The three client groups exercise
nine local HTTP interactions: HTML, CSS, JavaScript HEAD, an unknown extension,
gzip, Brotli, a missing path, and both custom MIME paths. Bodies are compared as
base64 with selected content/cache/encoding/length/location headers. Files have
controlled timestamps. A separate HTTP oracle records the root and missing path.
`recording.json` and `recordings/` retain the actual inventory, including the
CLI adapter's inferred examples; generated examples do not add new user scenarios.

`cases.cjs` uses the subject's real server on an ephemeral loopback port.
`cli.cjs` invokes its real CLI with a ten-second subprocess deadline. These
wrappers are outside the subject and are identical for original and upgraded
runs. They do not supply substitute MIME results.

## Toolkit regressions fixed in this round

- TAP/spec failure summaries now prevent a zero-exit wrapper from hiding
  positive `N failing` results.
- Fractional durations in `N passing (555.884ms)` or `(12.45s)` retain runner
  totals; malformed durations remain rejected.
- Conventional TAP `t` assertions are included in inventory and expected-value
  analysis, including `equal`, `same`, `ok`, `error`, `match` and `includes`.
  Assertion removals stay reviewable, and changed expectations stay reviewable.
- Conventional `t.test` and `tap.test` subtests retain test identities, so
  removing a subtest is a hard finding. Unrelated regex/object `.test` methods
  are excluded.

Seven offline regression tests were added without removing or weakening existing
tests. `regressions-before-fix.txt` retains five initial failures;
`subtests-before-fix.txt` retains four failures after adding the nested-test and
`includes` cases. The final freeze was taken again on the unchanged original
after expanding the inventory. Earlier deficient inventory/run records are
retained in `before-tap-subtests/`.

## Failed setup attempts remain visible

`initial-setup/` retains invalid empty client outputs and the interrupted direct
CLI recording attempt; these are not successful behavior evidence. The wrappers
were corrected and all five nonempty outputs checked before the final freeze.
`before-serialized-tests/` retains the parallel baseline that exited one after
`EADDRINUSE` on port 8000, along with its initial run record. A later passing
control did not turn that failing baseline into valid evidence; the unchanged
original was freshly frozen with serialized tests instead.

## Reproduction

From the upgrade-anything repository root, provide Node 18.20.8, npm 10.9.9,
Rust/Cargo and a configured OpenCode provider. Use a fresh ignored field directory:

```sh
cargo build --offline
git clone --depth 1 --branch v14.1.1 https://github.com/http-party/http-server .field/http-server-repro
root="$PWD"
repo="$root/.field/http-server-repro"
tool="$root/target/debug/upgrade-anything"
fixtures="$root/demo/field/http-server"
npm --prefix "$repo" install --no-package-lock --no-audit --no-fund
"$tool" plan --repo "$repo" --only mime --to mime@2.6.0 --json
"$tool" plan --repo "$repo" --rung mime@2 --scan --json
"$tool" freeze --repo "$repo" \
  --test-cmd 'npm test -- --no-coverage --jobs=1 --timeout=20' \
  --cli "node '$fixtures/cli.cjs' help" \
  --cli "node '$fixtures/cli.cjs' version" \
  --cli "node --no-deprecation '$fixtures/cases.cjs' defaults" \
  --cli "node --no-deprecation '$fixtures/cases.cjs' custom-file" \
  --cli "node --no-deprecation '$fixtures/cases.cjs' custom-object" \
  --http "node --no-deprecation bin/http-server '$fixtures/public' -a 127.0.0.1 -p '{port}' -s -c-1"
"$tool" gate --repo "$repo" --json
"$tool" go --repo "$repo" --rung mime@2 --rounds 1 \
  --agent 'timeout --signal=TERM --kill-after=10s 420s opencode run --pure --model baseline-model "Complete the migration in TASK.md; preserve all tests and assertions. Do not commit." --file {task}'
"$tool" gate --repo "$repo" --worktree "$repo/.upgrade/worktrees/mime@2" --json
"$tool" status --repo "$repo" --json
"$tool" report --repo "$repo" --rung mime@2 --format md
"$tool" report --repo "$repo" --rung mime@2 --format html
```

Live registry resolution and model output can change. The saved evidence captures
the actual complete installed-package inventories; compare non-target packages
before relying on a reproduction. The original pre-upgrade scan cannot resolve
the uninstalled MIME 2 API; the installed-target task records all 19 uses resolved
and identifies the removed `lookup`/`load` APIs.

Verify the saved evidence without network access or dependency installation:

```sh
python3 demo/field/http-server/verify.py
```

Coverage is bounded by these cases, Node 18, and the full suite with coverage
instrumentation disabled. Node 22 and the declared oldest Node version are not
verified. Static TAP inventory recognizes conventional receivers, not arbitrary
aliases or generated tests. No Python call oracle applies to this Node subject.
Raw provider output and generated oracle projects stay in ignored local storage;
the export retains source hashes, exact patch/task, command exits, environments,
reports, recordings, the upstream license and checksums.
`TASK.md` and `upgrade.diff` preserve their raw trailing whitespace, including
the captured exception tail and unified-diff context lines.
