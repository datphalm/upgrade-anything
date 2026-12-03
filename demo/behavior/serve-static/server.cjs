const http = require('http')
const path = require('path')

const entry = path.resolve(process.cwd(), process.argv[2])
const root = path.resolve(process.cwd(), process.argv[3])
const port = Number(process.argv[4])
const serveStatic = require(entry)
const middleware = serveStatic(root, { fallthrough: false, index: 'index.html' })

const server = http.createServer((request, response) => {
  middleware(request, response, (error) => {
    if (error) {
      response.statusCode = error.status || 500
      response.end(error.message)
      return
    }
    response.statusCode = 404
    response.end('Not Found')
  })
})

server.listen(port, '127.0.0.1')
