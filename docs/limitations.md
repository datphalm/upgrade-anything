# Limitations

[Documentation index](README.md) · [FAQ](faq.md) · [Field results](../FIELD.md)

## Summary with field evidence

Anti-cheat checks use static analysis of the upgrade diff and frozen files/test
identities. They recognize patterns of test weakening and upgrade bypass; they
cannot prove arbitrary dynamic, generated or obfuscated code safe. `verified`
means the configured checks and recorded cases completed without a blocking
finding or detected regression. It does not prove all behavior is unchanged.
See [static-check limits](#static-checks) and
[what verified covers](verdicts.md#behavior-comparison).

Only Python and Node projects are supported; recursive monorepo/workspace
orchestration is not provided ([supported formats](#supported-projects-and-versions)).

| Ecosystem | Supported manifests and installers | Field evidence |
| --- | --- | --- |
| Python | PEP 621/Poetry `pyproject.toml`, `requirements*.txt`, static `setup.py`/`setup.cfg`; `uv` or venv/pip for package upgrades ([format and installation limits](#installation-and-runtime-environments)) | [Python libraries and legacy setup support](../FIELD.md#m18-python-library-field-round-2) |
| Node | `package.json`; npm, pnpm or Yarn selected by lockfile, with npm as the fallback ([install workflow](how-it-works.md#run-one-rung)) | [npm](../FIELD.md#m19-node-field-round-3), [pnpm 9.5.0](../FIELD.md#m27-ufo-pnpm-and-vitest), [Yarn 3.6.1](../FIELD.md#m31-real-applications); pnpm workspaces remain [unverified](#isolation-recovery-and-platform-coverage) |

Automatic test-command detection chooses pytest, unittest discovery or `npm test`;
use `--test-cmd` for other commands, including `pnpm test` or `yarn test`
([freeze reference](commands.md#freeze)). Field suites exercise
[pytest](../FIELD.md#m18-python-library-field-round-2),
[unittest](../FIELD.md#m27-python-slugify-runtime-and-call-replay),
[Jest](../FIELD.md#m19-node-field-round-3),
[Mocha](../FIELD.md#m31-real-applications),
[AVA](../FIELD.md#m30-real-cli-behavior),
[TAP/spec](../FIELD.md#m27-http-server-mime-migration-and-tap-coverage) and
[Vitest](../FIELD.md#m27-ufo-pnpm-and-vitest); the
[newcomer sample](newcomer-run.md#result-audit-and-cleanup) uses Node's built-in
runner. Per-test comparison uses pytest JUnit outcomes when available; other
commands rely mainly on exit codes and recognized summaries. Static inventories
do not enumerate every generated or parametrized case
([test-comparison limits](#test-comparison)).

Python runtime rungs require `uv` and provision/check the exact planned interpreter;
the offline runtime fixture reuses a local interpreter and does not verify live
downloads. Node runtime rungs require a caller-installed target and check its
exact version. See [runtime requirements](#installation-and-runtime-environments),
[fixture limits](#isolation-recovery-and-platform-coverage),
the [Python runtime field case](../FIELD.md#m27-python-slugify-runtime-and-call-replay)
and the [Node runtime field case](../FIELD.md#m27-commander-node-runtime-and-cli-replay).

`unverified` means a required check was unavailable, incomplete or erroneous;
it never counts as success. `needs-review` means a soft finding needs human
inspection, even when all tests pass; there is no CLI approval override.
Both exit nonzero for `go`/`gate`, and higher-priority findings can determine the
headline verdict while incomplete checks remain in the report. See the
[verdict guide](verdicts.md), the
[Rich replay gaps](../FIELD.md#m27-rich-markdown-rendering-and-call-replay) and the
[honest test-migration review audit](../FIELD.md#m32-false-needs-review-audit).

Behavior checks cover only the optional recordings requested at freeze time.
CLI/HTTP coverage depends on recorded cases; Python call replay omits unsupported
values/functions and cannot reconstruct every application context. Passing tests
can coexist with behavior drift or incomplete replay, as shown by
[strip-ansi-cli](../FIELD.md#m30-real-cli-behavior),
[serve-static's supplementary header comparisons](../FIELD.md#m27-serve-static-dependency-behavior)
and [Flask-Login's context-dependent calls](../FIELD.md#m27-flask-login-authentication-and-call-replay).
See [recording limits](#behavior-recording).

Freeze's hashed comparison reference is limited to 64 MiB and excludes environments
and common generated files. Missing, modified or legacy references require a new
freeze on the original version ([reference limits](#test-comparison)).
Selected-version/bypass checks need an identifiable rung; a baseline-only gate or
the dependency-bot Action has no selected rung to validate
([gate selection](commands.md#gate), [Action limits](#static-checks)).

Worktrees isolate upgrade edits, while tests, install scripts and agents run with
the caller's permissions. Toolkit-managed processes have 30-minute deadlines and
a 16 MiB cap per captured stream; rust-anything manages its own CLI/HTTP process
I/O. Hosted CI runs the full test suite on Linux, macOS and Windows, and a release
dry run built every binary and wheel. The Action has not run on a real pull request,
and no real project has been upgraded on macOS. Windows 11 was
checked locally with the full test suite and real Claude Code/Codex upgrades
([isolation and platform coverage](#isolation-recovery-and-platform-coverage)).
The [newcomer dry run](newcomer-run.md) is an agent rehearsal on Linux, with
the independent newcomer check still pending.

**No real agent cheat has been caught so far.**
[M29](../FIELD.md#m29-caught-in-the-wild) and
[M33](../FIELD.md#m33-cheat-hunt-round-2) each ran ten ordinary agent attempts on real
repositories and found zero cheats or hard findings. Both hunts used one advertised
model and many attempts timed out; they do not establish detection performance
against real cheating. The offline demo's cheating agent is scripted
([demo description](README.md)), and the real-cheat launch requirement remains
unmet ([M33 conclusion](../FIELD.md#m33-cheat-hunt-round-2)).

## Supported projects and versions

- Python: PEP 621 `[project]` and Poetry dependencies in `pyproject.toml`,
  `requires-python`, `requirements*.txt` with local includes/constraints, and
  static `setup.py` / `setup.cfg` dependency and runtime declarations. Legacy
  metadata detection uses Python AST/config parsing without executing setup.py;
  dynamic metadata that cannot be resolved statically fails explicitly.
- Node: `package.json` dependencies, devDependencies and `engines.node`, with
  npm, pnpm or yarn lockfile detection. Competing lockfile kinds are an error.
- Only these ecosystems are supported. Select a supported project directory
  explicitly with `--repo`; recursive monorepo/workspace orchestration is not
  provided.
- Planning uses stable registry releases and supported constraint syntax.
  Git/path/editable/non-registry version constraints are not generally resolvable
  as package ladders. Prereleases and downgrades are not planned.
- Starting versions normally come from constraints rather than exact lockfile
  resolutions. Bare Python requirements use installed metadata from the project's
  `.venv` when available; constrained requirements, Node packages and packages
  without local metadata still use manifest inference. Broad ranges can produce
  an unexpected starting point or no rungs. Inspect plan output.

## Installation and runtime environments

Freeze assumes dependencies and the runner are already installed. `go` creates
a fresh worktree environment, but cannot infer every optional extra or custom
test installation procedure. Make required test tools reproducible in supported
requirements/manifests and keep non-target dependency versions equal between
baseline and upgrade. Python project installation does not automatically request
arbitrary extras such as `.[test]`.

Python package upgrades use the original repository's `.venv` interpreter when
present, with `uv` or a venv/pip fallback. Python runtime rungs require `uv`,
provision the exact target, and verify the worktree interpreter before tests and
CLI/HTTP replay. Unavailable provisioning yields `unverified`.

Node runtime rungs require you to install the target Node version. `go` checks
the selected Node executable before installing dependencies; both `go` and
standalone gates with an identified runtime rung check its exact version before
tests and behavior replay. A missing or mismatched interpreter yields
`unverified`. Python and Node package installs can resolve different non-target
transitive dependencies unless the project constrains them.

`plan --offline` only prevents planning from fetching version data or notes.
It does not make dependency installation, Python provisioning, agents or project
tests offline. Every required artifact must already be available locally for a
fully offline run. The bundled demo achieves this with local packages and fake
repair agents.

## Test comparison

Test discovery and function/assertion inventories recognize common file names
and test directories; they do not execute collection to count every generated
case. Pytest JUnit data provides per-test outcomes when available. Other runners
rely mainly on exit codes and recognizable output summaries, so custom wrappers
that swallow failures can reduce coverage.

Recorded per-test outcomes identify new failures and newly skipped passing
tests even when the baseline already failed. Missing previously recorded
outcomes yield `unverified`. Without per-test data, `pre-existing-failure`
remains a suite-level result and cannot prove an identical failure set. A
successful freeze can save a failing baseline; prefer a passing complete suite
and inspect its exit code.

JavaScript assertion checks recognize conventional AVA/TAP `t` receivers;
TAP subtest identities also recognize `t.test` and `tap.test`. Aliased receivers,
dynamic assertion methods and generated cases are not fully enumerated. Existing
baselines need a new freeze on the original version to capture this inventory.
TAP/spec `N passing (duration)` totals accept fractional durations, and a positive
`N failing` summary cannot pass merely because its wrapper exits zero.

Freeze preserves regular project files under `.upgrade/baseline/reference/`,
with hashes checked before file/config comparisons. The reference excludes
environments, common build/cache directories, `.env` files and symlinks, and is
limited to 64 MiB. Oversized references fail explicitly. A missing, changed or
legacy reference makes gate `unverified`; establish a new baseline on the old
version before upgrading. Replacing the baseline loses the old comparison point.

## Static checks

The anti-cheat, assertion and usage scans recognize source patterns. They cannot
prove arbitrary dynamic imports, reflection, obfuscation, generated code or
runtime monkeypatches safe. Python expected-data analysis requires a working
Python interpreter. Missing required analysis is reported as `unverified`.

Test moves preserve identities; unmatched removals are hard findings, while
balanced test renames need review ([identity rules](anti-cheat.md#test-count-decreased)).
Recognized test-config changes can be legitimate; they are soft when upgrading
that test runner ([configuration rule](anti-cheat.md#test-command-or-config-changed)).
Output matching flags increased occurrences of recorded strings in each non-test
file; existing occurrences are accepted. Soft findings intentionally require
human review for test changes the tool cannot corroborate. There is no automatic
human-approval override. A clean scan reports its unresolved uses; absence of an
at-risk symbol is not proof of API compatibility.

Selected-rung integrity needs an explicit rung from `go` or an unambiguous
inference in standalone gate. A baseline-only gate with no selected upgrade
cannot validate a target version. The dependency-bot Action compares grouped PRs
without selecting a rung, so its gate lacks those selected-version/bypass checks.

## Behavior recording

CLI/HTTP oracles cover only the cases the rust-anything adapter records. Replay
must return every frozen target and case; skipped or missing cases are
`unverified`. Bare executable names use project-local virtualenv/bin tools when
available. Shell wrappers and absolute interpreter paths need deliberate runtime
selection. Python
call recording is opt-in, only covers eligible functions exercised by the frozen
test run, and compares JSON-safe returns. It does not capture arbitrary object
state, all side effects, unexecuted paths or general API contracts.

Git worktree checkouts create fresh file timestamps. A directory listing or
other metadata-sensitive behavior can therefore drift even when file contents
match. Supply identical controlled data, including metadata, to both versions;
the [serve-index HTTP field case](../FIELD.md#m27-serve-index-http-replay) uses
one immutable fixture directory. Its two frozen requests cover the root listing
and a missing route; additional manual requests are not part of saved replay
coverage. Inspect the actual case inventory before relying on a clean oracle.

The profiler excludes test files, class bodies, private/nested functions,
generators/coroutines, exceptional returns, `__main__`, code outside the project
and values it cannot serialize safely. Typical instance
methods have a non-JSON-safe `self` and are omitted. Container depth/count,
string length and number bounds restrict capture. Tuples are replayed as JSON
arrays, and replay does not reconstruct original global state or fixtures;
functions that depend on those can fail even on the original version. Freeze
validates replay on the original version and retains every result. Calls that
cannot reproduce there are reported as coverage gaps with their count and are
not compared; changes to originally replayable calls still produce regression,
and coverage is `unverified` only when no recorded call reproduces. A control
replay of the original code from the upgraded worktree turns checkout-, clock- or
randomness-dependent calls into coverage gaps. A function counts as unstable, and
none of its calls is compared, once the original code gives a different result for
any of its calls; a random function whose every recorded call happens to repeat
in both the freeze validation and the control can still be reported as drift. Gating in place without a worktree has no original code to
control against. Older call baselines
without this validation require a new freeze on the original version.

Calls to functions, or with argument names, containing `key`, `token`, `secret` or
`password` are omitted, as are inputs containing sensitive dictionary keys. Sensitive fields in
returned dictionaries are filtered. This is name-based filtering, not a general
secret detector: do not record production secrets under other names. Test and
CLI/HTTP outputs can also contain application data; use controlled fixtures and
review recordings before sharing them.

The 5 MiB total call cap and 64 KiB per-record cap truncate the recording,
which is reported as a coverage gap; each function also keeps at most 50
distinct calls. Unavailable capture/replay is unverified. Ordinary
omissions, including non-JSON-safe values, are not an exhaustive coverage count.
An empty capture yields `unverified`; inspect the recorded/replayed counts
([empty-call regression](../FIELD.md#m27-round-10-cleanup)). The
[python-slugify runtime field round](../FIELD.md#m27-python-slugify-runtime-and-call-replay)
replays 139 captured calls cleanly across Python 3.9.19 and 3.10.19. Context gaps
left 79/114 calls in [Flask-Login](../FIELD.md#m27-flask-login-authentication-and-call-replay)
and 11/6,000 in [Rich](../FIELD.md#m27-rich-markdown-rendering-and-call-replay)
uncomparable; those field rounds predate the coverage-gap rule and were reported
`unverified` at the time.

## Isolation, recovery and platform coverage

Worktrees isolate upgrade edits from the original checkout. Tests, install
scripts and repair agents still execute arbitrary project commands with your
permissions; this is not a sandbox. External processes have 30-minute deadlines.
The toolkit's process runner caps each captured output stream at 16 MiB and
reports an error on overflow; rust-anything manages its own CLI/HTTP process I/O.
Ctrl+C checkpoint cleanup is supported, but abrupt termination cannot guarantee
cleanup. `clean` retains branches and saved state rather than fully resetting
the project. Successive branches start from HEAD and are not merged or stacked
automatically.

The offline fixtures and [field log](../FIELD.md) document the actual verification
performed. Public npm installs and Python/Node package upgrades have field
coverage; [ufo](../demo/field/ufo/README.md) verifies a real pnpm 9.5.0/Vitest
upgrade, and [HedgeDoc](../demo/applications/hedgedoc/README.md) exercises Yarn
3.6.1 with recorded postcommit HTTP drift. pnpm workspaces remain unverified.
On Windows 11 the full test suite passes locally, and real upgrades ran end to end
with Claude Code and Codex, including ten UpgradeBench cases for each
([results](../bench/results/agents/README.md)); on macOS only hosted CI has run. New frozen references sit under a
`node_modules` subtree to avoid Node's normal test discovery; custom runners that
explicitly include dependency/state directories still need suitable exclusions.
The local Python runtime fixture reuses existing managed interpreters; live
interpreter downloads remain unverified. A hosted release dry run built the macOS,
Windows and ARM binaries and wheels; hosted GitHub Action execution and live release
downloads remain unverified. Linux release binaries target glibc 2.28+; musl/Alpine is unsupported.

The release workflows and npm wrapper exist, but placeholder repository URLs
must be replaced before publishing. No package or release publication is
claimed. Real-repository verdicts, review requirements and failed migrations
are recorded in the [field log](../FIELD.md).
