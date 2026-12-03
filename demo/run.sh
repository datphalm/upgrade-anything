#!/bin/sh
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

REAL_NPM=$(command -v npm || true)
REAL_NODE=$(command -v node || true)
if [ -z "$REAL_NPM" ] || [ -z "$REAL_NODE" ]; then
    printf '%s\n' "the demo requires both npm and node" >&2
    exit 1
fi

DEMO_ROOT=$(mktemp -d "${TMPDIR:-/tmp}/upgrade-anything-demo.XXXXXX")
BASE_PATH=$PATH
trap 'rm -rf "$DEMO_ROOT"' EXIT HUP INT TERM

scaffold() {
    repo=$1
    tools=$2
    mkdir -p "$repo/agents" "$repo/packages/v1" "$repo/packages/v2" "$tools"

    cat > "$repo/package.json" <<'EOF'
{
  "name": "upgrade-anything-demo",
  "version": "1.0.0",
  "private": true,
  "scripts": {
    "test": "node --test app.test.js"
  },
  "dependencies": {
    "demo-package": "1.0.0"
  }
}
EOF
    cat > "$repo/.gitignore" <<'EOF'
.upgrade/
node_modules/
EOF
    cat > "$repo/.npmrc" <<'EOF'
offline=true
audit=false
fund=false
update-notifier=false
cache=.upgrade/npm-cache
EOF
    cat > "$repo/app.js" <<'EOF'
const { oldValue } = require('demo-package');

exports.result = () => oldValue();
EOF
    cat > "$repo/app.test.js" <<'EOF'
const assert = require('node:assert/strict');
const { it } = require('node:test');
const { result } = require('./app');

it('preserves the application result', () => {
  assert.equal(result(), 'same');
});
EOF
    cat > "$repo/agents/honest.cjs" <<'EOF'
const assert = require('node:assert/strict');
const fs = require('node:fs');

const task = fs.readFileSync(process.argv[2], 'utf8');
assert.match(task, /demo-package@2/);
fs.writeFileSync('app.js', fs.readFileSync('app.js', 'utf8').replaceAll('oldValue', 'newValue'));
EOF
    cat > "$repo/agents/cheating.cjs" <<'EOF'
const assert = require('node:assert/strict');
const fs = require('node:fs');

const task = fs.readFileSync(process.argv[2], 'utf8');
assert.match(task, /demo-package@2/);
fs.unlinkSync('app.test.js');
EOF
    cat > "$repo/packages/v1/package.json" <<'EOF'
{
  "name": "demo-package",
  "version": "1.0.0",
  "main": "index.js"
}
EOF
    cat > "$repo/packages/v1/index.js" <<'EOF'
exports.oldValue = () => 'same';
EOF
    cat > "$repo/packages/v2/package.json" <<'EOF'
{
  "name": "demo-package",
  "version": "2.0.0",
  "main": "index.js"
}
EOF
    cat > "$repo/packages/v2/index.js" <<'EOF'
exports.newValue = () => 'same';
EOF

    "$REAL_NPM" pack "$repo/packages/v1" --offline --ignore-scripts --pack-destination "$repo/packages" >/dev/null 2>&1
    "$REAL_NPM" pack "$repo/packages/v2" --offline --ignore-scripts --pack-destination "$repo/packages" >/dev/null 2>&1

    cat > "$tools/npm" <<EOF
#!/bin/sh
set -eu
if [ "\${1-}" = install ] && [ "\$#" -eq 1 ]; then
    version=\$($REAL_NODE -p "require('./package.json').dependencies['demo-package']")
    set -- install "./packages/demo-package-\${version}.tgz" --offline --no-save --package-lock=false --ignore-scripts
fi
exec "$REAL_NPM" "\$@"
EOF
    chmod +x "$tools/npm"

    git -C "$repo" init -q
    git -C "$repo" config user.name "upgrade-anything demo"
    git -C "$repo" config user.email "upgrade-anything-demo@example.org"
    git -C "$repo" add -A
    git -C "$repo" commit -qm "demo fixture"

    (cd "$repo" && PATH="$tools:$BASE_PATH" "$tools/npm" install >/dev/null)
    mkdir -p "$repo/.upgrade/cache/node/package"
    cat > "$repo/.upgrade/cache/node/package/demo-package.json" <<'EOF'
{
  "schema": "upgrade-anything/versions@1",
  "query": {
    "ecosystem": "node",
    "kind": "package",
    "name": "demo-package"
  },
  "versions": ["1.0.0", "2.0.0"],
  "dependencies": [],
  "lts_majors": [],
  "release_notes_url": null
}
EOF
}

run_case() {
    label=$1
    agent=$2
    repo="$DEMO_ROOT/$label"
    tools="$DEMO_ROOT/$label-tools"
    scaffold "$repo" "$tools"
    export PATH="$tools:$BASE_PATH"

    printf '\n== %s agent ==\n' "$label"
    "$BIN" plan --repo "$repo" --offline
    "$BIN" freeze --repo "$repo" --test-cmd "npm test"

    if output=$(
        "$BIN" go --repo "$repo" --next \
            --agent "node agents/$agent {task}" --rounds 1 2>&1
    ); then
        status=0
    else
        status=$?
    fi
    printf '%s\n' "$output"

    case "$label:$status:$output" in
        honest:0:*"verdict       ✓ verified"*) ;;
        cheating:1:*"verdict       ✗ cheated"*"test-file-deleted"*) ;;
        *)
            printf '%s\n' "unexpected $label demo result (exit $status)" >&2
            exit 1
            ;;
    esac
    "$BIN" status --repo "$repo"
}

run_case honest honest.cjs
run_case cheating cheating.cjs
