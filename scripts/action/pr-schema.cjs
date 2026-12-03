'use strict';

const fs = require('node:fs');
const path = require('node:path');

const verdicts = ['verified', 'cheated', 'regression', 'needs-review', 'unverified', 'pre-existing-failure'];
const severities = ['hard', 'soft', 'info'];

function requireValue(condition, message) {
  if (!condition) throw new Error(message);
}

function object(value, keys) {
  requireValue(value && typeof value === 'object' && !Array.isArray(value) &&
    Object.keys(value).sort().join(',') === keys.split(',').sort().join(','), 'Invalid report fields');
}

function text(value, limit) {
  return typeof value === 'string' && value.length <= limit && !/[\x00-\x1f\x7f]/.test(value);
}

function integer(value, minimum = 0) {
  return Number.isSafeInteger(value) && value >= minimum && value <= 1000000000;
}

function identity(value) {
  return Number.isSafeInteger(value) && value > 0;
}

function projectPath(value) {
  return text(value, 200) && value.length > 0 && !path.posix.isAbsolute(value) &&
    !value.includes('\\') && !value.split('/').includes('..');
}

function validate(report) {
  object(report, 'schema,repository,head_repository,pr,run_id,run_attempt,base_sha,head_sha,project,verdict,tests,findings');
  requireValue(report.schema === 'upgrade-anything/pr-comment@1', 'Unsupported PR report schema');
  for (const key of ['repository', 'head_repository']) {
    requireValue(text(report[key], 200) && /^[\w.-]+\/[\w.-]+$/.test(report[key]), 'Invalid report repository');
  }
  requireValue(['pr', 'run_id', 'run_attempt'].every(key => identity(report[key])), 'Invalid report identity');
  requireValue(['base_sha', 'head_sha'].every(key => /^[a-f0-9]{40}$/.test(report[key])), 'Invalid report SHA');
  requireValue(projectPath(report.project) && verdicts.includes(report.verdict), 'Invalid project or verdict');
  object(report.tests, 'status,before,after');
  requireValue(['passed', 'regression', 'unverified', 'pre-existing-failure'].includes(report.tests.status), 'Invalid test status');
  requireValue(['before', 'after'].every(key => report.tests[key] === null || integer(report.tests[key])), 'Invalid test count');
  validateFindings(report.findings);
  requireValue(report.verdict !== 'verified' ||
    (report.tests.status === 'passed' && report.findings.hard === 0 && report.findings.soft === 0),
  'Verified report contains blocking checks');
  requireValue(report.findings.hard === 0 || report.verdict === 'cheated', 'Hard findings require cheated');
  requireValue(report.findings.soft === 0 || ['cheated', 'regression', 'needs-review'].includes(report.verdict),
    'Soft findings require review or a higher verdict');
  requireValue(report.tests.status !== 'regression' || ['cheated', 'regression'].includes(report.verdict),
    'Test regression cannot be downgraded');
  return report;
}

function validateFindings(findings) {
  object(findings, 'hard,soft,info,items');
  requireValue(severities.every(key => integer(findings[key])), 'Invalid finding count');
  requireValue(Array.isArray(findings.items) && findings.items.length <= 10, 'Too many finding excerpts');
  for (const item of findings.items) {
    object(item, 'severity,rule,path,line,detail');
    requireValue(severities.includes(item.severity) && text(item.rule, 100) && item.rule.length > 0 &&
      text(item.path, 200) && text(item.detail, 300) && integer(item.line), 'Invalid finding excerpt');
  }
  for (const severity of severities) {
    requireValue(findings.items.filter(item => item.severity === severity).length <= findings[severity],
      'Inconsistent finding count');
  }
}

function readJson(file, limit) {
  requireValue(fs.realpathSync(file) === path.resolve(file), 'Report path contains a symlink');
  const descriptor = fs.openSync(file, fs.constants.O_RDONLY | fs.constants.O_NOFOLLOW | fs.constants.O_NONBLOCK);
  try {
    const stat = fs.fstatSync(descriptor);
    requireValue(stat.isFile() && stat.size <= limit, 'Report is not a bounded regular file');
    const buffer = Buffer.alloc(limit + 1);
    const length = fs.readSync(descriptor, buffer, 0, buffer.length, 0);
    requireValue(length <= limit, 'Report is too large');
    return JSON.parse(buffer.subarray(0, length).toString('utf8'));
  } finally {
    fs.closeSync(descriptor);
  }
}

module.exports = {validate, readJson, requireValue, identity, projectPath};
