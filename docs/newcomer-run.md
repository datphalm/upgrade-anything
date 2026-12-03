# Newcomer dry run

M34, 2026-12-01, Linux x64. The final clean run took **3m50.0s including
downloads**: 2m53.8s for a new Cargo installation, 0.7s to pack/install the npm
wrapper, and 55.6s for the sample workflow, including a real OpenCode repair.
Both `go` and a fresh `gate` returned `verified`. This is an agent's rehearsal;
the independent newcomer launch requirement stays unchecked.

## Isolation and prerequisites

Each attempt started in newly created, empty HOME and working directories under
`/tmp/opencode/`. Commands ran through `env -i`, with only the
native stable Rust toolchain bin directory and `/usr/bin:/bin` on the initial
PATH. Installed CLI paths were added exactly as the README describes.
`CARGO_TARGET_DIR` and `TMPDIR` pointed inside that attempt's directories: no
existing toolkit `target/`, Cargo/npm cache, home configuration, test fixture
script, or demo script was reused. Rust 1.100.1, Cargo 1.100.1, Node 22.23.5,
npm 10.9.9, Git, a linker/C compiler, and OpenCode 1.19.6 were available as
machine prerequisites. Installation/compiler time is included, not subtracted.

The selected provider/model was `baseline-model`. A fresh public provider
configuration was supplied to OpenCode through `OPENCODE_CONFIG`; its API-key
setting was the reference `{env:PROVIDER_API_KEY}`, never a stored credential.
Only the agent workflow received the existing credential through its environment;
it was never printed or written. `opencode models provider` confirmed the model
before the final workflow. A fresh `opencode run` process loaded the settings.
Provider registration/login is a prerequisite explicitly stated in the README;
the rehearsal did not reuse the existing HOME or claim an anonymous agent works.

Source files were read from the checkout to install Cargo and copy the sample
and npm package. Tarball packing used `--ignore-scripts` and copied the root
licenses explicitly, so it did not execute this checkout's prepack script.
The installed npm launcher and its native binary were used for the sample flow.

## Stumbles and fixes

The original README had `cargo build --release`, a demo script, and commands for
an unspecified existing project. It lacked a Cargo install command, sample
project, concrete agent invocation, explicit gate invocation and Git identity
setup. These omissions were found during the initial read, before a timed run.
The quick start now supplies a self-contained Meow 9→10 sample, PATH setup,
both installation routes, local Git identity, and a standalone gate command.

The unpublished npm wrapper could not install normally: it has an `OWNER`
repository placeholder and no release asset to download. Added the explicit
`UPGRADE_ANYTHING_BINARY` option for a trusted local build, with two offline
installer regressions. Unset, the installer still requires the exact release's
SHA-256-verified download; existing checksum/platform tests are unchanged.
The tarball installed successfully in all three fresh homes.

| Attempt | Commands reached and timing | Result and correction |
| --- | --- | --- |
| 1 | Cargo install 2m43.4s; npm pack/install 0.9s; sample setup/plan/freeze/go 5.0s | `opencode run --model baseline-model --file {task}` failed: “You must provide a message or a command.” Added the positional repair prompt to the README. |
| 2 | Fresh Cargo install 2m43.2s; npm pack/install 0.9s; sample setup/plan/freeze/go 5.6s | OpenCode reported “Model not found” in its empty HOME. The README now requires provider/login setup and `opencode models` before `go`. |
| 2 diagnostic continuation | Registered the public provider settings, confirmed `opencode models provider`, then `go --resume --rung meow@10 --rounds 2` with the corrected prompt: 2m14.1s | One real repair round verified and committed `93431a8`; a fresh JSON gate verified. This continuation is diagnostic, not the clean repeat. A 240s process deadline bounded this diagnostic agent command. |
| 3 | New empty HOME/work/cache/target directories; complete commands below: 3m50.0s | Clean: one real repair round, `go` verified, standalone gate verified, no test changes or anti-cheat findings. |

The first ad hoc timing harness omitted the README's PATH export and therefore
could not locate the installed binary. That was an instrumentation error, not
a product stumble; its partial sample was removed before attempt 1's complete
workflow. An initial `npm test` invocation from the toolkit root was likewise
corrected to the npm subdirectory; it is not a newcomer command.

## Final run: every workflow command

`CHECKOUT` below is the actual source path
`/work/upgrade-anything`; `<clean-home>` and `<clean-work>` denote the new
attempt-3 directories. The shell wrapper used:

```sh
env -i HOME=<clean-home> PATH=<native-rust-bin>:/usr/bin:/bin \
  CARGO_TARGET_DIR=<clean-home>/cargo-target TMPDIR=<clean-work> sh
```

The credential and the public `OPENCODE_CONFIG` path were passed privately only
to the agent workflow shell. No full environment or agent request was logged.
Wall times came from the shell's `time` instrumentation; Cargo's progress output
was suppressed with `--quiet`. These are the README commands, with the checkout
and configured model substituted:

```sh
set -e
cargo install --locked --path /work/upgrade-anything
export PATH="$HOME/.cargo/bin:$PATH"
upgrade-anything --help

npm_package="$(mktemp -d)"
cp -R /work/upgrade-anything/npm/. "$npm_package/"
cp /work/upgrade-anything/LICENSE-MIT /work/upgrade-anything/LICENSE-APACHE "$npm_package/"
npm pack --ignore-scripts --pack-destination "$npm_package" "$npm_package"
UPGRADE_ANYTHING_BINARY="$(command -v upgrade-anything)" npm install --global --prefix "$HOME/.local" "$npm_package/upgrade-anything-0.1.0.tgz"
rm -rf "$npm_package"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
upgrade-anything --version

opencode models provider
CHECKOUT=/work/upgrade-anything
sample="$(mktemp -d)"
cp -R "$CHECKOUT/examples/newcomer/." "$sample/"
cd "$sample"
git init -b main
git add .
git config user.name Newcomer
git config user.email newcomer@example.invalid
git commit -m "Start sample"
npm ci
upgrade-anything plan --only meow --to meow@10.1.5
upgrade-anything freeze --test-cmd "npm test"
upgrade-anything go --rung meow@10 --agent 'opencode run --model baseline-model "Repair the upgrade, preserve tests, and run the frozen test command." --file {task}' --rounds 2
upgrade-anything gate --worktree .upgrade/worktrees/meow@10
```

| Command/group | Wall time | Observed result |
| --- | ---: | --- |
| `cargo install --locked --path …` | 173.798s | Built and installed 0.1.0 with a new target/cache. |
| npm staging, `npm pack`, global tarball install, version check | 0.665s | Nine-file tarball; launcher prints `upgrade-anything 0.1.0`. |
| `opencode models provider` | 1.422s | Selected real model available. |
| Sample copy, Git initialization/config/add/commit, shell overhead | 0.024s | Initial sample commit `a6f24de`; no inherited identity/config. |
| `npm ci` | 0.767s | 61 packages installed, audit clean. |
| `upgrade-anything plan --only meow --to meow@10.1.5` | 0.421s | One rung: Meow 9.0.0→10.1.5. |
| `upgrade-anything freeze --test-cmd "npm test"` | 0.275s | Original single test passes; baseline exit 0. |
| `upgrade-anything go … --rounds 2` | 52.349s | Initial regression; one actual agent repair; verified commit `db675fc`. |
| `upgrade-anything gate --worktree .upgrade/worktrees/meow@10` | 0.293s | Fresh postcommit gate verified, test exit 0, zero findings/errors. |
| **Measured install/workflow total** | **230.014s** | **Below ten minutes, even including downloads.** |

Human editing pauses between attempts are excluded. The recorded total sums the
measured installation and workflow processes; this is not a claim about a
first-time human's reading speed or provider signup time. Live model response
times and future registry resolutions can differ.

## Result audit and cleanup

After the timed flow, `git diff main...upgrade-anything/meow@10 -- test/cli.test.js`
was empty and the original sample `git status --short` was empty. The upgraded
branch changed only `cli.js`, `package.json`, and `package-lock.json`. Its code
repair was the required options argument:

```js
`, {
  importMeta: import.meta,
});
```

An additional `gate --json` audit confirmed schema `upgrade-anything/gate@1`,
verdict `verified`, test status `passed`, baseline/current exits 0, clean
anti-cheat with zero findings/errors, and one passing test through Node's built-in
runner (`npm test` runs `node --test` in the sample's `package.json`). No behavior
oracle was requested. `redhanded` was unavailable and remained advisory.
The saved run has two evaluations: initial `regression` and round-1 `verified`.
The Cargo binary and npm-installed native binary had identical SHA-256:
`b8a9c5f07841dbc7c47d24bf13547c018110eebf2da1604b5ef6825123d027f3`.

After recording those observations, the sample/worktree and all three temporary
homes, build directories, caches, staged packages and provider configurations
were removed. No global configuration was changed, and nothing was published.
This dry run does not complete the hosted-CI/release-download launch requirement
or the independently conducted newcomer requirement.
