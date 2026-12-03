'use strict';

const fs = require('node:fs');
const path = require('node:path');
const {readJson, statePath, output} = require('./context.cjs');
const {writeArtifact} = require('./artifact.cjs');

function fenced(value, language = '') {
  const text = String(value);
  const length = (text.match(/`+/g) || []).reduce((longest, run) => Math.max(longest, run.length + 1), 3);
  const fence = '`'.repeat(length);
  return `${fence}${language}\n${text}\n${fence}\n`;
}

function errors() {
  const messages = [];
  for (const stage of ['build', 'base', 'freeze', 'head', 'gate']) {
    const failure = readJson(`${stage}-error.json`);
    const outcome = process.env[`UPGRADE_${stage.toUpperCase()}_OUTCOME`];
    if (failure) messages.push(`${stage}: ${failure.message}`);
    else if (outcome && outcome !== 'success' && !(stage === 'gate' && readJson('gate.json'))) {
      messages.push(`${stage}: ${outcome}`);
    }
  }
  return messages;
}

function baseline(context) {
  const file = path.join(process.env.GITHUB_WORKSPACE, context.base.path,
    context.project, '.upgrade/baseline/baseline.json');
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')).test : null;
}

function render(context, report, before, messages) {
  const verdict = !report || (messages.length && ['verified', 'pre-existing-failure'].includes(report.verdict)) ?
    'unverified' : report.verdict;
  const lines = ['# upgrade-anything dependency gate', '', `Verdict: **${verdict}**`, '',
    `Base: ${context.base.repository} at ${context.base.sha}`, '',
    `Head: ${context.head.repository} at ${context.head.sha}`, ''];
  if (messages.length || !report) lines.push('## Checks that could not complete', '',
    fenced(messages.join('\n') || 'No gate report was produced.'));
  if (before) lines.push('## Tests before upgrade', '', fenced(JSON.stringify(before, null, 2), 'json'));
  if (report) {
    lines.push('## Tests after upgrade', '', fenced(JSON.stringify(report.tests, null, 2), 'json'),
      '## Behavior drift', '', report.oracle ? fenced(JSON.stringify(report.oracle, null, 2), 'json') : 'No behavior recording.\n',
      '## Anti-cheat findings and diff excerpts', '', fenced(JSON.stringify(report.anti_cheat, null, 2), 'json'),
      '## Advisory', '', fenced(JSON.stringify(report.advisory, null, 2), 'json'));
  }
  return {verdict, markdown: `${lines.join('\n')}\n`};
}

function summarize(context) {
  const report = readJson('gate.json');
  const messages = errors();
  let before;
  try {
    before = baseline(context);
  } catch {
    messages.push('The frozen test baseline could not be read.');
  }
  const {verdict, markdown} = render(context, report, before, messages);
  const file = statePath('report.md');
  fs.writeFileSync(file, markdown);
  const artifact = writeArtifact(statePath('pr-report'), context, report, verdict, markdown);
  const summary = Buffer.byteLength(markdown) <= 1000000 ? markdown :
    `# upgrade-anything dependency gate\n\nVerdict: **${verdict}**\n\n` +
    'The report exceeds the job summary limit. Upload the report-path output as an artifact.\n';
  fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, summary);
  output('verdict', verdict);
  output('report-path', file);
  output('artifact-path', artifact);
  if (report) output('gate-json', statePath('gate.json'));
  if (verdict !== 'verified') process.exitCode = 1;
}

module.exports = {summarize};
