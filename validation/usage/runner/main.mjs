import { mkdir, realpath } from 'node:fs/promises'
import { basename, dirname, join, relative, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'
import { conduct, emptyAttempt, saveJson } from './attempt.mjs'
import { execute, loadCatalog, planBatch, publish, root, scoring } from './catalog.mjs'
import { dryRun } from './dry.mjs'
import { sessionChannel } from './session.mjs'

const help = `Usage:
  scripts/validate.sh usage --list
  scripts/validate.sh usage --plan <batch> --testers <json>
  scripts/validate.sh usage --batch <batch> --testers <json> --adapter <mjs> --out <new-directory>
  scripts/validate.sh usage --dry-run --out <new-directory> [--bin-dir <directory>] [--front-dir <directory>]

See validation/usage/runner.md for the executor protocol and dry-run prerequisites.`

function options() {
  const { values } = parseArgs({
    options: {
      help: { type: 'boolean', short: 'h' }, list: { type: 'boolean' },
      plan: { type: 'string' }, batch: { type: 'string' }, testers: { type: 'string' },
      adapter: { type: 'string' }, out: { type: 'string' }, 'dry-run': { type: 'boolean' },
      'bin-dir': { type: 'string' }, 'front-dir': { type: 'string' },
    },
  })
  const commands = [
    ['help', []], ['list', []], ['plan', ['testers']], ['batch', ['testers', 'adapter', 'out']],
    ['dry-run', ['out'], ['bin-dir', 'front-dir']],
  ]
  const command = commands.find(([name]) => Object.hasOwn(values, name))
  if (!command) throw new Error(help)
  const [name, required, optional = []] = command
  if (required.some(key => !values[key])
      || Object.keys(values).some(key => ![name, ...required, ...optional].includes(key))) {
    throw new Error(help)
  }
  return { name, values }
}

async function outputDirectory(path) {
  const absolute = resolve(path)
  const directory = join(await realpath(dirname(absolute)), basename(absolute))
  const inProject = relative(await realpath(root), directory)
  if (inProject !== '..' && !inProject.startsWith('../') && !inProject.startsWith('.work/')) {
    throw new Error('Trace directory inside the checkout must be under .work/')
  }
  await mkdir(directory, { mode: 0o700 })
  return directory
}

async function currentIdentity() {
  const git = async (...args) => (await execute('git', args, { cwd: root })).stdout.trim()
  return {
    commit: await git('rev-parse', 'HEAD'),
    dirty: Boolean(await git('status', '--porcelain', '--untracked-files=no')),
  }
}

async function runBatch({ requested, catalog, adapter, directory, identity, signal }) {
  const plan = {
    version: 1, mode: 'batch', ...requested, schedule: requested.schedule.map((row, i) => ({
      ...row, id: `${String(i + 1).padStart(2, '0')}-${row.mission_id}`,
    })),
  }
  const fixtureDirectory = join(directory, 'fixtures')
  await mkdir(fixtureDirectory, { mode: 0o700 })
  await saveJson(join(directory, 'batch.json'), plan)
  const fixtures = new Map()
  const errors = []
  for (const key of plan.mission_ids) {
    try {
      signal.throwIfAborted()
      const fixture = await adapter.preflight({
        mission: catalog.missions[key], directory: fixtureDirectory, signal,
      })
      if (!fixture || fixture.synthetic !== false) {
        throw new Error('Live batch requires a real pinned fixture')
      }
      const path = join(fixtureDirectory, key + '.json')
      await saveJson(path, fixture)
      await scoring('preflight', key, path)
      fixtures.set(key, fixture)
    } catch (error) {
      errors.push({ mission_id: key, error: error.message })
    }
  }
  let blocked = errors.length > 0 ? 'Fixture preflight failed. See preflight-errors.json.' : null
  const channel = sessionChannel(process.stdin, process.stdout)
  const issued = new Set()
  const coordinator = {
    ...channel,
    async prepare(row) {
      await channel.send({ type: 'prepare', ...row })
      const setupSignal = AbortSignal.any([signal, AbortSignal.timeout(120000)])
      while (true) {
        const ready = await channel.read(setupSignal)
        if (ready.id !== row.id) continue
        if (ready.type !== 'ready' || typeof ready.session_id !== 'string' || !ready.session_id.trim()
            || typeof ready.isolation !== 'string' || !ready.isolation.trim()
            || issued.has(ready.session_id)) {
          throw new Error('Expected a new isolated tester session and isolation description')
        }
        issued.add(ready.session_id)
        return { session_id: ready.session_id, isolation: ready.isolation }
      }
    },
  }
  try {
    for (const row of plan.schedule) {
      const current = join(directory, row.id)
      await mkdir(current, { mode: 0o700 })
      if (blocked || signal.aborted) {
        await saveJson(join(current, 'attempt.json'), {
          ...emptyAttempt(row), error: blocked ?? signal.reason.message,
        })
        await saveJson(join(current, 'final-state.json'), {})
        await saveJson(join(current, 'versions.json'), { ...identity, ...row.tester })
      } else {
        const { attempt, infrastructureFailure } = await conduct({
          row, catalog, adapter, fixture: structuredClone(fixtures.get(row.mission_id)),
          directory: current, channel: coordinator, signal, identity,
        })
        if (infrastructureFailure) {
          blocked = 'A clean fixture could not be prepared for an attempt.'
          errors.push({ id: row.id, mission_id: row.mission_id, error: attempt.error })
        }
        await channel.send({ type: 'done', id: row.id })
      }
      await saveJson(join(current, 'score.json'), await scoring('attempt', current))
    }
    await saveJson(join(directory, 'preflight-errors.json'), errors)
    const result = await scoring('aggregate', directory)
    await saveJson(join(directory, 'summary.json'), result)
    await publish(directory)
    await channel.send({ type: 'complete', result })
    return result.passed
  } finally {
    channel.close()
  }
}

async function main() {
  const { name, values } = options()
  if (name === 'help') return console.log(help)
  const catalog = await loadCatalog()
  if (name === 'list') {
    for (const [index, batch] of catalog.protocol.execution.public_batches.entries()) {
      console.log(index + 1, batch.join(' '))
    }
    return
  }
  if (name === 'plan') {
    console.log(JSON.stringify(await planBatch(catalog, values.plan, values.testers), null, 2))
    return
  }
  const signal = new AbortController()
  for (const event of ['SIGINT', 'SIGTERM']) {
    process.once(event, () => signal.abort(new Error(`Interrupted by ${event}`)))
  }
  if (name === 'dry-run') {
    const directory = await outputDirectory(values.out)
    const result = await dryRun({
      catalog, directory, identity: await currentIdentity(), signal: signal.signal,
      binDir: resolve(values['bin-dir'] ?? 'target/ci'),
      frontDir: resolve(values['front-dir'] ?? 'front/dist'),
    })
    console.log(JSON.stringify({ directory, ...result }, null, 2))
    if (!result.passed) process.exitCode = 1
    return
  }
  const requested = await planBatch(catalog, values.batch, values.testers)
  const adapter = await import(pathToFileURL(resolve(values.adapter)).href)
  if (typeof adapter.preflight !== 'function' || typeof adapter.prepare !== 'function') {
    throw new Error('Adapter must export preflight and prepare functions')
  }
  if (!await runBatch({
    requested, catalog, adapter, directory: await outputDirectory(values.out),
    identity: await currentIdentity(), signal: signal.signal,
  })) process.exitCode = 1
}

main().catch(error => {
  console.error(`usage profile: ${error.message}`)
  process.exitCode = 2
})
