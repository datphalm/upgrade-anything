'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const nodeTest = require('node:test');
// The action itself refuses non-Linux runners (scripts/action/context.cjs).
const test = (name, body) => nodeTest(name,
  {skip: process.platform !== 'linux' && 'the action supports Linux runners only'}, body);
const {fixture, gateReport, recorded, root} = require('./action-fixture.cjs');
const {marker} = require('../action/pr-comment.cjs');
const {freezeArguments} = require('../action/run.cjs');

test('record-calls adds --calls to the base freeze only when it is exactly true', () => {
  assert.deepEqual(freezeArguments('/base', {}), ['freeze', '--repo', '/base']);
  assert.deepEqual(freezeArguments('/base', {INPUT_RECORD_CALLS: 'true', INPUT_TEST_COMMAND: 'pytest'}),
    ['freeze', '--repo', '/base', '--test-cmd', 'pytest', '--calls']);
  assert.deepEqual(freezeArguments('/base', {INPUT_RECORD_CALLS: 'false'}), ['freeze', '--repo', '/base']);
});

test('recorded PR event produces an artifact and the workflow_run creates one sticky comment', async t => {
  const f = await fixture(t);
  assert.equal(f.read().schema, 'upgrade-anything/pr-comment@1');
  assert.match(fs.readFileSync(path.join(path.dirname(f.dataFile), 'report.md'), 'utf8'), /Verdict: \*\*verified\*\*/);
  assert.equal(await f.post(), 'created');
  assert.equal(await f.post(), 'unchanged');
  assert.equal(f.state.writes.length, 1);
  const body = f.state.comments[0].body;
  assert.match(body, /12 → 13/);
  assert.match(body, /0 hard, 0 soft, 0 informational/);
  assert.match(body, /actions\/runs\/123\/artifacts\/789/);
  assert.ok(!body.includes('upgrade-anything go'));
});

for (const verdict of ['cheated', 'regression', 'needs-review', 'unverified', 'pre-existing-failure']) {
  test(`${verdict} updates the sticky comment and ends with a local repair command`, async t => {
    const f = await fixture(t, gateReport(verdict));
    f.state.comments.push({id: 900, user: {login: 'github-actions[bot]', type: 'Bot'},
      body: `${marker}\n<!-- run:122 attempt:1 -->\nold result`});
    assert.equal(await f.post(), 'updated');
    assert.equal(f.state.writes[0].method, 'PATCH');
    assert.match(f.state.comments[0].body, new RegExp(`Verdict: \\*\\*${verdict}\\*\\*`));
    assert.ok(f.state.comments[0].body.endsWith("upgrade-anything go --repo '.' --next --agent 'opencode run \"$(cat {task})\"'\n```\n"));
    if (verdict === 'cheated') assert.match(f.state.comments[0].body, /skip-marker-added/);
  });
}

test('failed freeze produces unverified data with unknown counts, still commentable', async t => {
  const f = await fixture(t, null, {UPGRADE_FREEZE_OUTCOME: 'failure'});
  assert.equal(f.read().verdict, 'unverified');
  assert.deepEqual(f.read().tests, {status: 'unverified', before: null, after: null});
  assert.equal(await f.post(), 'created');
  assert.match(f.state.comments[0].body, /runner did not report a count/);
});

test('stage failures cannot downgrade a completed hard gate finding', async t => {
  const f = await fixture(t, gateReport('cheated'), {UPGRADE_HEAD_OUTCOME: 'failure'});
  assert.equal(f.read().verdict, 'cheated');
  assert.equal(await f.post(), 'created');
  assert.match(f.state.comments[0].body, /1 hard/);
});

test('rerun attempts update in place, and older runs or attempts cannot overwrite them', async t => {
  const f = await fixture(t);
  assert.equal(await f.post(), 'created');
  const data = f.read();
  data.run_attempt = 2;
  f.write(data);
  f.state.run.run_attempt = 2;
  f.state.artifacts[0].name = 'upgrade-anything-pr-report-2';
  const event = recorded('workflow-run.json');
  event.workflow_run.run_attempt = 2;
  fs.writeFileSync(f.eventPath, JSON.stringify(event));
  assert.equal(await f.post(), 'updated');
  f.state.comments[0].body = `${marker}\n<!-- run:124 attempt:1 -->\nnewer result`;
  assert.equal(await f.post(), 'stale');
  f.state.comments[0].body = `${marker}\n<!-- run:123 attempt:3 -->\nnewer attempt`;
  assert.equal(await f.post(), 'stale');
  assert.equal(f.state.comments.length, 1);
  assert.equal(f.state.writes.length, 2);
});

test('fork association is checked against the live PR even when workflow_run omits pull_requests', async t => {
  const f = await fixture(t);
  const data = f.read();
  data.head_repository = 'dependency-bot/project';
  f.write(data);
  f.state.pr.head.repo.full_name = data.head_repository;
  f.state.run.head_repository.full_name = data.head_repository;
  f.state.run.pull_requests = [];
  assert.equal(await f.post(), 'created');
});

test('GitHub workflow paths with a ref suffix still match the configured workflow', async t => {
  const f = await fixture(t);
  f.state.run.path += '@main';
  assert.equal(await f.post(), 'created');
});

test('human or other-bot marker lookalikes are untouched; comment lookup paginates', async t => {
  const f = await fixture(t);
  f.state.comments = Array.from({length: 100}, (_, index) => ({id: index + 1, body: marker,
    user: {login: 'someone', type: 'User'}}));
  f.state.comments.push({id: 800, body: `${marker}\nold`, user: {login: 'github-actions[bot]', type: 'Bot'}});
  assert.equal(await f.post(), 'updated');
  assert.equal(f.state.comments.length, 101);
  assert.equal(f.state.comments[0].body, marker);
  assert.match(f.state.comments[100].body, /Verdict/);
});

test('workflow examples retain the read-only / write-token boundary', () => {
  const gate = fs.readFileSync(path.join(root, 'examples/github/dependency-gate.yml'), 'utf8');
  const comment = fs.readFileSync(path.join(root, 'examples/github/dependency-gate-comment.yml'), 'utf8');
  assert.match(gate, /pull_request:/);
  assert.match(gate, /contents: read/);
  assert.ok(!gate.includes('pull-requests: write'));
  assert.match(gate, /always\(\).*artifact-path/);
  assert.match(comment, /workflow_run:/);
  assert.match(comment, /pull-requests: write/);
  assert.match(comment, /actions: read/);
  assert.match(comment, /run-id: \$\{\{ github.event.workflow_run.id \}\}/);
  assert.match(comment, /cancel-in-progress: false/);
  assert.ok(!/checkout|\brun:|pull_request_target|head_sha.*ref:/.test(comment));
  assert.equal((comment.match(/<commit-sha>/g) || []).length, 1);
});
