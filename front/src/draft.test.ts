import assert from 'node:assert/strict'
import { test } from 'node:test'
import { DraftSession, estimated, readChoice, reachBetween, resumeStep, sentence, summary } from './draft/draft.ts'
import type { DraftView } from './draft/draft.ts'
import { ApiError } from './studio/api.ts'

const ground = { cell_size_m: 5, columns: 60, rows: 40, lowest_m: 98, highest_m: 106, extent: { min_easting_m: 0, max_easting_m: 300, min_northing_m: 0, max_northing_m: 200 } }
function draft(version: number, answers: DraftView['answers'], ...missing: string[]) {
  return { draft_id: 'one', version, answers, ground, openings: [], missing: missing.map(answer => ({ answer, message: '' })) } as unknown as DraftView
}

test('a draft resumes at the first step that still needs an answer and its summary waits for it', () => {
  const view = draft(3, { friction: { kind: 'no_friction' } }, 'places', 'discharge_m3_s')
  assert.equal(resumeStep(null), 'ground')
  assert.equal(resumeStep(view), 'water')
  assert.equal(resumeStep(draft(3, {})), 'run')
  assert.equal(summary(view, 'water'), null)
  assert.equal(summary(view, 'friction'), 'No friction')
})

test('a change made elsewhere is shown and nothing typed before it replaces it', async () => {
  let server = draft(1, { discharge_m3_s: 10 })
  const session = new DraftSession(async <T>(path: string, body: unknown) => {
    const { version, answers } = body as { version: number; answers: DraftView['answers'] }
    if (path === '/answer') {
      if (version !== server.version) throw new ApiError(409, 'older version')
      server = draft(version + 1, { ...server.answers, ...answers })
    }
    return server as T
  })
  await session.read('one')
  server = draft(2, { discharge_m3_s: 25 })
  const typed = [session.answer({ discharge_m3_s: 12 }), session.answer({ discharge_m3_s: 13 })]
  assert.deepEqual(await Promise.all(typed), [{ kind: 'changed', answers: ['discharge_m3_s'] }, { kind: 'changed', answers: [] }])
  assert.equal(server.answers.discharge_m3_s, 25)
  assert.deepEqual(await session.answer({ discharge_m3_s: 13 }), { kind: 'saved' })
  assert.equal(server.answers.discharge_m3_s, 13)
})

test('a decimal comma is read and an empty box is not an answer', () => {
  const option = { kind: 'slope', label: '', fields: [{ name: 'slope', label: '' }] }
  assert.deepEqual(readChoice('kind', option, { slope: '0,005' }), { kind: 'slope', slope: 0.005 })
  assert.equal(readChoice('kind', option, { slope: ' ' }), null)
  assert.match(String(readChoice('kind', option, { slope: '1,2,3' })), /Enter a number/)
})

test('an estimated time reads like a person would say it', () => {
  const said = [[0.089, 5.384], [170, 190], [120, 600], [30, 3600]].map(([low, high]) => estimated({ low: low!, high: high! }))
  assert.deepEqual(said, ['a few seconds', 'about 3 min', 'between 2 and 10 min', 'between 30 s and 60 min'])
})

test('two clicks near an edge give whole cells of that edge', () => {
  assert.deepEqual(reachBetween(ground, { x: 2.5, y: 112.5 }, { x: 7.5, y: 97.5 }), { edge: 'west', from_m: 95, to_m: 115 })
  assert.equal(reachBetween(ground, { x: 150, y: 100 }, { x: 150, y: 95 }), null)
})

test('a place that was still above the depth at the end says so', () => {
  const reading = { max_depth_m: 1.234, max_depth_time_s: 600, elapsed_s: 1200, quality: 'complete',
    thresholds: [{ depth_m: 0.5, arrival_time_s: 300, duration_s: 900, open_at_end: true }] }
  assert.equal(sentence(reading as Parameters<typeof sentence>[0]),
    'Highest depth 1.23 m, 10 min after the start. Above 0.5 m for at least 15 min: still above at the end.')
})
