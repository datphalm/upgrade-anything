'use strict';

const fs = require('node:fs');
const path = require('node:path');

function output(name, value) {
  if (/[\r\n]/.test(value)) throw new Error(`Invalid multiline output ${name}`);
  fs.appendFileSync(process.env.GITHUB_OUTPUT, `${name}=${value}\n`);
}

function checkout(reference) {
  if (!/^[a-f0-9]{40}$/.test(reference?.sha || '')) throw new Error('Missing exact PR commit SHA');
  const repository = reference?.repo?.full_name;
  if (!/^[\w.-]+\/[\w.-]+$/.test(repository || '')) throw new Error('Missing PR repository');
  return {sha: reference.sha, repository};
}

function prepare() {
  if (process.platform !== 'linux') throw new Error('This action requires a Linux runner');
  if (process.env.GITHUB_EVENT_NAME !== 'pull_request') throw new Error('Use the pull_request event');
  const event = JSON.parse(fs.readFileSync(process.env.GITHUB_EVENT_PATH, 'utf8'));
  const logins = (process.env.INPUT_BOT_LOGINS || '').split(',').map(login => login.trim());
  if (!event.pull_request?.user?.login || !logins.includes(event.pull_request.user.login)) {
    throw new Error('PR author is not an allowed dependency bot');
  }
  const project = process.env.INPUT_PATH || '.';
  if (path.isAbsolute(project) || project.split(/[\\/]/).includes('..') || /[\r\n]/.test(project)) {
    throw new Error('Project path must stay inside the checkout');
  }
  const directory = fs.mkdtempSync(path.join(process.env.RUNNER_TEMP, 'upgrade-anything-action-'));
  const root = path.join('.upgrade', path.basename(directory));
  const context = {
    schema: 'upgrade-anything/action@1', project,
    repository: process.env.GITHUB_REPOSITORY,
    pr: event.number,
    run_id: Number(process.env.GITHUB_RUN_ID),
    run_attempt: Number(process.env.GITHUB_RUN_ATTEMPT),
    base: {...checkout(event.pull_request.base), path: path.join(root, 'base')},
    head: {...checkout(event.pull_request.head), path: path.join(root, 'head')},
  };
  if (context.repository !== context.base.repository ||
      ![context.pr, context.run_id, context.run_attempt].every(value => Number.isSafeInteger(value) && value > 0)) {
    throw new Error('Missing PR number, repository or workflow run identity');
  }
  fs.writeFileSync(path.join(directory, 'context.json'), JSON.stringify(context));
  output('state-path', directory);
  for (const side of ['base', 'head']) {
    for (const key of ['repository', 'sha', 'path']) output(`${side}-${key}`, context[side][key]);
  }
}

function load() {
  const context = readJson('context.json');
  if (context?.schema !== 'upgrade-anything/action@1') throw new Error('Missing action context');
  return context;
}

function statePath(name) {
  return path.join(process.env.UPGRADE_ACTION_STATE, name);
}

function readJson(name) {
  const file = statePath(name);
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : null;
}

function writeJson(name, value) {
  fs.writeFileSync(statePath(name), `${JSON.stringify(value, null, 2)}\n`);
}

module.exports = {prepare, load, statePath, readJson, writeJson, output};
