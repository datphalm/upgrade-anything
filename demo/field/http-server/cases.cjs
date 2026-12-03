const fs = require('node:fs');
const http = require('node:http');
const path = require('node:path');
const zlib = require('node:zlib');

const createServer = require(path.resolve('lib/http-server')).createServer;
const group = process.argv[2];

function request(server, pathname, headers = {}, method = 'GET') {
  return new Promise((resolve, reject) => {
    const pending = http.request({
      host: '127.0.0.1', port: server.address().port, path: pathname, headers, method
    }, response => {
      const chunks = [];
      response.on('data', chunk => chunks.push(chunk));
      response.on('end', () => {
        const selected = {};
        for (const name of ['cache-control', 'content-type', 'content-encoding', 'content-length', 'location']) {
          if (response.headers[name] !== undefined) selected[name] = response.headers[name];
        }
        resolve({path: pathname, method, request_headers: headers, status: response.statusCode,
          headers: selected, body_base64: Buffer.concat(chunks).toString('base64')});
      });
    });
    pending.on('error', reject);
    pending.setTimeout(5000, () => pending.destroy(new Error('local request timeout')));
    pending.end();
  });
}

async function main() {
  const state = path.resolve('.upgrade');
  fs.mkdirSync(state, {recursive: true});
  const root = fs.mkdtempSync(path.join(state, 'http-field-'));
  const fixture = path.join(__dirname, 'public');
  fs.cpSync(fixture, root, {recursive: true});
  const script = fs.readFileSync(path.join(root, 'script.js'));
  fs.writeFileSync(path.join(root, 'script.js.gz'), zlib.gzipSync(script, {mtime: 0}));
  fs.writeFileSync(path.join(root, 'script.js.br'), zlib.brotliCompressSync(script));
  for (const name of fs.readdirSync(root)) fs.utimesSync(path.join(root, name), 1600000000, 1600000000);
  const options = {root, cache: -1, gzip: true, brotli: true};
  if (group === 'custom-file') options.mimetypes = path.join(root, 'custom.types');
  if (group === 'custom-object') options.mimetypes = {'application/x-field-opml': ['opml']};
  const server = createServer(options).server;
  try {
    await new Promise((resolve, reject) => {
      server.once('error', reject);
      server.listen(0, '127.0.0.1', resolve);
    });
    const cases = [];
    if (group === 'defaults') {
      cases.push(await request(server, '/'));
      cases.push(await request(server, '/style.css'));
      cases.push(await request(server, '/script.js', {}, 'HEAD'));
      cases.push(await request(server, '/payload.unknown'));
      cases.push(await request(server, '/script.js', {'accept-encoding': 'gzip'}));
      cases.push(await request(server, '/script.js', {'accept-encoding': 'br'}));
      cases.push(await request(server, '/missing'));
    } else if (['custom-file', 'custom-object'].includes(group)) {
      cases.push(await request(server, '/custom.opml'));
    } else {
      throw new Error('unknown case group');
    }
    console.log(JSON.stringify({schema: 'upgrade-anything/http-server-behavior@1', group, cases}));
  } finally {
    await new Promise(resolve => server.close(resolve));
    fs.rmSync(root, {recursive: true, force: true});
  }
}

main().catch(error => { console.error(error.message); process.exitCode = 1; });
