import { createHash } from 'node:crypto'
import { cp, lstat, mkdir, readFile, readdir, writeFile } from 'node:fs/promises'
import { basename, dirname, join, relative, resolve } from 'node:path'
import { execute, root } from '../runner/catalog.mjs'
import { witness } from './observations.mjs'
import { renderReadme, startStudio } from './server.mjs'

const frontDir = join(root, 'front/dist')
const binDir = resolve(process.env.HYDROFLOW_USAGE_BIN_DIR ?? join(root, 'target/ci'))
const hash = data => createHash('sha256').update(data).digest('hex')

async function inventory(path) {
  const stat = await lstat(path)
  if (stat.isFile()) return hash(await readFile(path))
  if (!stat.isDirectory()) throw new Error('Unsupported fixture entry: ' + path)
  const entries = []
  for (const name of (await readdir(path)).sort()) entries.push([name, await inventory(join(path, name))])
  return hash(JSON.stringify(entries))
}

async function software() {
  const inputs = [frontDir, ...['hydroflow', 'hydroflow-server', 'hydroflow-runner'].map(name => join(binDir, name)),
    join(root, 'README.md'), join(root, 'validation/usage/readme/study.svg')]
  return Object.fromEntries(await Promise.all(inputs.map(async path => [basename(path), await inventory(path)])))
}

function inside(path, name) {
  const file = resolve(path, name)
  const part = relative(path, file)
  if (!part || part === '..' || part.startsWith('../')) throw new Error('Invalid fixture path')
  return file
}

async function records(mission, operation, fixtureDir, signal, runRoot) {
  const script = mission.id === 'recover-terrain' ? 'terrain.py' : 'records.py'
  const args = ['-B', join(root, 'validation/usage/live', script), operation, mission.id, fixtureDir]
  if (runRoot) args.push(runRoot)
  const { stdout } = await execute('python3', args, { cwd: root, signal, timeout: 90000,
    env: { PATH: process.env.PATH, LANG: 'C.UTF-8', HYDROFLOW_USAGE_BIN_DIR: binDir },
    maxBuffer: 8 * 1024 * 1024 })
  return JSON.parse(stdout)
}

export async function preflight({ mission, directory, signal }) {
  const fixtureDir = inside(resolve(directory), mission.id)
  await mkdir(fixtureDir, { mode: 0o700 })
  const build = await software()
  const fixture = await records(mission, 'preflight', fixtureDir, signal)
  if (mission.id === 'first-study') await writeFile(join(fixtureDir, 'README.html'), await renderReadme(signal))
  return { ...fixture, host: { build, fixture_sha256: await inventory(fixtureDir) } }
}

async function copyVerified(from, to) {
  await cp(from, to, { recursive: true, errorOnExist: true, force: false })
  if (await inventory(from) !== await inventory(to)) throw new Error('Fixture restoration failed')
}

export async function prepare({ mission, fixture, directory, signal }) {
  const fixtureDir = inside(join(dirname(resolve(directory)), 'fixtures'), mission.id)
  if (await inventory(fixtureDir) !== fixture.host.fixture_sha256 ||
      JSON.stringify(await software()) !== JSON.stringify(fixture.host.build)) throw new Error('Preflight inputs changed')
  const runRoot = join(resolve(directory), 'runs')
  await mkdir(runRoot, { mode: 0o700 })
  let page = '/#/runs'
  const files = {}
  if (mission.id === 'first-study') page = '/README'
  else if (mission.id === 'recover-terrain') {
    const studies = join(runRoot, '.studio-studies')
    await mkdir(studies)
    await copyVerified(inside(fixtureDir, fixture.start_study), inside(studies, fixture.study_id + '.json'))
    const inputs = join(directory, 'files')
    await mkdir(inputs)
    for (const [label, path] of Object.entries(fixture.files)) {
      const file = inside(resolve(inputs), basename(path))
      await copyVerified(inside(fixtureDir, path), file)
      files[label] = file
    }
    page = '/#/study/' + encodeURIComponent(fixture.study_id)
  } else {
    for (const { id } of Object.values(fixture.reference.runs)) {
      await copyVerified(inside(join(fixtureDir, 'runs'), id), inside(runRoot, id))
    }
    if (mission.id === 'compare-depths') page = '/#/compare'
  }
  await writeFile(join(directory, 'browser-observations.jsonl'), '', { mode: 0o600, flag: 'wx' })
  const readme = mission.id === 'first-study' ? await readFile(join(fixtureDir, 'README.html')) : null
  const server = await startStudio({ binDir, frontDir, directory, runRoot, signal, readme })
  const observer = witness(directory, fixture, server.observations)
  return {
    url: server.origin + page, files, observe: observer.observe, close: server.close,
    async capture({ signal }) {
      const state = await records(mission, 'capture', fixtureDir, signal, runRoot)
      return { ...state, ...observer.results(mission.id) }
    },
  }
}
