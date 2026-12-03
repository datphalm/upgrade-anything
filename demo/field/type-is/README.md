# type-is / mime-types 3 field evidence

M27 round 13, December 1, 2026. Public MIT-licensed `jshttp/type-is` release
`1.6.18`, commit `bfebe3d4ac312debccb7dbbc79242e2581dea5f0`, upgrading installed
`mime-types` **2.1.35 → 3.0.2** on Node **22.23.5**, npm **10.9.9**.

The final standalone gate is **verified**: the 38 original tests remain unchanged,
eight agent-added tests pass, lint passes, and all six exact behavior cases match.
The corrected `go` attempt remains **failed:unverified** because the ordinary
OpenCode repair agent hit its 300-second deadline. The corrected run created no
subject upgrade commit. The saved status and reports describe that run; `gate.json`
contains the fresh result and does not retroactively change the run state.

## What the run found

The original suite passes even with the unmodified dependency bump, but the
`javascript` and `media` clients expose changed extension mappings: JavaScript
maps to `text/javascript` instead of `application/javascript`, and WAV maps to
`audio/wav` instead of `audio/wave`. The other four cases cover matching,
structured suffixes, request bodies and invalid inputs. The generated `TASK.md`
preserves that two-case regression before the agent repair.

The agent added a small compatibility mapping for changed/removed extensions,
while still consulting the installed new MIME database for other extensions.
Its new tests check both behaviors and directly confirm the new dependency's
JavaScript/WAV mappings. It also raised the subject's Node requirement to 18
and documented the compatibility behavior. The exact, unedited patch includes
`test/mime-types.js`, which was untracked when the agent timed out; its complete
contents are also in `added-tests/mime-types.js`. No original test, assertion,
skip or test command was changed. All 431 installed package entries are recorded
on both sides; only `mime-types` and its `mime-db` dependency differ.

The first recording attempt was invalid: rust-anything executed the clients
from an empty sandbox directory, so their `process.cwd()` import failed. All
six cases recorded the same `MODULE_NOT_FOUND` error and could falsely verify.
The invalid run did automatically commit the dependency bump as `d62f0b9`;
its archived branch is `field/initial-empty-cwd`, and it is not a valid success.
`initial-empty-cwd/` retains those error recordings, patch and invalid gate. After
fixing the toolkit's CLI adapter to run from the staged project view, the
original version was forcibly re-frozen and its six successful outputs verified
through an unchanged control. The invalid first attempt is not counted as an
upgrade success. Legitimate nonzero application exits remain recordable.

The field also exposed missing Mocha test totals; the toolkit now recognizes
passing/pending/failing summaries. Two CLI integration tests and three Mocha
unit tests cover these fixes. Their failing-before-fix output is retained.
No toolkit dependency was added. `redhanded` ran clean, and the final gate has
no anti-cheat findings or errors.

## Reproduce

From the upgrade-anything repository root, with Cargo, Git, Node, npm, Python 3
and `sh` available, build the toolkit and clone the original release:

```sh
cargo build --offline
git clone --depth 1 --branch 1.6.18 https://github.com/jshttp/type-is .field/type-is-repro
npm --prefix .field/type-is-repro install --ignore-scripts --package-lock=false --no-audit --no-fund
npm --prefix .field/type-is-repro test
npm --prefix .field/type-is-repro run lint
target/debug/upgrade-anything plan --repo .field/type-is-repro --only mime-types --to mime-types@3.0.2 --json
target/debug/upgrade-anything plan --repo .field/type-is-repro --rung mime-types@3 --scan --json
```

The clone/install/plan steps need public GitHub and npm access; Cargo's offline
build needs already cached Rust dependencies. The historical npm run generated
no lockfile. Exact historical installed versions are in the environment JSON;
an unconstrained future install can differ.

Set `client` to the absolute path of this bundle's `cases.cjs`, then freeze the
unchanged subject and verify its control:

```sh
client="$PWD/demo/field/type-is/cases.cjs"
target/debug/upgrade-anything freeze --repo .field/type-is-repro --test-cmd 'npm test' \
  --cli "node $client matching" --cli "node $client suffix" \
  --cli "node $client bodies" --cli "node $client invalid" \
  --cli "node $client javascript" --cli "node $client media"
target/debug/upgrade-anything gate --repo .field/type-is-repro --worktree .field/type-is-repro --json
```

For an independent repair, use your configured agent with `go --rung mime-types@3
--rounds 1 --agent '<agent command> {task}'`. The saved `agent.py` records this
run's ordinary OpenCode prompt, model and timeout. A missing `.upgrade/` log
directory initially caused a wrapper setup failure before any model launched;
after fixing that wrapper, `go --resume --rounds 2` launched one actual agent.
Both failures and their exit codes are retained. The toolkit round counter is
zero because neither agent command completed successfully.

To replay the saved repair without calling a model, create a subject worktree
from the original commit, apply `upgrade.diff` with `git apply`, install its
dependencies with the same npm options, and run:

```sh
target/debug/upgrade-anything gate --repo .field/type-is-repro --worktree /absolute/path/to/repaired-worktree --json
npm --prefix /absolute/path/to/repaired-worktree run lint
target/debug/upgrade-anything status --repo .field/type-is-repro --json
target/debug/upgrade-anything report --repo .field/type-is-repro --rung mime-types@3
target/debug/upgrade-anything report --repo .field/type-is-repro --rung mime-types@3 --format html
```

A standalone replay does not create the historical go record; without a new go
run, status/report can show a pending rung. `commands.json` retains the actual
historical command arguments, exits and timings, including the original local
paths. No raw provider/agent log or environment variables are included.

## Offline integrity and limits

```sh
python3 demo/field/type-is/verify.py
```

The verifier needs only Python's standard library. It checks file hashes, source
preservation, installed-version differences, the complete added-test patch,
38 → 46 test totals, all six recorded/direct behavior comparisons, historical
failure versus fresh gate state, and the invalid initial error recordings.
`LICENSE.type-is` retains the upstream license.

These six synthetic clients exercise the real library; they do not establish
equivalence for every MIME entry, every caller, another platform or another
runtime. HTTP and Python-call recording do not apply to this subject. Older
cwd-dependent baselines must be re-frozen on the original version. CLI recording
now requires `sh`; Git Bash can provide it on Windows, which was not field-tested.
