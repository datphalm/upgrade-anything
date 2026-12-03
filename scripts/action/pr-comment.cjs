'use strict';

const {requireValue, identity} = require('./pr-schema.cjs');
const {pages} = require('./github.cjs');

const marker = '<!-- upgrade-anything:dependency-gate@1 -->';

function safeText(value) {
  return String(value).replace(/[&<>"'`\\[\]()!*_|~@.:\r\n]/g, character => `&#${character.charCodeAt(0)};`);
}

function render(report, artifact) {
  const counts = report.findings;
  const run = `https://github.com/${report.repository}/actions/runs/${report.run_id}`;
  const count = value => value === null ? 'unverified (runner did not report a count)' : String(value);
  const lines = [marker, `<!-- run:${report.run_id} attempt:${report.run_attempt} -->`,
    '### upgrade-anything dependency gate', '', `Verdict: **${report.verdict}**`, '',
    `Tests: **${count(report.tests.before)} → ${count(report.tests.after)}** (${report.tests.status}).`, '',
    `Findings: **${counts.hard} hard, ${counts.soft} soft, ${counts.info} informational**.`, ''];
  for (const item of counts.items) {
    const location = item.path ? ` — ${safeText(item.path)}${item.line ? `:${item.line}` : ''}` : '';
    lines.push(`- ${item.severity}: ${safeText(item.rule)}${location}. ${safeText(item.detail)}`);
  }
  if (counts.hard + counts.soft + counts.info > counts.items.length) lines.push('', 'More findings are in the full report.');
  lines.push('', `[Full report (artifact)](${run}/artifacts/${artifact.id}) · [Gate run](${run})`, '',
    `Evaluated PR head: \`${report.head_sha}\`.`);
  if (report.verdict !== 'verified') {
    const project = report.project.replace(/'/g, "'\\''");
    lines.push('', 'To repair locally with your configured agent, prepare the targeted plan and base freeze as described in the dependency-bot README, check out the PR branch, then run:', '',
      '```sh', `upgrade-anything go --repo '${project}' --next --agent 'opencode run "$(cat {task})"'`, '```');
  }
  return `${lines.join('\n')}\n`;
}

async function validateRun(api, repository, event, report, workflow) {
  requireValue(event.action === 'completed' && event.repository?.full_name === repository &&
    identity(event.workflow_run?.id), 'Invalid workflow_run event');
  const run = await api('GET', `/repos/${repository}/actions/runs/${event.workflow_run.id}`);
  requireValue(run.id === event.workflow_run.id && run.run_attempt === event.workflow_run.run_attempt &&
    run.repository?.full_name === repository && run.event === 'pull_request' && run.status === 'completed' &&
    (run.path === workflow || run.path?.startsWith(`${workflow}@`)) &&
    ['success', 'failure'].includes(run.conclusion), 'Unexpected gate workflow run');
  requireValue(report.repository === repository && report.run_id === run.id && report.run_attempt === run.run_attempt &&
    report.head_sha === run.head_sha && report.head_repository === run.head_repository?.full_name,
  'Report does not belong to the triggering run');
  requireValue(report.verdict !== 'verified' || run.conclusion === 'success', 'Failed workflow cannot verify a PR');
  const artifacts = await pages(api, `/repos/${repository}/actions/runs/${run.id}/artifacts`, 'artifacts');
  const matches = artifacts.filter(item => item.name === `upgrade-anything-pr-report-${run.run_attempt}`);
  requireValue(matches.length === 1 && identity(matches[0].id) && matches[0].expired === false &&
    Number.isSafeInteger(matches[0].size_in_bytes) && matches[0].size_in_bytes > 0 &&
    matches[0].size_in_bytes <= 16 * 1024 * 1024, 'Missing, ambiguous, expired or oversized report artifact');
  return {run, artifact: matches[0]};
}

async function currentPullRequest(api, repository, report, run, botLogins) {
  const pr = await api('GET', `/repos/${repository}/pulls/${report.pr}`);
  requireValue(pr.number === report.pr && pr.base?.repo?.full_name === repository &&
    pr.head?.repo?.full_name === report.head_repository && botLogins.includes(pr.user?.login) &&
    pr.head.ref === run.head_branch, 'Report is not for an allowed dependency-bot PR');
  if (run.pull_requests?.length) {
    requireValue(run.pull_requests.some(item => item.number === report.pr), 'PR is not associated with the gate run');
  }
  return pr.state === 'open' && pr.head.sha === report.head_sha && pr.base.sha === report.base_sha;
}

function newerComment(body, report) {
  const match = body.match(/<!-- run:(\d+) attempt:(\d+) -->/);
  return match && (BigInt(match[1]) > BigInt(report.run_id) ||
    (BigInt(match[1]) === BigInt(report.run_id) && BigInt(match[2]) > BigInt(report.run_attempt)));
}

async function postComment({api, repository, event, report, workflow, botLogins}) {
  const {run, artifact} = await validateRun(api, repository, event, report, workflow);
  if (!await currentPullRequest(api, repository, report, run, botLogins)) return 'stale';
  const comments = await pages(api, `/repos/${repository}/issues/${report.pr}/comments`);
  const existing = comments.filter(item => item.user?.type === 'Bot' &&
    item.user.login === 'github-actions[bot]' && typeof item.body === 'string' && item.body.startsWith(marker));
  requireValue(existing.length <= 1, 'Multiple sticky comments already exist');
  const comment = existing[0];
  if (comment && newerComment(comment.body, report)) return 'stale';
  const body = render(report, artifact);
  if (comment?.body === body) return 'unchanged';
  // Recheck after pagination so a superseded commit cannot replace the current verdict.
  if (!await currentPullRequest(api, repository, report, run, botLogins)) return 'stale';
  if (comment) {
    requireValue(identity(comment.id), 'Invalid existing comment identity');
    await api('PATCH', `/repos/${repository}/issues/comments/${comment.id}`, {body});
    return 'updated';
  }
  await api('POST', `/repos/${repository}/issues/${report.pr}/comments`, {body});
  return 'created';
}

module.exports = {postComment, render, marker};
