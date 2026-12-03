const path = require('node:path');
const {spawnSync} = require('node:child_process');

const option = {help: '--help', version: '--version'}[process.argv[2]];
if (!option) throw new Error('unknown CLI case');
const result = spawnSync(process.execPath, [path.resolve('bin/http-server'), option], {
  encoding: 'utf8', timeout: 10000
});
if (result.error) throw result.error;
process.stdout.write(result.stdout);
process.stderr.write(result.stderr);
process.exitCode = result.status === null ? 1 : result.status;
