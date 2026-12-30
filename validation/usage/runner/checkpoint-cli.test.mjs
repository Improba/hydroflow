import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { copyFile, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import test from 'node:test'

// Exercise the actual CLI and response channel with one fictional mission, a
// script in place of Chrome, and an independent score over its submitted data.
const catalog = `
import { readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
export const root = fileURLToPath(new URL('../../../', import.meta.url))
const tester = { tier: 'main', model: 'script', provider: 'local' }
export const execute = async (command, args) => ({ stdout:
  command === 'git' ? (args.includes('--show-toplevel') ? root : args[0] === 'rev-parse' ? 'test-revision' : '') : 'Python-test' })
export const loadCatalog = async () => ({ missions: { control: { id: 'control' } } })
export const planBatch = async () => ({ batch: 1, mission_ids: ['control'], testers: [tester],
  schedule: [1, 2, 3].map(repeat => ({ repeat, tester, mission_id: 'control' })) })
export async function scoring(command, path) {
  if (command === 'preflight') return []
  if (command === 'aggregate') return { passed: false }
  const attempt = JSON.parse(await readFile(join(path, 'attempt.json')))
  return { success: attempt.answers?.[0] === 42 }
}
export const publish = directory => writeFile(join(directory, 'report'), 'final', { flag: 'wx' })
`
const attempt = `
import { mkdir, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
export const saveJson = (path, data) => writeFile(path, JSON.stringify(data))
export const emptyAttempt = row => ({ ...row, status: 'unexecuted' })
export async function conduct({ row, directory, identity, channel }) {
  const versions = { ...identity, ...row.tester, ...await channel.prepare(row) }
  const attempt = { ...row, actions: 0, status: 'submitted', answers: [row.repeat] }
  await mkdir(join(directory, 'screenshots'))
  for (const name of ['actions.jsonl','network.jsonl','console.jsonl','screenshots/start.png','screenshots/final.png'])
    await writeFile(join(directory, name), 'synthetic control')
  await saveJson(join(directory,'attempt.json'), attempt)
  await saveJson(join(directory,'versions.json'), versions)
  await saveJson(join(directory,'final-state.json'), {})
  if (row.repeat === 1) await delay(1100)
  return { attempt, infrastructureFailure: false }
}
`

test('official CLI pauses between attempts, verifies the prior failure and publishes once at completion', async t => {
  const work = await mkdtemp(join(tmpdir(), 'usage-segmented-cli-'))
  t.after(() => rm(work, { recursive: true, force: true }))
  const project = join(work, 'control')
  const runner = join(project, 'validation/usage/runner')
  const out = join(work, 'trace'), adapter = join(project, 'adapter.mjs')
  await mkdir(runner, { recursive: true })
  await mkdir(join(project, 'validation/usage/scoring'))
  for (const name of ['main.mjs', 'checkpoint.mjs', 'session.mjs']) {
    await copyFile(new URL(name, import.meta.url), join(runner, name))
  }
  await writeFile(join(runner, 'catalog.mjs'), catalog)
  await writeFile(join(runner, 'attempt.mjs'), attempt)
  await writeFile(join(runner, 'dry.mjs'), 'export function dryRun(){}')
  await writeFile(adapter, `
    import { writeFile } from 'node:fs/promises'
    import { join } from 'node:path'
    export async function preflight({directory}) {
      await writeFile(join(directory, 'prepared-once'), 'fixture', {flag:'wx'})
      return {synthetic:false}
    }
    export function prepare(){}
  `)

  async function invoke(extra = [], output = out, adapterPath = adapter) {
    const child = spawn(process.execPath, [join(runner, 'main.mjs'), '--batch', '1', '--testers', 'script',
      '--adapter', adapterPath, '--out', output, '--checkpoint-after', '1', ...extra], { stdio: 'pipe' })
    let error = ''
    child.stderr.on('data', chunk => { error += chunk })
    const messages = []
    const lines = createInterface({ input: child.stdout })
    lines.on('line', line => {
      const frame = JSON.parse(line)
      messages.push(frame)
      if (frame.type === 'prepare') child.stdin.write(JSON.stringify({
        type: 'ready', id: frame.id, session_id: 'control-' + frame.id, isolation: 'local synthetic test',
      }) + '\n')
    })
    const [exit] = await once(child, 'close')
    return { exit, messages, error }
  }
  const first = await invoke()
  assert.equal(first.exit, 0, JSON.stringify(first))
  assert.deepEqual(first.messages.map(m => m.type), ['prepare', 'done', 'paused'])
  assert.deepEqual(first.messages.map(m => m.id ?? m.next_id), ['01-control', '01-control', '02-control'])
  const before = await readFile(join(out, '01-control/score.json'), 'utf8')
  assert.deepEqual(JSON.parse(before), { success: false })
  assert.ok(!(await readdir(out)).includes('report'))
  const next = await invoke(['--resume', first.messages.at(-1).checkpoint_sha256])
  assert.equal(next.exit, 1, next.error)
  assert.equal(next.error, '')
  assert.deepEqual(next.messages.map(m => m.type), ['prepare', 'done', 'prepare', 'done', 'complete'])
  assert.deepEqual(next.messages.filter(m => m.type === 'prepare').map(m => m.id), ['02-control', '03-control'])
  assert.equal(await readFile(join(out, '01-control/score.json'), 'utf8'), before)
  assert.equal(await readFile(join(out, 'report'), 'utf8'), 'final')

  const blockedAdapter = join(project, 'blocked.mjs'), blockedOut = join(work, 'blocked')
  await writeFile(blockedAdapter, `
    import { setTimeout as delay } from 'node:timers/promises'
    export async function preflight(){ await delay(1100); throw new Error('ineligible test fixture') }
    export function prepare(){}
  `)
  const blocked = await invoke([], blockedOut, blockedAdapter)
  assert.equal(blocked.exit, 1, JSON.stringify(blocked))
  assert.deepEqual(blocked.messages.map(m => m.type), ['complete'])
  assert.ok(!(await readdir(blockedOut)).some(name => name.startsWith('checkpoint-')))
})
