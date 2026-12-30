import { createHash } from 'node:crypto'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { openSync, closeSync } from 'node:fs'
import { cp, mkdir, mkdtemp, readFile, readdir, rm } from 'node:fs/promises'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { extname, join, relative, resolve } from 'node:path'
import { createInterface } from 'node:readline'
import { setTimeout as delay } from 'node:timers/promises'
import { conduct, saveJson } from './attempt.mjs'
import { execute, publish, root, scoring } from './catalog.mjs'

const listPath = '/api/v1/runs/list'
const types = { '.js': 'text/javascript', '.css': 'text/css', '.html': 'text/html' }

async function startApi(binary, archive, directory) {
  const log = openSync(join(directory, 'server.log'), 'a')
  let child
  try {
    child = spawn(binary, ['--root', archive, '--port', '0'], {
      stdio: ['ignore', 'pipe', log],
      env: { PATH: process.env.PATH, LANG: 'C.UTF-8' },
    })
  } finally {
    closeSync(log)
  }
  async function close() {
    if (!child.pid || child.exitCode !== null || child.signalCode !== null) return
    const exited = once(child, 'exit')
    const hard = setTimeout(() => child.kill('SIGKILL'), 1500)
    child.kill('SIGTERM')
    await exited
    clearTimeout(hard)
  }
  const lines = createInterface({ input: child.stdout })
  try {
    const signal = AbortSignal.timeout(8000)
    const [url] = await Promise.race([
      once(lines, 'line', { signal }),
      once(child, 'exit', { signal }).then(() => { throw new Error('D0 local API exited at startup') }),
    ])
    if (!/^http:\/\/127\.0\.0\.1:\d+$/.test(url)) throw new Error('Invalid D0 local API startup URL')
    return { url, close }
  } catch (error) {
    await close()
    throw error
  } finally {
    lines.close()
  }
}

async function startFrontend(assets, api, exampleId, broken) {
  const lists = []
  const server = createServer(async (req, res) => {
    try {
      if (req.url === listPath && req.method === 'POST') {
        const response = await fetch(api.url + listPath, {
          method: 'POST', headers: { 'Content-Type': 'application/json' }, body: '{}',
          signal: AbortSignal.timeout(4000),
        })
        if (!response.ok) throw new Error(`D0 API returned ${response.status}`)
        const payload = await response.json()
        const upstream = payload.runs.map(run => run.run_id)
        if (broken) payload.runs = payload.runs.filter(run => run.run_id !== exampleId)
        lists.push({ upstream, served: payload.runs.map(run => run.run_id) })
        res.writeHead(200, { 'Content-Type': 'application/json' }).end(JSON.stringify(payload))
      } else if (req.method === 'GET') {
        const path = resolve(assets, '.' + new URL(req.url, 'http://localhost').pathname)
        const file = path === assets ? join(assets, 'index.html') : path
        const media = types[extname(file)]
        if (relative(assets, file).startsWith('..') || !media) {
          res.writeHead(404).end()
        } else {
          const content = await readFile(file)
          res.writeHead(200, { 'Content-Type': media }).end(content)
        }
      } else {
        res.writeHead(404).end()
      }
    } catch (error) {
      res.writeHead(502).end(error.message)
    }
  })
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  return {
    url: `http://127.0.0.1:${server.address().port}/#/runs`,
    lists,
    close() {
      server.closeAllConnections()
      return new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve()))
    },
  }
}

function control(answers) {
  let message
  return {
    async prepare() {},
    async send(frame) {
      const { id, sequence } = frame
      if (sequence === 1) {
        message = {
          id, sequence, type: 'gesture', action: { kind: 'click', from: [1199, 146] },
          intent: 'Refresh the visible list', screen: 'local runs', target: 'Refresh',
        }
      } else if (sequence < 3) {
        message = { id, sequence, type: 'observe' }
      } else {
        message = { id, sequence, type: 'submit', answers }
      }
    },
    async read(signal) {
      await delay(350, undefined, { signal })
      return message
    },
  }
}

function fileHash(bytes) {
  return createHash('sha256').update(bytes).digest('hex')
}

export async function dryRun({ catalog, directory, identity, binDir, frontDir, signal }) {
  const work = await mkdtemp(join(tmpdir(), 'hydroflow-usage-dry-'))
  try {
    const fixtureDir = join(directory, 'fixtures')
    await mkdir(fixtureDir)
    const fixture = await scoring('dry-fixture')
    const fixturePath = join(fixtureDir, 'first-study.json')
    await saveJson(fixturePath, fixture)
    const answers = await scoring('preflight', 'first-study', fixturePath)
    const archive = join(work, 'original')
    const study = join(root, 'crates/hydroflow-model/examples/dummy.json')
    await execute(join(binDir, 'hydroflow'), ['--root', archive, 'run', study], {
      timeout: 15000, env: { PATH: process.env.PATH, LANG: 'C.UTF-8' },
    })
    const ids = await readdir(archive, { withFileTypes: true })
    const [exampleId, ...other] = ids.filter(entry => entry.isDirectory() && !entry.name.startsWith('.'))
      .map(entry => entry.name)
    if (!exampleId || other.length) throw new Error('Expected exactly one completed D0 synthetic example')
    const manifest = await readFile(join(archive, exampleId, 'manifest.json'))
    const terminal = JSON.parse(manifest)
    if (terminal.run_id !== exampleId || terminal.state !== 'completed') {
      throw new Error('D0 preflight requires a completed example archive')
    }
    await saveJson(join(directory, 'dry-fixture.json'), {
      example_id: exampleId, archive_manifest_sha256: fileHash(manifest),
      study_sha256: fileHash(await readFile(study)),
      front_index_sha256: fileHash(await readFile(join(frontDir, 'index.html'))),
    })
    const schedule = [false, true].map((broken, index) => ({
      id: broken ? 'example-removed' : 'example-present', mission_id: 'first-study', repeat: index + 1,
      tester: { tier: 'main', provider: 'local dry-run', model: 'scripted gestures' },
    }))
    await saveJson(join(directory, 'batch.json'), { version: 1, mode: 'dry', schedule })
    const outcomes = []
    for (const [index, row] of schedule.entries()) {
      signal.throwIfAborted()
      const current = join(directory, row.id)
      await mkdir(current, { mode: 0o700 })
      const broken = index === 1
      const adapter = {
        async prepare() {
          const clone = join(work, row.id)
          await cp(archive, clone, { recursive: true })
          const copy = await readFile(join(clone, exampleId, 'manifest.json'))
          if (fileHash(copy) !== fileHash(manifest)) throw new Error('D0 archive fixture changed')
          const api = await startApi(join(binDir, 'hydroflow-server'), clone, current)
          let home
          try {
            home = await startFrontend(frontDir, api, exampleId, broken)
          } catch (error) {
            await api.close()
            throw error
          }
          return {
            url: home.url,
            async capture({ browser }) {
              const visible = await browser.evaluate(
                'Array.from(document.querySelectorAll(".run-id"), node => node.textContent)',
              )
              const empty = await browser.evaluate('document.querySelector(".archive-page")?.innerText ?? ""')
              return {
                example_exposed: visible.includes(exampleId),
                empty_list_displayed: empty.includes('No runs yet'),
                visible_run_ids: visible,
                observed_list_responses: home.lists,
              }
            },
            async close() {
              try {
                await home.close()
              } finally {
                await api.close()
              }
            },
          }
        },
      }
      const { attempt } = await conduct({
        row, catalog, channel: control(answers), adapter, fixture,
        directory: current, signal, identity: { ...identity, isolation: 'scripted dry run' },
      })
      const state = JSON.parse(await readFile(join(current, 'final-state.json'), 'utf8'))
      const score = await scoring('attempt', current)
      await saveJson(join(current, 'score.json'), score)
      outcomes.push({
        id: row.id, status: attempt.status, actions: attempt.actions, score: score.reason,
        trace_complete: !attempt.trace_error && !attempt.browser_cleanup_error
          && !attempt.application_cleanup_error && attempt.console_errors === 0,
        mission_success: score.success, example_exposed: state.example_exposed,
        witnessed: state.example_exposed === !broken && state.empty_list_displayed === broken
          && state.observed_list_responses?.length >= 2 && state.observed_list_responses.every(list =>
            list.upstream.includes(exampleId) && list.served.includes(exampleId) === !broken),
      })
    }
    const passed = outcomes.every(item => item.status === 'submitted' && item.actions === 1
      && item.witnessed && item.trace_complete && item.mission_success === false)
      && outcomes[0].score === "invalid or missing evidence: 'runs'"
      && outcomes[1].score === 'example_unavailable'
    const result = { version: 1, mode: 'dry', passed, outcomes }
    await saveJson(join(directory, 'dry-summary.json'), result)
    await publish(directory)
    return result
  } finally {
    await rm(work, { recursive: true, force: true, maxRetries: 5 })
  }
}
