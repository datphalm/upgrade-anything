# Documentation

upgrade-anything upgrades Python and Node dependencies or runtimes one version
rung at a time. It records a baseline, works on an isolated Git branch, and
checks the result before committing a verified upgrade.

## Start here

Install the CLI with any of these, or download a prebuilt binary from the [releases page](https://github.com/datphalm/upgrade-anything/releases):

```sh
pipx install upgrade-anything
npm install --global upgrade-anything
cargo install --locked upgrade-anything
upgrade-anything --help
```

To build from a checkout instead, run `cargo install --locked --path .` with a Rust toolchain
that supports edition 2024. The [packaging notes](releasing.md) describe how releases are built.

In a committed Git project with its dependencies and test runner installed:

```sh
upgrade-anything up pydantic@2
```

`up` detects an installed repair agent and prints each rung's verdict and report.
See [its options and prerequisites](commands.md#up). For control over each step:

```sh
upgrade-anything plan --only pydantic --to pydantic@2
upgrade-anything freeze --test-cmd "python -m pytest"
upgrade-anything go --rung pydantic@2
upgrade-anything status
upgrade-anything report --rung pydantic@2
```

This example assumes an existing Pydantic 1 project. Choose a package in your own
manifest and use the rung ID printed by `plan`. For Node, a typical baseline
command is `freeze --test-cmd "npm test"`. `freeze` uses your current environment;
install test dependencies first and check the recorded test exit code.

To allow repairs, pass `--agent '<agent command> {task}'` to `go`. The CLI launches
the command you supply; it does not choose a model or call a model API itself.
Only a `verified` gate succeeds and permits an automatic upgrade commit. Review
the branch before integrating it.

## Guides

- [How it works](how-it-works.md): planning, baseline, worktrees, agents and state.
- [Architecture](architecture.md): the module map and the rules the code keeps, for contributors.
- [Commands](commands.md): every subcommand, option, default and output mode.
- [Agent integrations](integrations.md): shared skills, Claude Code `/upgrade`, Codex/OpenCode setup and stdio MCP tools.
- [Verdicts](verdicts.md): precedence, exit codes and how to handle results.
- [Anti-cheat rules](anti-cheat.md): hard, soft and informational findings, with
  an example of every rule.
- [Limitations](limitations.md): supported formats, coverage and verification gaps.
- [FAQ](faq.md): environment setup, offline use, recovery and review.
- [GitHub Action](github-action.md): gate Dependabot and Renovate pull requests, with an optional sticky comment.
- [Releasing](releasing.md): CI, release binaries and the npm wrapper.
- [Newcomer run](newcomer-run.md): clean-home installation and sample workflow timings.
- [Agent instructions](../llms.txt): concise installation and operating workflow.

Run `upgrade-anything demo` to see an upgrade whose tests all pass while recorded
calls change, and `./demo/run.sh` from the tool's checkout for an honest repair and
a test-deleting agent. Both are offline. [FIELD.md](../FIELD.md) records the real
repository runs and their limits.
