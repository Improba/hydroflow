import assert from 'node:assert/strict'
import { mkdtemp, readFile, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { witness } from './observations.mjs'
import { renderReadme } from './server.mjs'

test('the offline README contains its diagram and a single local product entry', async () => {
  const page = await renderReadme(new AbortController().signal)
  assert.match(page, /<h1>HydroFlow<\/h1>/)
  assert.match(page, /<img src="validation\/usage\/readme\/study.svg"/)
  assert.match(page, /<table>/)
  assert.deepEqual([...page.matchAll(/<a href="([^"]+)"/g)].map(match => match[1]), ['/'])
})

test('quality evidence needs the pinned archive in the viewport and an observed quality statement', async t => {
  const directory = await mkdtemp(join(tmpdir(), 'hydroflow-observer-'))
  t.after(() => rm(directory, { recursive: true, force: true }))
  const archive_reads = []
  const observer = witness(directory, { reference: { runs: { original: { id: 'real-run' } } } },
    { launches: [], terrain_imports: [], archive_reads })
  const frame = async (label, row) => observer.observe({
    browser: { evaluate: async () => ({ warnings: [], ...row }) }, frame: label,
  })
  const result = () => observer.results('review-quality').events
  await frame('start', { opened_run: 'other', opened_visible: true, quality: 'Unconverged' })
  await frame('before-archive', { opened_run: 'real-run', opened_visible: true, quality: 'Unconverged' })
  assert.deepEqual(result(), [])
  archive_reads.push({ id: 'real-run', at_ms: performance.now() })
  await frame('001', { opened_run: 'real-run', opened_visible: false, quality: 'Unconverged' })
  assert.deepEqual(result(), [])
  await frame('002', { opened_run: 'real-run', opened_visible: true, quality: null })
  assert.deepEqual(result(), ['run_opened'])
  await frame('003', { opened_run: 'real-run', warnings: ['stop time not reached after 100000 steps'] })
  assert.deepEqual(result(), ['run_opened', 'quality_viewed'])
  const trace = await readFile(join(directory, 'browser-observations.jsonl'), 'utf8')
  assert.deepEqual(trace.trim().split('\n').map(line => JSON.parse(line).frame), ['start', 'before-archive', '001', '002', '003'])
})

test('the first-study route distinguishes an unseen list from an unavailable bridge card', async t => {
  const directory = await mkdtemp(join(tmpdir(), 'hydroflow-route-'))
  t.after(() => rm(directory, { recursive: true, force: true }))
  const observer = witness(directory, { reference: { runs: {} } }, {})
  assert.deepEqual(observer.results('first-study'), {})
  for (const exposed of [false, true]) {
    const browser = { evaluate: async () => ({ home: true, bridge_card: exposed }) }
    await observer.observe({ browser, frame: String(exposed) })
    assert.deepEqual(observer.results('first-study'), { example_exposed: exposed })
  }
})
