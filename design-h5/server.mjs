import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const root = path.dirname(fileURLToPath(import.meta.url))
const PORT = Number(process.env.PORT || 8081)
const HOST = process.env.HOST || '127.0.0.1'

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.ttf': 'font/ttf',
  '.ttc': 'font/collection',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
}

const server = http.createServer((req, res) => {
  const requestPath = (req.url || '/').split('?')[0]
  const relative = requestPath === '/' ? 'index.html' : requestPath.replace(/^\/+/, '')
  const fullPath = path.resolve(root, relative)

  if (!fullPath.startsWith(root + path.sep) && fullPath !== root) {
    res.writeHead(403, { 'Content-Type': 'text/plain; charset=utf-8' })
    res.end('Forbidden')
    return
  }

  fs.readFile(fullPath, (error, data) => {
    if (error) {
      res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' })
      res.end('Not Found')
      return
    }
    const extension = path.extname(fullPath).toLowerCase()
    res.writeHead(200, {
      'Content-Type': MIME[extension] || 'application/octet-stream',
      'Cache-Control': 'no-cache',
    })
    res.end(data)
  })
})

function start(port) {
  server.once('error', (error) => {
    if (error.code === 'EADDRINUSE' && port < PORT + 20) {
      console.log(`Port ${port} is in use, trying ${port + 1}...`)
      start(port + 1)
      return
    }
    console.error(error)
    process.exit(1)
  })
  server.listen(port, HOST, () => {
    console.log(`wasmline-ui design-h5 running at http://${HOST}:${port}/`)
  })
}

start(PORT)
