'use strict';

const {prepare, load, writeJson} = require('./action/context.cjs');
const {build, freeze, gate} = require('./action/run.cjs');
const {summarize} = require('./action/report.cjs');

function main(stage) {
  if (stage === 'prepare') return prepare();
  const context = load();
  switch (stage) {
    case 'build': return build(context);
    case 'freeze': return freeze(context);
    case 'gate': return gate(context);
    case 'summary': return summarize(context);
    default: throw new Error('Unknown action stage');
  }
}

const stage = process.argv[2];
try {
  main(stage);
} catch (error) {
  const message = String(error.message).slice(-16000);
  if (['build', 'freeze', 'gate'].includes(stage)) {
    writeJson(`${stage}-error.json`, {schema: 'upgrade-anything/action-error@1', message});
  }
  console.error(`upgrade-anything action: ${message}`);
  process.exitCode = 1;
}
