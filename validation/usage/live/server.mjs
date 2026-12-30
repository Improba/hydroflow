import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { open, readFile, readdir, writeFile } from 'node:fs/promises'
import { createServer, request } from 'node:http'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import { setTimeout as delay } from 'node:timers/promises'
import { execute, root } from '../runner/catalog.mjs'

const readmePath = '/README'
const diagramPath = '/validation/usage/readme/study.svg'

export async function renderReadme(signal) {
  const script = `
from markdown_it import MarkdownIt
from pathlib import Path
md = MarkdownIt("commonmark", {"html": False}).enable("table")
# The only interactive destination is the installed product. Keep other link labels.
md.renderer.rules["link_open"] = lambda *args: "<span>"
md.renderer.rules["link_close"] = lambda *args: "</span>"
print(md.render(Path("README.md").read_text()))
`
  const { stdout } = await execute('python3', ['-B', '-c', script], { cwd: root, signal })
  if (!stdout.includes('<h2>Try it</h2>')) throw new Error('README product entry section missing')
  return '<!doctype html><html lang="en"><meta charset="utf-8"><title>HydroFlow README</title>' +
    '<link rel="icon" href="/study-icon.svg">' +
    '<style>body{max-width:52rem;margin:2rem auto;font:17px/1.5 system-ui;color:#222}img{max-width:100%}pre{overflow:auto}td,th{padding:.35rem;text-align:left}</style>' +
    '<main>' + stdout.replace('<h2>Try it</h2>', '<h2>Try it</h2><p><a href="/">Open HydroFlow Studio</a></p>') + '</main></html>'
}

async function startBackend({ binDir, frontDir, directory, runRoot, signal }) {
  const log = await open(join(directory, 'server.log'), 'a', 0o600)
  const child = spawn(join(binDir, 'hydroflow-server'), ['--port', '0', '--root', runRoot,
    '--studio-dir', frontDir, '--terrain-cache', join(directory, 'terrain-cache')], {
    stdio: ['ignore', 'pipe', log.fd], env: { PATH: process.env.PATH, LANG: 'C.UTF-8',
      HTTPS_PROXY: 'http://127.0.0.1:1', HTTP_PROXY: 'http://127.0.0.1:1', NO_PROXY: '127.0.0.1' },
  })
  const ended = once(child, 'close')
  const lines = createInterface({ input: child.stdout })
  async function close() {
    if (!child.pid || child.exitCode !== null || child.signalCode !== null) return
    child.kill('SIGTERM')
    const hard = setTimeout(() => child.kill('SIGKILL'), 1500)
    try { await ended } finally { clearTimeout(hard) }
  }
  try {
    const timeout = AbortSignal.any([signal, AbortSignal.timeout(10000)])
    const [url] = await Promise.race([once(lines, 'line', { signal: timeout }),
      ended.then(() => { throw new Error('Studio server exited during startup. See server.log.') })])
    if (!/^http:\/\/127\.0\.0\.1:\d+$/.test(url)) throw new Error('Unexpected Studio origin')
    return { url, close }
  } catch (error) {
    await close()
    throw error
  } finally {
    lines.close()
    await log.close()
  }
}

// Observe the actual HTTP transactions at the same origin as the README and Studio.
// Never retain form submissions or modify API payloads.
function forward(req, res, upstream, observations) {
  const launch = req.method === 'POST' && req.url === '/api/v1/studio/launch'
  const terrain = req.method === 'POST' && req.url === '/api/v1/terrain/import'
  const archive = req.method === 'GET' && /^\/api\/v1\/(?:studio\/)?runs\/(run-[a-z0-9-]+)$/.exec(req.url)
  const body = []
  if (terrain) req.on('data', chunk => body.push(chunk))
  const proxy = request(upstream, { method: req.method, headers: req.headers, path: req.url }, incoming => {
    res.writeHead(incoming.statusCode, incoming.headers)
    const reply = []
    if (launch) incoming.on('data', chunk => reply.push(chunk))
    incoming.once('end', () => {
      try {
        const at_ms = performance.now()
        if (archive && incoming.statusCode === 200) {
          observations.archive_reads.push({ id: archive[1], at_ms })
        }
        if (launch && incoming.statusCode >= 200 && incoming.statusCode < 300) {
          const { run_id } = JSON.parse(Buffer.concat(reply))
          if (typeof run_id === 'string') {
            observations.launches.push(run_id)
            observations.launch_responses.push({ id: run_id, at_ms })
          }
        }
        if (terrain) {
          const { input_sha256, options } = JSON.parse(Buffer.concat(body))
          observations.terrain_imports.push({ at_ms, sha256: input_sha256, status: incoming.statusCode,
            vertical_evidence: options?.vertical_reference?.evidence ?? null })
        }
      } catch { /* An incomplete exchange supplies no observation. */ }
    })
    incoming.on('error', () => res.destroy())
    incoming.pipe(res)
  })
  proxy.on('error', () => {
    if (res.headersSent) res.destroy()
    else res.writeHead(502).end()
  })
  res.on('close', () => proxy.destroy())
  req.pipe(proxy)
}

async function stopActiveRuns(backend, { runRoot, directory }) {
  // A launch uses a separate worker process group. Ask its supervisor to stop it
  // only after the observer has captured the submitted state and Chrome has closed.
  const active = join(runRoot, '.active')
  const ids = (await readdir(active, { withFileTypes: true }))
    .filter(entry => entry.isDirectory() && /^run-[a-z0-9-]+$/.test(entry.name)).map(entry => entry.name)
  if (!ids.length) return
  const stop = AbortSignal.timeout(12000)
  const cancellations = []
  for (const id of ids) {
    const response = await fetch(backend.url + '/api/v1/runs/' + encodeURIComponent(id) + '/cancel',
      { method: 'POST', signal: stop })
    cancellations.push({ id, status: response.status })
    await response.body?.cancel()
  }
  await writeFile(join(directory, 'post-capture-cancellations.json'), JSON.stringify(cancellations) + '\n')
  while ((await readdir(active)).some(id => ids.includes(id))) await delay(50, undefined, { signal: stop })
}

export async function startStudio(options) {
  const readme = options.readme
  const diagram = readme && await readFile(join(root, diagramPath))
  const backend = await startBackend(options)
  const observations = { launches: [], launch_responses: [], terrain_imports: [], archive_reads: [] }
  const server = createServer((req, res) => {
    if (req.headers.host !== server.address().address + ':' + server.address().port ||
        (req.headers.origin && req.headers.origin !== 'http://' + req.headers.host)) {
      res.writeHead(403).end()
    } else if (readme && req.method === 'GET' && req.url === '/study-icon.svg') {
      res.writeHead(200, {
        'Content-Type': 'image/svg+xml', 'Content-Security-Policy': "default-src 'none'", 'Cache-Control': 'no-store',
      }).end('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#112d32"/>' +
        '<path d="M4 13q3-5 8 0t8 0t8 0M4 20q3-5 8 0t8 0t8 0" fill="none" stroke="#70e2ce" stroke-width="2"/></svg>')
    } else if (readme && req.method === 'GET' && [readmePath, diagramPath].includes(req.url)) {
      const isPage = req.url === readmePath
      res.writeHead(200, {
        'Content-Type': isPage ? 'text/html; charset=utf-8' : 'image/svg+xml',
        'Content-Security-Policy': "default-src 'none'; img-src 'self'; style-src 'unsafe-inline'; frame-ancestors 'none'",
        'Cache-Control': 'no-store',
      }).end(isPage ? readme : diagram)
    } else {
      forward(req, res, backend.url, observations)
    }
  })
  try {
    server.listen(0, '127.0.0.1')
    await once(server, 'listening', { signal: options.signal })
  } catch (error) {
    server.close()
    await backend.close()
    throw error
  }
  return {
    origin: 'http://127.0.0.1:' + server.address().port, observations,
    async close() {
      const stopped = new Promise((resolve, reject) => server.close(err => err ? reject(err) : resolve()))
      server.closeAllConnections()
      try {
        await stopped
        await stopActiveRuns(backend, options)
      } finally { await backend.close() }
    },
  }
}
