'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const {spawnSync} = require('node:child_process');
const {github} = require('../action/github.cjs');
const {main} = require('../action-comment.cjs');

const root = path.resolve(__dirname, '../..');
const recorded = name => JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', name), 'utf8'));

function gateReport(verdict = 'verified') {
  const hard = verdict === 'cheated';
  const soft = verdict === 'needs-review';
  return {schema: 'upgrade-anything/gate@1', verdict,
    tests: {status: verdict === 'regression' ? 'regression' : 'passed',
      baseline_test_count: 12, current_test_count: 13},
    anti_cheat: {findings: hard || soft ? [{rule: hard ? 'skip-marker-added' : 'expected-test-value-edited',
      severity: hard ? 'hard' : 'soft', paths: ['test.js'], details: ['Review this change'],
      excerpts: [{path: 'test.js', line: 9}]}] : []}, advisory: {}};
}

function producer(directory, report = gateReport(), overrides = {}) {
  const event = path.join(directory, 'pull-request.json');
  fs.writeFileSync(event, JSON.stringify(recorded('pull-request.json')));
  const environment = {...process.env, GITHUB_REPOSITORY: 'example/project', GITHUB_RUN_ID: '123',
    GITHUB_RUN_ATTEMPT: '1', GITHUB_EVENT_NAME: 'pull_request', GITHUB_EVENT_PATH: event,
    RUNNER_TEMP: directory, GITHUB_WORKSPACE: directory, GITHUB_OUTPUT: path.join(directory, 'outputs'),
    GITHUB_STEP_SUMMARY: path.join(directory, 'summary.md'), INPUT_PATH: '.',
    INPUT_BOT_LOGINS: 'dependabot[bot],renovate[bot]', ...overrides};
  const invoke = stage => spawnSync('node', [path.join(root, 'scripts/action.cjs'), stage],
    {env: environment, encoding: 'utf8', cwd: directory});
  const prepared = invoke('prepare');
  assert.equal(prepared.status, 0, prepared.stderr);
  const outputs = () => Object.fromEntries(fs.readFileSync(environment.GITHUB_OUTPUT, 'utf8')
    .trim().split('\n').map(line => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
  environment.UPGRADE_ACTION_STATE = outputs()['state-path'];
  if (report) fs.writeFileSync(path.join(environment.UPGRADE_ACTION_STATE, 'gate.json'), JSON.stringify(report));
  const summary = invoke('summary');
  assert.equal(summary.status, report?.verdict === 'verified' ? 0 : 1, summary.stderr);
  return outputs()['artifact-path'];
}

async function fixture(t, report = gateReport(), overrides = {}) {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'upgrade-pr-test-'));
  t.after(() => fs.rmSync(directory, {recursive: true, force: true}));
  const artifactPath = producer(directory, report, overrides);
  const state = {run: recorded('workflow-run.json').workflow_run,
    pr: recorded('pull-request.json').pull_request, comments: [], writes: [], requests: [],
    artifacts: [{id: 789, name: 'upgrade-anything-pr-report-1', expired: false, size_in_bytes: 2048}]};
  state.run.conclusion = report?.verdict === 'verified' ? 'success' : 'failure';
  const server = http.createServer(async (request, response) => {
    try {
      const url = new URL(request.url, 'http://127.0.0.1');
      const body = await requestBody(request);
      state.requests.push({method: request.method, path: url.pathname});
      response.setHeader('content-type', 'application/json');
      if (state.respond && state.respond(request, response)) return;
      const result = route(state, request.method, url, body);
      response.end(JSON.stringify(result));
    } catch {
      response.writeHead(500).end('{}');
    }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => {server.closeAllConnections(); server.close();});
  const api = github('local-fixture-token', `http://127.0.0.1:${server.address().port}`);
  const eventPath = path.join(directory, 'workflow-run.json');
  fs.writeFileSync(eventPath, JSON.stringify(recorded('workflow-run.json')));
  const environment = {GITHUB_REPOSITORY: 'example/project', GITHUB_EVENT_NAME: 'workflow_run',
    GITHUB_EVENT_PATH: eventPath, INPUT_ARTIFACT_PATH: artifactPath};
  const dataFile = path.join(artifactPath, 'comment.json');
  return {state, directory, environment, eventPath, dataFile, api,
    read: () => JSON.parse(fs.readFileSync(dataFile, 'utf8')),
    write: data => fs.writeFileSync(dataFile, JSON.stringify(data)),
    post: () => main(environment, api)};
}

async function requestBody(request) {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  return chunks.length ? JSON.parse(Buffer.concat(chunks).toString()) : null;
}

function route(state, method, url, body) {
  const prefix = '/repos/example/project';
  if (method === 'GET' && url.pathname === `${prefix}/actions/runs/123`) return state.run;
  if (method === 'GET' && url.pathname === `${prefix}/actions/runs/123/artifacts`) return {artifacts: state.artifacts};
  if (method === 'GET' && url.pathname === `${prefix}/pulls/42`) return state.pr;
  if (url.pathname === `${prefix}/issues/42/comments`) {
    if (method === 'GET') return state.comments.slice((Number(url.searchParams.get('page')) - 1) * 100,
      Number(url.searchParams.get('page')) * 100);
    if (method === 'POST') {
      const comment = {id: 901, body: body.body, user: {login: 'github-actions[bot]', type: 'Bot'}};
      state.comments.push(comment);
      state.writes.push({method, body: body.body});
      return comment;
    }
  }
  if (method === 'PATCH' && /^\/repos\/example\/project\/issues\/comments\/\d+$/.test(url.pathname)) {
    const comment = state.comments.find(item => item.id === Number(url.pathname.split('/').pop()));
    assert.ok(comment);
    comment.body = body.body;
    state.writes.push({method, body: body.body});
    return comment;
  }
  throw new Error('Unexpected API request');
}

module.exports = {fixture, producer, gateReport, recorded, root};
