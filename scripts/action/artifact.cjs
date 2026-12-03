'use strict';

const fs = require('node:fs');
const path = require('node:path');
const {validate} = require('./pr-schema.cjs');

function excerpt(value, limit) {
  return String(value ?? '').replace(/[\x00-\x1f\x7f]/g, ' ').slice(0, limit);
}

function findings(report) {
  const entries = report?.anti_cheat?.findings || [];
  const counts = {hard: 0, soft: 0, info: 0, items: []};
  for (const entry of entries) {
    if (!Object.hasOwn(counts, entry.severity) || entry.severity === 'items') {
      throw new Error('Invalid gate finding severity');
    }
    counts[entry.severity]++;
  }
  counts.items = entries.slice(0, 10).map(entry => ({
    severity: entry.severity, rule: excerpt(entry.rule, 100),
    path: excerpt(entry.excerpts?.[0]?.path || entry.paths?.[0], 200),
    line: entry.excerpts?.[0]?.line || 0, detail: excerpt(entry.details?.[0], 300),
  }));
  return counts;
}

function writeArtifact(directory, context, report, verdict, markdown) {
  const data = validate({
    schema: 'upgrade-anything/pr-comment@1', repository: context.repository,
    head_repository: context.head.repository, pr: context.pr,
    run_id: context.run_id, run_attempt: context.run_attempt,
    base_sha: context.base.sha, head_sha: context.head.sha, project: context.project, verdict,
    tests: {status: report?.tests?.status || 'unverified',
      before: report?.tests?.baseline_test_count ?? null, after: report?.tests?.current_test_count ?? null},
    findings: findings(report),
  });
  fs.mkdirSync(directory, {recursive: true});
  fs.writeFileSync(path.join(directory, 'comment.json'), `${JSON.stringify(data, null, 2)}\n`);
  fs.writeFileSync(path.join(directory, 'report.md'), markdown);
  return directory;
}

module.exports = {writeArtifact};
