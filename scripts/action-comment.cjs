'use strict';

const path = require('node:path');
const {readJson, validate, requireValue} = require('./action/pr-schema.cjs');
const {github} = require('./action/github.cjs');
const {postComment} = require('./action/pr-comment.cjs');

async function main(environment = process.env, api = github(environment.GITHUB_TOKEN)) {
  requireValue(environment.GITHUB_EVENT_NAME === 'workflow_run', 'Use the workflow_run event');
  const repository = environment.GITHUB_REPOSITORY;
  requireValue(typeof repository === 'string' && /^[\w.-]+\/[\w.-]+$/.test(repository), 'Invalid repository');
  const event = readJson(environment.GITHUB_EVENT_PATH, 1024 * 1024);
  const report = validate(readJson(path.join(environment.INPUT_ARTIFACT_PATH, 'comment.json'), 64 * 1024));
  return postComment({api, repository, event, report,
    workflow: environment.INPUT_WORKFLOW_PATH || '.github/workflows/dependency-gate.yml',
    botLogins: (environment.INPUT_BOT_LOGINS || 'dependabot[bot],renovate[bot]').split(',').map(value => value.trim())});
}

if (require.main === module) {
  main().then(result => console.log(`upgrade-anything PR comment: ${result}`)).catch(() => {
    console.error('upgrade-anything PR comment failed: event, API or artifact validation failed; no artifact content was executed.');
    process.exitCode = 1;
  });
}

module.exports = {main};
