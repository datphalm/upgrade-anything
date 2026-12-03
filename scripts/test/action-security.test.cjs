'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const nodeTest = require('node:test');
// The action itself refuses non-Linux runners (scripts/action/context.cjs).
const test = (name, body) => nodeTest(name,
  {skip: process.platform !== 'linux' && 'the action supports Linux runners only'}, body);
const {fixture, gateReport, recorded} = require('./action-fixture.cjs');
const {marker} = require('../action/pr-comment.cjs');

test('malformed artifact contents cannot cause an API request or command execution', async t => {
  const f = await fixture(t);
  const original = f.read();
  const mutations = [data => {data.schema = 'other';}, data => {data.verdict = 'success';},
    data => {data.pr = '../43';}, data => {data.pr = 0;}, data => {data.project = '../outside';},
    data => {data.project = '/tmp';}, data => {data.project = 'a\ncommand';},
    data => {data.tests.before = -1;}, data => {data.tests.after = '13';},
    data => {data.tests.status = 'regression';}, data => {data.findings.hard = 1;},
    data => {data.findings.items = Array(11).fill({});}, data => {data.command = 'touch PWNED';},
    data => {data.repository = 'example/project\n';}, data => {data.base_sha = 'not a sha';}];
  for (const mutate of mutations) {
    const data = structuredClone(original);
    mutate(data);
    f.write(data);
    await assert.rejects(f.post());
  }
  fs.writeFileSync(f.dataFile, '{"invalid":');
  await assert.rejects(f.post());
  fs.writeFileSync(f.dataFile, 'x'.repeat(65537));
  await assert.rejects(f.post());
  assert.deepEqual(f.state.requests, []);
  assert.ok(!fs.existsSync(path.join(f.directory, 'PWNED')));
});

test('artifact identifiers must match the authenticated triggering run', async t => {
  const f = await fixture(t);
  const original = f.read();
  for (const [key, value] of [['repository', 'other/project'], ['head_repository', 'other/project'],
    ['run_id', 124], ['run_attempt', 2], ['head_sha', 'c'.repeat(40)]]) {
    f.write({...original, [key]: value});
    await assert.rejects(f.post());
  }
  assert.deepEqual(f.state.writes, []);
});

test('wrong workflows, events, conclusions and missing or duplicate artifacts are rejected', async t => {
  const f = await fixture(t);
  const run = structuredClone(f.state.run);
  for (const [key, value] of [['path', '.github/workflows/attacker.yml'], ['event', 'push'],
    ['status', 'in_progress'], ['conclusion', 'cancelled'], ['conclusion', 'failure'], ['run_attempt', 2]]) {
    f.state.run = {...run, [key]: value};
    await assert.rejects(f.post());
  }
  f.state.run = run;
  const artifact = f.state.artifacts[0];
  for (const artifacts of [[], [artifact, {...artifact, id: 790}], [{...artifact, expired: true}],
    [{...artifact, size_in_bytes: 999999999}], [{...artifact, name: 'wrong-attempt'}]]) {
    f.state.artifacts = artifacts;
    await assert.rejects(f.post());
  }
  assert.deepEqual(f.state.writes, []);
});

test('PR authors and associations are validated, including fork and empty-association cases', async t => {
  const f = await fixture(t);
  const pr = structuredClone(f.state.pr);
  for (const mutate of [value => {value.user.login = 'human';}, value => {value.number = 43;},
    value => {value.base.repo.full_name = 'other/project';}, value => {value.head.repo.full_name = 'fork/project';},
    value => {value.head.ref = 'other-branch';}]) {
    f.state.pr = structuredClone(pr);
    mutate(f.state.pr);
    await assert.rejects(f.post());
  }
  f.state.pr = pr;
  f.state.run.pull_requests = [{number: 43}];
  await assert.rejects(f.post());
  assert.deepEqual(f.state.writes, []);
});

test('closed PRs, changed heads and changed bases never get stale comments', async t => {
  const f = await fixture(t);
  const original = structuredClone(f.state.pr);
  for (const mutate of [pr => {pr.state = 'closed';}, pr => {pr.head.sha = 'c'.repeat(40);},
    pr => {pr.base.sha = 'c'.repeat(40);}]) {
    f.state.pr = structuredClone(original);
    mutate(f.state.pr);
    assert.equal(await f.post(), 'stale');
  }
  assert.deepEqual(f.state.writes, []);
});

test('artifact strings render as inert text and the repair path is shell quoted', async t => {
  const f = await fixture(t, gateReport('needs-review'));
  const data = f.read();
  data.findings.items[0].detail = '[click](https://evil.invalid) @everyone <script>alert(1)</script> `x`';
  data.project = "project 'quoted' $(touch PWNED)";
  f.write(data);
  assert.equal(await f.post(), 'created');
  const body = f.state.comments[0].body;
  assert.ok(!body.includes('[click]') && !body.includes('@everyone') && !body.includes('<script>'));
  assert.ok(!body.includes('https://evil.invalid'));
  assert.ok(body.includes("--repo 'project '\\''quoted'\\'' $(touch PWNED)'"));
  assert.ok(!fs.existsSync(path.join(f.directory, 'PWNED')));
});

test('symlinks, symlinked directories and non-regular artifact files are rejected', async t => {
  const f = await fixture(t);
  const target = path.join(f.directory, 'target.json');
  fs.renameSync(f.dataFile, target);
  fs.symlinkSync(target, f.dataFile);
  await assert.rejects(f.post(), /symlink/);
  fs.unlinkSync(f.dataFile);
  fs.mkdirSync(f.dataFile);
  await assert.rejects(f.post(), /regular file/);
  fs.rmdirSync(f.dataFile);
  fs.renameSync(target, f.dataFile);
  const alias = path.join(f.directory, 'artifact-alias');
  fs.symlinkSync(f.environment.INPUT_ARTIFACT_PATH, alias);
  f.environment.INPUT_ARTIFACT_PATH = alias;
  await assert.rejects(f.post(), /symlink/);
  assert.deepEqual(f.state.requests, []);
});

test('API failures and redirects fail closed without sending the token elsewhere', async t => {
  const f = await fixture(t);
  for (const status of [403, 429, 500, 302]) {
    f.state.respond = (_request, response) => {
      response.writeHead(status, {location: 'https://github.com/forbidden'}).end('{}');
      return true;
    };
    await assert.rejects(f.post());
  }
  assert.equal(f.state.requests.length, 4);
  assert.deepEqual(f.state.writes, []);
});

test('event mismatches are rejected and multiple old sticky comments never cause another', async t => {
  const f = await fixture(t);
  const event = recorded('workflow-run.json');
  fs.writeFileSync(f.eventPath, JSON.stringify({...event, action: 'requested'}));
  await assert.rejects(f.post());
  fs.writeFileSync(f.eventPath, JSON.stringify(event));
  f.state.comments = [1, 2].map(id => ({id, body: marker, user: {login: 'github-actions[bot]', type: 'Bot'}}));
  await assert.rejects(f.post(), /Multiple sticky/);
  assert.deepEqual(f.state.writes, []);
});

test('a PR changed during comment pagination is rechecked before a write', async t => {
  const f = await fixture(t);
  f.state.respond = request => {
    if (request.url.includes('/comments')) f.state.pr.head.sha = 'c'.repeat(40);
    return false;
  };
  assert.equal(await f.post(), 'stale');
  assert.deepEqual(f.state.writes, []);
});
