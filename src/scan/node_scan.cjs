const fs = require('node:fs');
const path = require('node:path');
const { createRequire } = require('node:module');

const [root, packageName, target] = process.argv.slice(1);
const extensions = new Set(['.js', '.cjs', '.mjs', '.jsx', '.ts', '.tsx', '.mts', '.cts']);
const ignored = new Set(['.git', '.upgrade', '.venv', 'venv', 'node_modules', 'dist', 'build', 'coverage']);
const uses = [];
const parseErrors = [];
let detectedVersion = null;
let packageRoot = null;
let targetAvailable = false;
let runtimeExports = new Set();
let declarationExports = new Set();

function compare(left, right) {
  return left < right ? -1 : left > right ? 1 : 0;
}

function packageDirectory(start) {
  let current = start;
  while (current && current !== path.dirname(current)) {
    const manifest = path.join(current, 'package.json');
    if (fs.existsSync(manifest)) {
      try {
        const parsed = JSON.parse(fs.readFileSync(manifest, 'utf8'));
        if (parsed.name === packageName) return current;
      } catch (_) {}
    }
    current = path.dirname(current);
  }
  return null;
}

try {
  const localPackage = path.join(root, 'node_modules', packageName);
  if (fs.existsSync(path.join(localPackage, 'package.json'))) packageRoot = localPackage;
  else {
    const resolved = require.resolve(packageName, { paths: [root] });
    packageRoot = packageDirectory(path.dirname(resolved));
  }
  if (packageRoot) {
    const manifest = JSON.parse(fs.readFileSync(path.join(packageRoot, 'package.json'), 'utf8'));
    detectedVersion = manifest.version || null;
    targetAvailable = detectedVersion === target;
    if (targetAvailable) {
      try {
        const loaded = createRequire(path.join(root, '__upgrade_anything_scan__.cjs'))(packageName);
        runtimeExports = new Set(Object.keys(loaded || {}));
        if (typeof loaded === 'function') runtimeExports.add('default');
      } catch (_) {}
      const declarationFiles = [];
      function collectDeclarations(directory) {
        if (declarationFiles.length > 1000) return;
        for (const entry of fs.readdirSync(directory, { withFileTypes: true }).sort((a, b) => compare(a.name, b.name))) {
          const full = path.join(directory, entry.name);
          if (entry.isDirectory()) collectDeclarations(full);
          else if (entry.isFile() && entry.name.endsWith('.d.ts')) declarationFiles.push(full);
        }
      }
      collectDeclarations(packageRoot);
      for (const filename of declarationFiles) {
        const text = fs.readFileSync(filename, 'utf8');
        collectExportNames(text, declarationExports);
      }
      const sourceEntries = [manifest.main, manifest.module, ...exportTargets(manifest.exports)];
      for (const relative of sourceEntries.filter((entry) => typeof entry === 'string')) {
        const filename = packageFile(relative);
        if (!filename || filename.endsWith('.d.ts')) continue;
        try {
          collectExportNames(fs.readFileSync(filename, 'utf8'), runtimeExports);
        } catch (_) {}
      }
    }
  }
} catch (_) {}

function collectExportNames(text, names) {
  for (const match of text.matchAll(/\bexport\s+(?:declare\s+)?(?:abstract\s+)?(?:class|function|const|let|var|interface|type|enum|namespace)\s+([\w$]+)/g)) names.add(match[1]);
  for (const match of text.matchAll(/\bexport\s*\{([^}]+)\}/g)) {
    for (const item of match[1].split(',')) {
      const name = item.trim().split(/\s+as\s+/).pop();
      if (name && /^[\w$]+$/.test(name)) names.add(name);
    }
  }
  for (const match of text.matchAll(/\b(?:module\.)?exports\.([\w$]+)\s*=/g)) names.add(match[1]);
  const objectExports = text.match(/\bmodule\.exports\s*=\s*\{([^}]*)\}/);
  if (objectExports) {
    for (const item of objectExports[1].split(',')) {
      const name = item.trim().split(/\s*:\s*/)[0];
      if (/^[\w$]+$/.test(name)) names.add(name);
    }
  }
  if (/\bexport\s+default\b|\bexport\s*=/.test(text)) names.add('default');
}

function exportTargets(value) {
  const targets = [];
  if (typeof value === 'string') targets.push(value);
  else if (Array.isArray(value)) value.forEach((entry) => targets.push(...exportTargets(entry)));
  else if (value && typeof value === 'object') {
    Object.keys(value).sort().forEach((key) => targets.push(...exportTargets(value[key])));
  }
  return targets;
}

function packageFile(relative) {
  if (!relative.startsWith('./')) return null;
  const base = path.resolve(packageRoot, relative);
  if (!base.startsWith(packageRoot + path.sep)) return null;
  for (const candidate of [base, base + '.js', base + '.mjs', base + '.cjs', base + '.d.ts']) {
    if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) return candidate;
  }
  return null;
}

function isPackageSpecifier(specifier) {
  return specifier === packageName || specifier.startsWith(packageName + '/');
}

function lineAt(text, index) {
  return text.slice(0, index).split('\n').length;
}

function add(file, text, index, specifier, symbol) {
  if (!isPackageSpecifier(specifier)) return;
  if (specifier === packageName + '/package.json') return;
  let available = null;
  if (targetAvailable && packageRoot) {
    let moduleAvailable;
    try {
      createRequire(path.join(root, '__upgrade_anything_scan__.cjs')).resolve(specifier);
      moduleAvailable = true;
    } catch (_) {
      moduleAvailable = specifier === packageName;
    }
    if (moduleAvailable) {
      if (symbol === null) available = true;
      else if (symbol === 'default') {
        const manifest = JSON.parse(fs.readFileSync(path.join(packageRoot, 'package.json'), 'utf8'));
        available = declarationExports.has('default') || runtimeExports.has('default') || manifest.type !== 'module';
      } else {
        available = runtimeExports.has(symbol) || declarationExports.has(symbol);
      }
    }
  }
  uses.push({
    file: path.relative(root, file).split(path.sep).join('/'),
    line: lineAt(text, index), module: specifier, symbol, available,
  });
}

function namesFromClause(clause) {
  const names = [];
  const trimmed = clause.trim().replace(/^type\s+/, '');
  if (!trimmed || trimmed.startsWith('*')) return names;
  const braces = trimmed.match(/\{([^}]*)\}/);
  const before = trimmed.split('{')[0].replace(/,$/, '').trim();
  if (before) names.push('default');
  if (braces) {
    for (const item of braces[1].split(',')) {
      const name = item.trim().replace(/^type\s+/, '').split(/\s+as\s+/)[0];
      if (name && /^[\w$]+$/.test(name)) names.push(name);
    }
  }
  return names;
}

function scanFile(filename) {
  let text;
  try { text = fs.readFileSync(filename, 'utf8'); }
  catch (error) { parseErrors.push(path.relative(root, filename) + ': ' + error.message); return; }
  const namespaces = [];
  const importPattern = /\b(?:import|export)\s+([\s\S]*?)\s+from\s*(['"])([^'"]+)\2/g;
  for (const match of text.matchAll(importPattern)) {
    const clause = match[1];
    const specifier = match[3];
    const names = namesFromClause(clause);
    if (names.length === 0) add(filename, text, match.index, specifier, null);
    for (const name of names) add(filename, text, match.index, specifier, name);
    const namespace = clause.match(/\*\s+as\s+([\w$]+)/);
    if (namespace && isPackageSpecifier(specifier)) namespaces.push({ name: namespace[1], specifier });
  }
  const destructured = /\b(?:const|let|var)\s*\{([^}]+)\}\s*=\s*require\s*\(\s*(['"])([^'"]+)\2\s*\)/g;
  for (const match of text.matchAll(destructured)) {
    for (const item of match[1].split(',')) {
      const name = item.trim().split(/\s*:\s*/)[0];
      if (/^[\w$]+$/.test(name)) add(filename, text, match.index, match[3], name);
    }
  }
  const assigned = /\b(?:const|let|var)\s+([\w$]+)\s*=\s*require\s*\(\s*(['"])([^'"]+)\2\s*\)/g;
  for (const match of text.matchAll(assigned)) {
    add(filename, text, match.index, match[3], null);
    if (isPackageSpecifier(match[3])) namespaces.push({ name: match[1], specifier: match[3] });
  }
  const assignedImport = /\b(?:const|let|var)\s+([\w$]+)\s*=\s*(?:await\s*)?import\s*\(\s*(['"])([^'"]+)\2\s*\)/g;
  for (const match of text.matchAll(assignedImport)) {
    add(filename, text, match.index, match[3], null);
    if (isPackageSpecifier(match[3])) namespaces.push({ name: match[1], specifier: match[3] });
  }
  const dynamicImport = /\bimport\s*\(\s*(['"])([^'"]+)\1\s*\)/g;
  for (const match of text.matchAll(dynamicImport)) {
    const prefix = text.slice(Math.max(0, match.index - 160), match.index);
    if (/(?:const|let|var)\s+[\w$]+\s*=\s*(?:await\s*)?$/.test(prefix)) continue;
    add(filename, text, match.index, match[2], null);
  }
  const direct = /\brequire\s*\(\s*(['"])([^'"]+)\1\s*\)(?:\s*\.\s*([\w$]+))?/g;
  for (const match of text.matchAll(direct)) {
    const prefix = text.slice(Math.max(0, match.index - 160), match.index);
    if (!match[3] && /(?:const|let|var)\s*(?:[\w$]+|\{[^}]*\})\s*=\s*$/.test(prefix)) continue;
    add(filename, text, match.index, match[2], match[3] || null);
  }
  for (const namespace of namespaces) {
    const member = new RegExp('\\b' + namespace.name.replace(/[$]/g, '\\$') + '\\s*\\.\\s*([\\w$]+)', 'g');
    for (const match of text.matchAll(member)) add(filename, text, match.index, namespace.specifier, match[1]);
  }
}

function walk(directory) {
  let entries;
  try { entries = fs.readdirSync(directory, { withFileTypes: true }).sort((a, b) => compare(a.name, b.name)); }
  catch (error) { parseErrors.push(path.relative(root, directory) + ': ' + error.message); return; }
  for (const entry of entries) {
    const filename = path.join(directory, entry.name);
    if (entry.isDirectory() && !ignored.has(entry.name)) walk(filename);
    else if (entry.isFile() && extensions.has(path.extname(entry.name))) scanFile(filename);
  }
}

walk(root);
uses.sort((a, b) => compare(a.file, b.file) || a.line - b.line || compare(a.module, b.module) || compare(a.symbol || '', b.symbol || ''));
console.log(JSON.stringify({ uses, parse_errors: parseErrors.sort(compare), detected_version: detectedVersion }));
