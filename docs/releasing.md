# Packaging and releases

[Documentation index](README.md)

CI runs formatting, Clippy, Rust tests, and offline npm installer
tests on Ubuntu, macOS, and Windows. Existing shell-based end-to-end fixtures run on Unix; Windows
uses Git for Windows with `sh` on PATH. Windows upgrades were checked locally (Windows 11);
no real upgrade has run on macOS outside CI.
Platform coverage is detailed in [limitations](limitations.md#isolation-recovery-and-platform-coverage).

The tag-triggered release workflow is configured to build native Linux x64/arm64,
macOS x64/arm64, and Windows x64 binaries, smoke-test each binary, and attach them with a
`SHA256SUMS` manifest and both licenses to a GitHub release. Linux binaries are linked
against glibc 2.28 with cargo-zigbuild (Ubuntu 20.04+, Debian 11+, RHEL 8+); musl/Alpine is
unsupported.
Live release downloads remain [unverified](limitations.md#isolation-recovery-and-platform-coverage).

[`pyproject.toml`](../pyproject.toml) packages the same binary as a binary-only
Python wheel through maturin, so Python users can `pipx install upgrade-anything`
or run `uvx upgrade-anything`. A local `maturin build --release --locked` wheel
(manylinux_2_39 x86_64, 5.4 MB) installed into a fresh venv and ran
`upgrade-anything demo` correctly. The release workflow's `wheels` job builds
manylinux 2.28, macOS (macos-15) and Windows wheels and the `pypi` job publishes them with
PyPI trusted publishing; register the repository, `release.yml` and the `pypi`
environment on PyPI before the first tag. Running the workflow manually
(`workflow_dispatch`) is a dry run: it builds every binary and wheel as workflow
artifacts and skips the GitHub release and PyPI jobs.

[`npm/`](../npm/README.md) contains a dependency-free npm wrapper. Its postinstall
fetches the exact package version's release binary over HTTPS and checks SHA-256
before installation. It requires Node 22+ and lifecycle scripts enabled.

Before releasing, check that the Cargo, npm and `pyproject.toml` repository URLs match the release repository, keep both
package versions equal, and use a matching `v<version>` tag. Tag validation rejects
placeholders and mismatches. No release or registry publication has been performed;
the workflows and package definitions are ready for maintainer use.

Local packaging checks (no publishing):

```sh
cargo package --locked --allow-dirty
npm --prefix npm test
npm pack ./npm --dry-run
```

Licensed under **MIT OR Apache-2.0**; see [LICENSE-MIT](../LICENSE-MIT) and
[LICENSE-APACHE](../LICENSE-APACHE).
