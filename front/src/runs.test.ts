import assert from 'node:assert/strict'
import { test } from 'node:test'
import { listRuns } from './runs.ts'

const run = {
  model: 'dummy',
  run_id: 'dummy-abc123',
  state: 'completed',
  queued_at: '2026-12-29T21:05:12Z',
  resolved_study_sha256: 'a'.repeat(64),
}

test('posts the raw empty object to the local list endpoint and returns runs', async () => {
  const request: typeof fetch = async (input, init) => {
    assert.equal(input, '/api/v1/runs/list')
    assert.deepEqual(init, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: '{}',
      credentials: 'omit',
    })
    return Response.json({ label: 'Synthetic', runs: [run], damaged_run_ids: ['torn'] })
  }
  assert.deepEqual(await listRuns(request), { runs: [run], damaged: ['torn'] })
})

test('keeps the model of each run and rejects unknown or missing models', async () => {
  const hydraulic = { ...run, model: 'swe_2d', run_id: 'lake' }
  const response = (runs: unknown[]) => async () => Response.json({ label: 'Local', runs })
  assert.deepEqual((await listRuns(response([run, hydraulic]))).runs, [run, hydraulic])
  for (const model of [undefined, 'unknown', 'constructor']) {
    await assert.rejects(listRuns(response([{ ...hydraulic, model }])), /invalid run list/)
  }
})

test('accepts an empty run list', async () => {
  assert.deepEqual(await listRuns(async () => Response.json({ label: 'Synthetic', runs: [] })), { runs: [], damaged: [] })
})

test('rejects a failed response with its HTTP status', async () => {
  await assert.rejects(listRuns(async () => new Response(null, { status: 403 })), /HTTP 403/)
})

test('reports server connectivity failures', async () => {
  await assert.rejects(listRuns(async () => {
    throw new TypeError('fetch failed')
  }), /local HydroFlow server is running/)
})

test('rejects HTML and invalid run summaries', async () => {
  await assert.rejects(listRuns(async () => new Response('<!doctype html>')), /invalid run list/)
  await assert.rejects(listRuns(async () => Response.json({
    label: 'Synthetic',
    runs: [{ ...run, queued_at: 'last Wednesday' }],
  })), /invalid run list/)
})
