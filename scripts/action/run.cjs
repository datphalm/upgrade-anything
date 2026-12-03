'use strict';

const fs = require('node:fs');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const {statePath, readJson, writeJson} = require('./context.cjs');

function execute(program, args, cwd, label, allowFailure = false) {
  const result = spawnSync('timeout', ['--kill-after=10s', '30m', program, ...args], {
    cwd, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024, timeout: 1815000,
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  if (result.error || result.signal || (!allowFailure && result.status !== 0)) {
    throw new Error(`${label} failed (${result.status ?? result.signal ?? 'unavailable'}): ${
      result.error?.message || `${result.stdout || ''}\n${result.stderr || ''}`.slice(-12000)}`);
  }
  return result;
}

function build() {
  let binary = process.env.INPUT_BINARY;
  if (!binary) {
    execute('cargo', ['build', '--locked', '--release', '--manifest-path',
      path.join(process.env.GITHUB_ACTION_PATH, 'Cargo.toml'), '--target-dir', statePath('build')],
    process.env.GITHUB_ACTION_PATH, 'Building upgrade-anything');
    binary = statePath('build/release/upgrade-anything');
  }
  binary = fs.realpathSync(path.resolve(process.env.GITHUB_WORKSPACE, binary));
  fs.accessSync(binary, fs.constants.X_OK);
  writeJson('binary.json', {schema: 'upgrade-anything/action-binary@1', binary});
}

function project(context, side) {
  const root = fs.realpathSync(path.join(process.env.GITHUB_WORKSPACE, context[side].path));
  const directory = fs.realpathSync(path.join(root, context.project));
  const relative = path.relative(root, directory);
  if (relative.startsWith('..') || path.isAbsolute(relative)) {
    throw new Error('Project directory resolves outside the checkout');
  }
  const head = execute('git', ['rev-parse', 'HEAD'], root, 'Reading checkout commit').stdout.trim();
  if (head !== context[side].sha) throw new Error(`The ${side} checkout is not the exact PR commit`);
  return directory;
}

function install(directory, side) {
  const command = process.env.INPUT_INSTALL_COMMAND;
  if (!command?.trim()) throw new Error('install-command is required for both checkouts');
  execute('bash', ['--noprofile', '--norc', '-e', '-o', 'pipefail', '-c', command],
    directory, `Installing ${side} dependencies`);
}

function binary() {
  const configuration = readJson('binary.json');
  if (!configuration?.binary) throw new Error('upgrade-anything binary is unavailable');
  return configuration.binary;
}

function parseReport(result) {
  try {
    return JSON.parse(result.stdout);
  } catch {
    throw new Error(`Gate did not return JSON (exit ${result.status}): ${result.stderr.slice(-12000)}`);
  }
}

function freezeArguments(directory, environment) {
  const args = ['freeze', '--repo', directory];
  if (environment.INPUT_TEST_COMMAND?.trim()) args.push('--test-cmd', environment.INPUT_TEST_COMMAND);
  if (environment.INPUT_RECORD_CALLS?.trim() === 'true') args.push('--calls');
  return args;
}

function freeze(context) {
  const directory = project(context, 'base');
  install(directory, 'base');
  execute(binary(), freezeArguments(directory, process.env), directory, 'Freezing base');
  writeJson('freeze.json', {schema: 'upgrade-anything/action-freeze@1', complete: true});
}

function gate(context) {
  if (!readJson('freeze.json')?.complete) throw new Error('The base freeze did not complete');
  const base = project(context, 'base');
  const head = project(context, 'head');
  install(head, 'head');
  const result = execute(binary(), ['gate', '--repo', base, '--worktree', head, '--json'],
    head, 'Running gate', true);
  const report = parseReport(result);
  if (report.schema !== 'upgrade-anything/gate@1' ||
      !['verified', 'cheated', 'regression', 'needs-review', 'unverified', 'pre-existing-failure'].includes(report.verdict) ||
      result.status !== (report.verdict === 'verified' ? 0 : 1)) {
    throw new Error('Gate returned an invalid report or inconsistent exit status');
  }
  writeJson('gate.json', report);
  if (report.verdict !== 'verified') process.exitCode = 1;
}

module.exports = {build, freeze, freezeArguments, gate};
