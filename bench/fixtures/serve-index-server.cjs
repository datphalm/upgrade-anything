const http = require('node:http');

const [entry, fixtures, rawPort] = process.argv.slice(2);
const middleware = require(entry)(fixtures, {icons: true});

http.createServer((request, response) => {
  middleware(request, response, error => {
    if (error) {
      response.statusCode = 500;
      response.end('Internal Server Error');
      return;
    }
    response.statusCode = 404;
    response.end('Not Found');
  });
}).listen(Number(rawPort), '127.0.0.1');
