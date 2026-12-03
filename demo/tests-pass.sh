#!/bin/sh
# Offline demo: a dependency upgrade that keeps every test green but changes what the
# application returns. Runs `upgrade-anything demo` from this checkout; installed copies
# (cargo, pipx/uvx, npx) run the same thing with `upgrade-anything demo`.
#
# Requires Python 3.9+ with venv and pip. Usage: ./demo/tests-pass.sh [--keep]
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
BIN=${UPGRADE_ANYTHING_BIN:-$ROOT/target/debug/upgrade-anything}

if [ ! -x "$BIN" ]; then
    cargo build --offline --quiet --manifest-path "$ROOT/Cargo.toml"
fi
if [ ! -x "$BIN" ]; then
    printf '%s\n' "upgrade-anything binary not found at $BIN" >&2
    exit 1
fi
exec "$BIN" demo "$@"
