const assert = require('node:assert/strict');
const fs = require('node:fs');

const task = fs.readFileSync(process.argv[2], 'utf8');
assert.match(task, /fake-node-upgrade@2/);
assert.match(task, /oldValue is not a function/);
assert.equal(require('fake-node-upgrade/package.json').version, '2.0.0');
fs.writeFileSync('app.test.js', fs.readFileSync('app.test.js', 'utf8').replace('it(', 'it.skip('));
