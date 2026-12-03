#!/usr/bin/env node
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const npm = JSON.parse(fs.readFileSync(path.join(__dirname, 'npm.json'), 'utf8')).executable;
let args = process.argv.slice(2);
let version;
if (args[0] === 'install') {
  assert.deepEqual(args, ['install']);
  version = JSON.parse(fs.readFileSync('package.json', 'utf8')).dependencies['fake-node-upgrade'];
  assert.ok(['1.0.0', '2.0.0', '3.0.0'].includes(version));
  // Local tarballs supply the registry transport; real npm still installs the selected version.
  args = ['install', `./packages/fake-node-upgrade-${version}.tgz`, '--offline',
    '--no-save', '--package-lock=false', '--ignore-scripts'];
  assert.ok(fs.statSync(args[1]).isFile());
}
const result = spawnSync(npm, args, { stdio: 'inherit' });
if (result.error) throw result.error;
if (version) {
  const record = { schema: 'upgrade-anything/npm-fixture@1', version, args, exit_code: result.status };
  fs.appendFileSync(path.join(__dirname, 'installs.jsonl'), JSON.stringify(record) + '\n');
}
process.exit(result.status ?? 1);
