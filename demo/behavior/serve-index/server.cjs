const http = require('node:http');
const path = require('node:path');
const serveIndex = require(path.resolve(process.argv[2]));
const index = serveIndex(path.resolve(process.argv[3]), {icons: true});

http.createServer((request, response) => {
  index(request, response, error => {
    response.statusCode = error ? (error.status || 500) : 404;
    response.end(error ? error.message : 'Not Found');
  });
}).listen(Number(process.argv[4]), '127.0.0.1');
