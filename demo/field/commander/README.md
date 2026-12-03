# Commander.js: Node 18 to 20 with exact CLI replay

Run date: 2026-12-01. Public MIT-licensed `tj/commander.js` v12.1.0, original
commit `970ecae402b253de691e6a9066fea22f38fe7431`, runs its unchanged test suite
on Node **18.20.8 → 20.20.0**. The release declares `engines.node >=18`; the
plan selects `node@20` with those exact from/to versions. This field round
exercises externally supplied Node runtimes, using repository-local npm
`node-linux-x64` packages rather than a global installation.

All **1,112 Jest tests across 102 suites**, the full `check:type:ts` command
(`tsd` and `tsc`), and the separate ESM import smoke test pass before and after.
The frozen command expands the original `npm test` script to add Jest's
`--runInBand`, avoiding host-dependent worker counts, and includes `test-esm`.
No subject script, test, configuration, or expected value was edited.

Both the unchanged control and the fresh postcommit gate are **verified**,
with no anti-cheat findings/errors or advisory findings. `go --rounds 0`
needs no agent repair and commits `9d98a764ab4e89c64f0ba6f57861aaaea532bb74`
on `upgrade-anything/node@20`. The exact patch changes only `engines.node`
in `package.json` and the root lockfile entry. Direct dependencies, every
locked dependency version, and all installed versions match across runtimes.
The original checkout's HEAD and every tracked byte are unchanged.

## Five exact CLI cases

The release's own `examples/string-util.js` resolves the local Commander
package through its self-reference. Each invocation records one replay case:

| Invocation after `node examples/string-util.js` | Observed result on both versions |
| --- | --- |
| `--help` | Identical command usage, descriptions, options and subcommands |
| `--version` | `0.8.0` plus newline, the example's own declared version |
| `help split` | Identical argument, option and default-value help |
| `split --first a,b,c` | `[ 'a' ]` plus newline |
| `join --separator : red green blue` | `red:green:blue` plus newline |

All five replay targets and all five independent stdout/stderr/exit comparisons
match exactly. The saved behavior JSON contains the complete outputs.

## Reproduction

From the upgrade-anything repository root on Linux x64, with Cargo, npm and
a development Node installation available:

```sh
cargo build --offline
mkdir -p .field
git clone --depth 1 --branch v12.1.0 https://github.com/tj/commander.js.git .field/m27-commander
npm install --prefix .field/m27-node18-tools --cache .field/m27-commander-npm-cache \
  --registry https://registry.npmjs.org --ignore-scripts --no-audit --no-fund \
  --package-lock=false node-linux-x64@18.20.8
npm install --prefix .field/m27-node20-tools --cache .field/m27-commander-npm-cache \
  --registry https://registry.npmjs.org --ignore-scripts --no-audit --no-fund \
  --package-lock=false node-linux-x64@20.20.0
export npm_config_cache="$PWD/.field/m27-commander-npm-cache"
export npm_config_registry=https://registry.npmjs.org
export npm_config_audit=false npm_config_fund=false CI=true
npm ci --prefix .field/m27-commander --ignore-scripts
export PATH="$PWD/.field/m27-node18-tools/node_modules/node-linux-x64/bin:$PATH"
target/debug/upgrade-anything plan --repo .field/m27-commander --only node --to node@20.20.0 --json
target/debug/upgrade-anything plan --repo .field/m27-commander --rung node@20 --scan --json
# Runtime scanning exits 1: runtime rungs have no package usage scan.
target/debug/upgrade-anything freeze --repo .field/m27-commander \
  --test-cmd 'npm exec --offline -- jest --runInBand && npm run check:type:ts && npm run test-esm' \
  --cli 'node examples/string-util.js --help' \
  --cli 'node examples/string-util.js --version' \
  --cli 'node examples/string-util.js help split' \
  --cli 'node examples/string-util.js split --first a,b,c' \
  --cli 'node examples/string-util.js join --separator : red green blue'
target/debug/upgrade-anything gate --repo .field/m27-commander --json
export PATH="$PWD/.field/m27-node20-tools/node_modules/node-linux-x64/bin:$PATH"
GIT_AUTHOR_NAME='Upgrade Anything Field Test' GIT_AUTHOR_EMAIL=field@example.invalid \
GIT_COMMITTER_NAME='Upgrade Anything Field Test' GIT_COMMITTER_EMAIL=field@example.invalid \
  target/debug/upgrade-anything go --repo .field/m27-commander --rung node@20 --rounds 0
target/debug/upgrade-anything gate --repo .field/m27-commander \
  --worktree .field/m27-commander/.upgrade/worktrees/node@20 --json
target/debug/upgrade-anything status --repo .field/m27-commander --json
target/debug/upgrade-anything report --repo .field/m27-commander --rung node@20
target/debug/upgrade-anything report --repo .field/m27-commander --rung node@20 --format html
python3 demo/field/commander/verify.py
```

The scan command's explicit rejection is expected for a runtime rung, so
continue with freeze after inspecting it. A shell using `set -e` needs to
handle that command's exit 1. Do not freeze with an upgraded worktree still
discoverable underneath the original checkout.

## Evidence and limits

`plan.json`, `baseline.json`, the control/final gates, saved run/status and
both rendered reports preserve the full workflow. `commands.json` records
each exit code and elapsed time. `original-tracked.json`, `metadata.json`,
the installed/locked dependency audits and `upgrade.patch` capture source
and environment parity. The upstream MIT license is included. The offline
`verify.py` checks the evidence and SHA-256 manifest without installing Node.

No upgrade-anything bug or source change was needed, no dependency was added
to the toolkit, and no gate rule was altered. Node runtime provisioning
remains external; this verifies a caller supplying both exact runtimes on
PATH, not automated downloads by upgrade-anything. The Linux x64 binaries
come from the npm registry and are field tooling only. Per-test Node JUnit
outcomes, other platforms, further runtime rungs, HTTP behavior and Python
call recording are not covered. The full lint/format/check:type:js commands
are outside the frozen `npm test` equivalent and are not claimed as verified.
