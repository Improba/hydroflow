import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cancelRun, checkRun, launchRun, monitorRun, progressMetric } from './prepare/run-api.ts'
import type { RunEstimate, RunProgress } from './prepare/run-api.ts'
import { ApiError } from './studio/api.ts'

const digest = 'a'.repeat(64)
const source = '{"name": "Checked draft", "schema_version": 1}'
const runId = 'local-run'
const estimate: RunEstimate = {
  model: 'swe_2d',
  resolved_study_sha256: digest,
  cells: 100,
  requested_threads: 2,
  frames: 2,
  chunks: 6,
  steps: { low: 10, high: 40 },
  reference_steps: 20,
  reference_exceeds_step_budget: false,
  runtime_s: { low: 0.1, high: 0.3 },
  runtime_limit_ms: null,
  peak_memory_bytes: { low: 100, high: 200 },
  raw_field_bytes: 4800,
  metadata_bytes: 100,
  output_bytes: { low: 300, high: 5000 },
  assumptions: [],
}

test('launch uses the exact validated and estimated body and requires its resolved study digest', async t => {
  const validated: string[] = []
  const requests: { input: string; init?: RequestInit }[] = []
  t.mock.method(globalThis, 'fetch', async (input: string, init?: RequestInit) => {
    requests.push({ input, init })
    if (input.endsWith('/validate')) return Response.json({ resolved_study_sha256: digest })
    if (input.endsWith('/estimate')) {
      assert.deepEqual(validated, [digest])
      return Response.json(estimate)
    }
    return Response.json({ run_id: runId, resolved_study_sha256: digest }, { status: 202 })
  })
  const checked = await checkRun(source, new AbortController().signal, hash => validated.push(hash))
  assert.equal(checked.estimate.frames, 2)
  assert.equal((await launchRun(checked)).run_id, runId)
  assert.deepEqual(requests.map(({ input, init }) => [
    input,
    init?.method,
    init?.body,
    new Headers(init?.headers).get('X-HydroFlow-Study-SHA256'),
  ]), [
    ['/api/v1/studio/validate', 'POST', source, null],
    ['/api/v1/studio/estimate', 'POST', source, null],
    ['/api/v1/studio/launch', 'POST', source, digest],
  ])
})

test('an estimate for a different resolved study is rejected after validation', async t => {
  const validated: string[] = []
  t.mock.method(globalThis, 'fetch', async (input: string) => input.endsWith('/validate')
    ? Response.json({ resolved_study_sha256: digest })
    : Response.json({ ...estimate, resolved_study_sha256: 'b'.repeat(64) }))
  await assert.rejects(checkRun(source, new AbortController().signal, hash => validated.push(hash)), /different study/)
  assert.deepEqual(validated, [digest])
})

test('a launch digest conflict is reported without retrying the submission', async t => {
  const fetchMock = t.mock.method(globalThis, 'fetch', async () =>
    Response.json({ message: 'Resolved study SHA-256 mismatch.' }, { status: 409 }))
  await assert.rejects(launchRun({ source, digest, estimate }), error => error instanceof ApiError && error.status === 409)
  assert.equal(fetchMock.mock.callCount(), 1)
})

test('run progress shows reported simulated time or synthetic steps and waits for counters', () => {
  const run: RunProgress = { label: 'Local study', run_id: runId, state: 'running', quality: 'pending' }
  assert.equal(progressMetric('swe_2d', run), undefined)
  assert.equal(progressMetric('swe_2d', { ...run, step: 7 }), undefined)
  assert.deepEqual(progressMetric('swe_2d', { ...run, step: 7, elapsed_s: 6, total_steps: 10 }), {
    label: 'Simulated time', value: 6, total: 10, unit: ' s',
  })
  assert.deepEqual(progressMetric('dummy', { ...run, step: 0, elapsed_s: 6, total_steps: 10 }), {
    label: 'Completed steps', value: 0, total: 10, unit: '',
  })
})

test('monitoring and cancelling use the selected run and cancellation sends an empty POST', async t => {
  const fetchMock = t.mock.method(globalThis, 'fetch', async (input: string) => {
    if (input.endsWith('/cancel')) return Response.json({ run_id: runId, cancellation_requested: true }, { status: 202 })
    return Response.json({ run_id: runId, state: 'cancelled', quality: 'partial' })
  })
  await cancelRun(runId)
  const monitor = await monitorRun(runId, new AbortController().signal)
  assert.equal(monitor.state, 'cancelled')
  assert.equal(monitor.quality, 'partial')
  assert.deepEqual(fetchMock.mock.calls.map(({ arguments: [path, init] }) => [path, init?.method, init?.body]), [
    ['/api/v1/runs/local-run/cancel', 'POST', ''],
    ['/api/v1/runs/local-run/monitor', undefined, undefined],
  ])
})
