// For tools/pond.sh: site/ under /gaga/ (tang as well as tang.html), and what is asked of /gaga/pond/ goes on to the server. Is there a
// gaga.wasm that has just been built, the page gets that one and not the one in site/.
//   node tools/pond.mjs PORT WORKERPORT
import { createServer, request } from 'node:http'
import { readFile } from 'node:fs/promises'
import { connect } from 'node:net'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'

const [port, worker] = process.argv.slice(2).map(Number), site = fileURLToPath(new URL('../site/', import.meta.url))
const BUILT = join(site, '../target/page/wasm32-unknown-unknown/release/gaga.wasm')
const KIND = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.woff2': 'font/woff2' }
const server = createServer(async (q, a) => {
  const path = decodeURIComponent(new URL(q.url, 'http://x').pathname)
  if (path.startsWith('/gaga/pond/')) return q.pipe(request({ port: worker, path: q.url, method: q.method, headers: q.headers }, r => { a.writeHead(r.statusCode, r.headers); r.pipe(a) }).on('error', () => a.writeHead(502).end()))
  const name = normalize(path.replace(/^\/gaga\/?/, '') || 'index.html').replace(/^(\.\.[/\\])+/, '')
  for (const f of [...name === 'gaga.wasm' ? [BUILT] : [], join(site, name), join(site, `${name}.html`)]) {
    try {
      const file = await readFile(f)
      return a.writeHead(200, { 'Content-Type': KIND[extname(f)] ?? 'application/octet-stream', 'Cache-Control': 'no-store' }).end(file)
    } catch { /* the next one */ }
  }
  a.writeHead(404).end()
})
server.on('upgrade', (q, socket, head) => {
  const to = connect(worker, '127.0.0.1', () => {
    to.write(`${q.method} ${q.url} HTTP/1.1\r\n${q.rawHeaders.reduce((o, h, i) => o + h + (i % 2 ? '\r\n' : ': '), '')}\r\n`)
    to.write(head)
    socket.pipe(to).pipe(socket)
  })
  for (const [one, other] of [[to, socket], [socket, to]]) one.on('error', () => other.destroy())
})
server.listen(port, '127.0.0.1', () => console.log(`http://127.0.0.1:${port}/gaga/tang`))
