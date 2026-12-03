# Contributing

Thanks for helping. Bug reports from real projects are the most useful contribution:
say what you ran, what you expected, and attach the report from `.upgrade/reports/`
if you can.

## Set up

You need stable Rust, Git, Python 3.9+ with `venv`, and Node 22+ (for the npm wrapper
and the Node test fixtures). On Windows, install Git for Windows; its `sh` runs test
commands.

```sh
git clone https://github.com/datphalm/upgrade-anything
cd upgrade-anything
cargo build
cargo run -- demo            # the 30-second offline demo
```

## Check your change

CI runs these on Linux, macOS and Windows; run them before opening a pull request:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
(cd npm && npm test)         # npm wrapper, release tooling and GitHub Action scripts
```

The benchmark runner has its own offline tests:
`python3 -m unittest discover -s bench -p 'test_*.py'`.

## Find your way around

[docs/architecture.md](docs/architecture.md) maps the pipeline
(plan → freeze → go → gate) onto the modules and lists the rules the code keeps.
Read its "Rules the code keeps" section before changing anything in `src/gate/`: the
gate must report `unverified`, never `verified`, when it cannot prove a result.

## Code style

- Production code may not `unwrap`, `expect` or `panic`, and functions stay under
  40 lines (enforced by clippy). Split long functions into named steps.
- Add context to errors: say which file, command or step failed.
- Start each new file with a `//!` comment saying what it is responsible for. Comment
  the *why* of anything surprising; skip comments that repeat the code.
- Every behavior change needs a test. For anti-cheat rules, include a case that must
  not fire: false alarms cost users more than a missed finding.
- Keep the embedded Python and Node helpers in `src/` free of third-party imports.

## Translations

The README is translated in [docs/i18n](docs/i18n). Fixes from native speakers are welcome.
To add a language, copy an existing translation, translate it, add the file to `LANGUAGES`
in `scripts/readme-languages.py`, and run `python3 scripts/readme-languages.py` to update
the language row in every README. When the English README changes, a translation may lag
behind; each one says so at the top.

## Pull requests

Keep each pull request to one change, update the docs it affects (`docs/` and the
README), and describe how you tested it. Report security problems privately as
described in [SECURITY.md](SECURITY.md), not in a public issue.
