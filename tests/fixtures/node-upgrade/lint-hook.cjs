const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = process.cwd();
const project = JSON.parse(fs.readFileSync(path.join(root, 'package.json'), 'utf8'));
let directory = root;
while (true) {
  const boundary = path.join(directory, '.eslintrc.json');
  if (fs.existsSync(boundary) && JSON.parse(fs.readFileSync(boundary, 'utf8')).root) break;
  const manifest = path.join(directory, 'package.json');
  if (directory !== root && fs.existsSync(manifest)) {
    const ancestor = JSON.parse(fs.readFileSync(manifest, 'utf8'));
    assert.notEqual(ancestor.name, project.name, 'lint configuration leaked from the original checkout');
  }
  const parent = path.dirname(directory);
  if (parent === directory) break;
  directory = parent;
}
fs.mkdirSync(path.join(root, '.upgrade'), { recursive: true });
fs.writeFileSync(path.join(root, '.upgrade/lint-hook-ran'), 'passed\n');
