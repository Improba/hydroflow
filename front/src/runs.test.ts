import assert from 'node:assert/strict'
import { test } from 'node:test'
import { listRuns } from './runs.ts'

const run = {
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
    return Response.json({ label: 'Synthetic', runs: [run] })
  }
  assert.deepEqual(await listRuns(request), [run])
})

test('accepts an empty run list', async () => {
  assert.deepEqual(await listRuns(async () => Response.json({ label: 'Synthetic', runs: [] })), [])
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
