import assert from 'node:assert/strict'
import { appendFile, mkdir, mkdtemp, readFile, readdir, rm, symlink, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { Segment } from './checkpoint.mjs'

const tester = { tier: 'main', provider: 'local', model: 'control' }
const plan = { schedule: [1, 2, 3].map(repeat => ({
  id: 'trial-' + repeat, mission_id: 'control', repeat, tester,
})) }
const pins = { commit: 'test-revision', adapter: 'test-adapter' }
const score = async () => ({ success: false, reason: 'control failure' })
const json = (path, data) => writeFile(path, JSON.stringify(data))

async function trace(directory, row, session_id) {
  const path = join(directory, row.id)
  await mkdir(join(path, 'screenshots'), { recursive: true })
  for (const file of ['actions.jsonl', 'network.jsonl', 'console.jsonl', 'screenshots/start.png',
    'screenshots/final.png', 'screenshots/001.png']) await writeFile(join(path, file), 'synthetic control')
  await json(join(path, 'attempt.json'), { ...row, status: 'submitted', actions: 1 })
  await json(join(path, 'final-state.json'), {})
  await json(join(path, 'versions.json'), { ...tester, dirty: false, commit: pins.commit, isolation: 'control', session_id })
  await json(join(path, 'score.json'), await score())
}

async function setup(t) {
  const directory = await mkdtemp(join(tmpdir(), 'usage-checkpoint-test-'))
  t.after(() => rm(directory, { recursive: true, force: true }))
  await mkdir(join(directory, 'fixtures'))
  await writeFile(join(directory, 'fixtures', 'control'), 'pinned')
  await json(join(directory, 'batch.json'), plan)
  const open = options => new Segment({ directory, plan, score, pins, ...options })
  const first = open()
  first.base = await first.baseEvidence()
  await trace(directory, plan.schedule[0], 'one')
  await first.record(plan.schedule[0])
  const receipt = await first.pause()
  return { directory, receipt, open }
}

test('two sealed boundaries retain the failed attempt and all unique session IDs', async t => {
  const { directory, receipt, open } = await setup(t)
  assert.equal(receipt.type, 'paused')
  assert.equal(receipt.next_id, 'trial-2')
  const second = open()
  await second.resume(receipt.checkpoint_sha256)
  assert.deepEqual([...second.sessions], ['one'])
  await assert.rejects(open().resume(receipt.checkpoint_sha256), /consumed checkpoint/)
  await trace(directory, plan.schedule[1], 'two')
  await second.record(plan.schedule[1])
  const next = await second.pause()
  assert.equal(next.next_id, 'trial-3')
  assert.equal(next.completed, 2)
  const last = open()
  await last.resume(next.checkpoint_sha256)
  assert.deepEqual([...last.sessions], ['one', 'two'])
  await trace(directory, plan.schedule[2], 'three')
  await last.record(plan.schedule[2])
  await last.verify()
  await assert.rejects(last.pause(), /Cannot pause/)
  assert.equal((await readdir(directory)).includes('summary.json'), false)
})

for (const [label, change, reason] of [
  ['a changed raw frame', dir => appendFile(join(dir, 'trial-1/screenshots/start.png'), 'changed'), /evidence changed/],
  ['a missing action frame', dir => rm(join(dir, 'trial-1/screenshots/001.png')), /Missing action screenshot/],
  ['an overwritten score', dir => json(join(dir, 'trial-1/score.json'), { success: true }), /independent recomputation/],
  ['a changed fixture', dir => appendFile(join(dir, 'fixtures/control'), '!'), /fixture evidence changed/],
  ['a partial later attempt', dir => mkdir(join(dir, 'trial-2')), /incomplete attempt/],
  ['an interrupted attempt', dir => json(join(dir, 'trial-1/attempt.json'), { ...plan.schedule[0], status: 'unexecuted' }),
    /Incomplete or mismatched/],
  ['a changed batch', dir => json(join(dir, 'batch.json'), { schedule: [] }), /Scheduled plan differs/],
  ['a linked trace file', dir => symlink('score.json', join(dir, 'trial-1/surprise')), /Nonregular/],
]) {
  test('resume rejects ' + label, async t => {
    const { directory, receipt, open } = await setup(t)
    await change(directory)
    await assert.rejects(open().resume(receipt.checkpoint_sha256), reason)
    assert.equal((await readdir(directory)).some(name => name.startsWith('resumed-')), false)
  })
}

test('resume verifies the external receipt, harness, declared schedule and session uniqueness', async t => {
  const { directory, receipt, open } = await setup(t)
  const token = receipt.checkpoint_sha256
  const path = join(directory, 'checkpoint-' + token + '.json')
  const bytes = await readFile(path)
  await appendFile(path, '\n')
  await assert.rejects(open().resume(token), /SHA-256 mismatch/)
  await writeFile(path, bytes)
  await assert.rejects(open({ pins: { ...pins, adapter: 'changed' } }).resume(token), /harness identity/)
  await assert.rejects(open({ plan: { schedule: [...plan.schedule].reverse() } }).resume(token), /batch.json/)
  const resumed = open()
  await resumed.resume(token)
  await trace(directory, plan.schedule[1], 'one')
  await assert.rejects(resumed.record(plan.schedule[1]), /reused session/)
})

test('only one concurrent resumer can claim a checkpoint', async t => {
  const { receipt, open } = await setup(t)
  const claimed = await Promise.allSettled([open().resume(receipt.checkpoint_sha256), open().resume(receipt.checkpoint_sha256)])
  assert.equal(claimed.filter(result => result.status === 'fulfilled').length, 1)
})
