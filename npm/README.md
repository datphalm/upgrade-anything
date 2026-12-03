<p align="center">
  <img src="https://raw.githubusercontent.com/datphalm/upgrade-anything/main/docs/assets/logo-light.svg" alt="upgrade-anything" width="360">
</p>

# upgrade-anything

Upgrade Python and Node dependencies one version rung at a time, with recorded
behavior and checks against regressions and test tampering.

This package is the npm distribution wrapper for the Rust CLI. Its postinstall
downloads the binary and `SHA256SUMS` from the GitHub release matching the exact
package version (`v<version>`). It verifies SHA-256 before making the binary
executable. Installation needs Node 22 or newer, HTTPS access to GitHub release
assets, and npm lifecycle scripts enabled. No npm dependencies are required.

For an unpublished tarball built from a checkout, set `UPGRADE_ANYTHING_BINARY`
to a trusted, locally built compatible CLI binary during installation. This
explicit option copies that file into the package and bypasses the release
download. Do not use it for a published package; omit it to retain release
checksum verification.

Supported binaries: Linux x64/arm64 (glibc 2.28 or newer), macOS x64/arm64,
and Windows x64. Linux musl/Alpine is unsupported; build from source instead.
Windows workflows require Git for Windows with `sh` available on PATH.
The CLI also needs Git and the Python/Node tooling of the project being upgraded.

After a version is released and this package is published:

```sh
npx upgrade-anything up django@5
```

`up` runs planning, baseline recording, and one-rung-at-a-time upgrades for the
selected package. It automatically detects Claude Code, Codex, or OpenCode, or
accepts a custom agent with `--agent '<command containing {task}>'`. Each rung's
summary includes its verdict, test counts, findings, branch, and report path.
Only verified rungs are committed, and the command stops at the first rung that
needs attention. For individual plan/freeze/go commands, see the repository's
[command reference](https://github.com/datphalm/upgrade-anything/blob/main/docs/commands.md).

To exercise the unpublished tarball, run from the source checkout with Rust,
Node 22+, and npm installed:

```sh
cargo build --locked
npm pack ./npm
UPGRADE_ANYTHING_BINARY="$PWD/target/debug/upgrade-anything" \
  npx --yes --offline --package "$PWD/upgrade-anything-0.1.0.tgz" \
  upgrade-anything up express@5 --repo /path/to/clean-project
```

Use the matching `.exe` binary path on Windows. The project needs its old
dependencies/test tools installed and a clean, committed Git checkout. Set up
your agent's login/provider first, or pass `--agent '<command containing {task}>'`.
The offline flag above applies to npm loading the local wrapper; add `--offline`
after `up` only if the project's version catalogs are already cached. No package
or release is published by this workflow. An offline Cargo integration test
packs this wrapper and runs a complete `npx ... up` repair using a local tarball.

## Maintainer checks

From this repository's `npm/` directory, run `npm test` and `npm pack --dry-run`.
Tests use in-memory downloads and temporary local files, without network access.
Prepack copies both licenses from the repository root. The package allowlist
excludes tests, release scripts, and any downloaded native binary.

The repository URL in `Cargo.toml`, `npm/package.json` and `pyproject.toml` must name
the release repository. Keep the npm
and Cargo versions identical; a release tag must be `v<version>`. The release workflow
checks these values before building assets. Nothing has been published as part of M14.

Licensed under MIT OR Apache-2.0; see `LICENSE-MIT` and `LICENSE-APACHE`.
