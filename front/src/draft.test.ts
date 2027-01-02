import assert from 'node:assert/strict'
import { test } from 'node:test'
import { areaBetween, curveText, DraftSession, estimated, exactDuration, outside, readChoice, reachBetween, readValue, resumeStep, sentence, showValue, summary, timeUnit, without } from './draft/draft.ts'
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

/** A server that keeps one draft, and a session that has read it. */
async function open(answers: DraftView['answers'], ...missing: string[]) {
  const server = { now: draft(1, answers, ...missing), sent: [] as unknown[], broken: false, seen: [] as string[] }
  const session = new DraftSession(async <T>(path: string, body: unknown) => {
    const { version, answers: given, preview } = body as { version: number; answers: DraftView['answers']; preview?: boolean }
    if (path !== '/read' && version !== server.now.version) throw new ApiError(409, 'older version')
    if (path === '/finish') return { resolved_study_sha256: `study-${version}` } as T
    if (preview && server.broken) throw new Error('No connection')
    if (preview) return draft(version, server.now.answers, ...server.seen) as T
    if (path === '/answer') {
      server.sent.push(given)
      if (server.broken) throw new Error('No connection')
      server.now = draft(version + 1, { ...server.now.answers, ...given }, ...missing)
    }
    return server.now as T
  }, 5)
  await session.read('one')
  return { server, session }
}
const pause = () => new Promise(resolve => setTimeout(resolve, 25))
const places = ['a', 'b', 'c'].map((name, index) => ({ name, easting_m: 200 * index, northing_m: 50 }))

test('60 minutes stay 60 minutes once saved, and the unit never changes by itself', async () => {
  const { server, session } = await open({})
  session.enter('duration_s', readValue('60', false, 60))
  await session.commit('duration_s')
  assert.equal(server.now.answers.duration_s, 3600)
  assert.deepEqual(session.typed('duration_s')?.typed, { value: '60', unit: '60' })
  for (const seconds of [1, 90, 3600, 5400, 600_001, 86_400, 10_000_020]) {
    assert.equal(readValue(showValue(seconds, timeUnit(seconds)), false, timeUnit(seconds)).value, seconds)
  }
  assert.deepEqual([600_001, 5400, 7200].map(exactDuration), ['600001 s', '90 min', '2 h'])
  assert.equal(readValue(showValue(6599997.751)).value, 6599997.751)
})

test('what is typed never silently replaces an answer changed elsewhere', async () => {
  for (const reread of [true, false]) {
    const { server, session } = await open({ discharge_m3_s: 10 })
    session.enter('discharge_m3_s', readValue('12'))
    server.now = draft(2, { discharge_m3_s: 25 })
    if (reread) await session.read('one')
    await session.commit('discharge_m3_s')
    assert.equal(server.now.answers.discharge_m3_s, 25)
    assert.deepEqual([session.changed, session.unsaved], [['discharge_m3_s'], ['discharge_m3_s']])
    assert.equal(session.typed('discharge_m3_s')?.typed.value, '12')
    await session.keep('discharge_m3_s')
    assert.equal(server.now.answers.discharge_m3_s, 12)
  }
})

test('a study runs only when nothing waits or was refused, at the version on screen', async () => {
  const { server, session } = await open({ name: 'old' })
  session.enter('name', readValue('new', true))
  await assert.rejects(session.finish(1), /just changed/)
  server.broken = true
  await session.commit('name')
  assert.deepEqual([session.settled, session.unsaved], [false, ['name']])
  await assert.rejects(session.finish(1), /just changed/)
  server.broken = false
  await session.commit('name')
  await assert.rejects(session.finish(1), /just changed/)
  assert.equal((await session.finish(2)).resolved_study_sha256, 'study-2')
})

test('a result says when the answers are no longer those of its study', async () => {
  const { session } = await open({ name: 'old' })
  assert.equal(await session.differs('study-1'), false)
  session.enter('name', readValue('new', true))
  assert.equal(await session.differs('study-1'), true)
  await session.commit('name')
  assert.deepEqual([await session.differs('study-1'), await session.differs('study-2')], [true, false])
})

test('typing is saved after a pause, but an emptied box only when the person leaves it', async () => {
  const { server, session } = await open({ name: 'old' })
  session.enter('name', readValue('n', true))
  session.enter('name', readValue('new', true))
  assert.equal(session.settled, false)
  await pause()
  assert.deepEqual([server.sent, session.settled], [[{ name: 'new' }], true])
  session.enter('name', readValue('', true))
  await pause()
  assert.deepEqual([server.sent.length, session.unsaved], [1, ['name']])
  await session.commit('name')
  assert.deepEqual(server.sent[1], { name: null })
})

test('quick removals each apply to the latest list, and places left outside go together', async () => {
  const { server, session } = await open({ places })
  const remove = (index: number) => session.change('places', saved => without(saved.places, [places[index]!]))
  await Promise.all([remove(0), remove(1)])
  assert.deepEqual(server.now.answers.places, [places[2]])
  const far = places.map(place => ({ ...place, easting_m: place.easting_m + 150 }))
  assert.deepEqual(outside(draft(1, { places: far })), far.slice(1))
})

test('a ground that leaves an answer outside waits for the person, and a harmless one does not', async () => {
  const { server, session } = await open({ terrain: { artefact_sha256: 'whole' }, discharge_m3_s: 10 })
  const part = { artefact_sha256: 'whole', block_size: 2 }
  server.seen = ['river']
  assert.equal(await session.choose(part), false)
  assert.deepEqual([session.warning?.lost, server.sent, server.now.version], [['river'], [], 1])
  server.broken = true
  assert.equal(await session.choose(part), false)
  assert.deepEqual([session.unsaved, session.entries.terrain?.message, server.sent], [['terrain'], 'No connection', []])
  server.broken = false
  server.seen = ['river', 'outlet']
  assert.equal(await session.choose(part, ['river']), false)
  assert.deepEqual(session.warning?.lost, ['river', 'outlet'])
  assert.equal(await session.choose(part, session.warning!.lost), true)
  assert.deepEqual([session.warning, server.now.answers.terrain], [null, part])
  server.seen = []
  assert.equal(await session.choose({ artefact_sha256: 'whole' }), true)
  assert.equal(server.now.version, 3)
})

test('removing a place that somebody moved meanwhile keeps it and says what changed', async () => {
  const { server, session } = await open({ places })
  const moved = { ...places[0]!, easting_m: 100 }
  server.now = draft(2, { places: [moved, ...places.slice(1)] })
  await session.change('places', saved => without(saved.places, [places[0]!]))
  assert.deepEqual(server.now.answers.places, [moved, ...places.slice(1)])
  assert.deepEqual(session.changed, ['places'])
})

test('a number too large, a wrong one and an empty box of a choice are refused beside the field', async () => {
  const option = { kind: 'slope', label: '', fields: [{ name: 'slope', label: () => 'Slope' }] }
  const { server, session } = await open({ outflow: { kind: 'free' }, discharge_m3_s: 10 })
  assert.deepEqual(readChoice('kind', option, { slope: '0.005' }).value, { kind: 'slope', slope: 0.005 })
  session.enter('discharge_m3_s', readValue('10.0'))
  assert.equal(await session.commit('discharge_m3_s'), true)
  assert.equal(session.typed('discharge_m3_s')?.typed.value, '10.0')
  session.discard('discharge_m3_s')
  assert.equal(session.typed('discharge_m3_s'), undefined)
  for (const typed of ['1e309', '1e12', '1,2,3']) assert.match(readValue(typed).wrong!, /Enter a number/)
  session.enter('discharge_m3_s', readValue('1e309'))
  session.enter('outflow', readChoice('kind', option, {}))
  await Promise.all([session.commit('discharge_m3_s'), session.commit('outflow')])
  assert.deepEqual([server.sent, session.unsaved], [[], ['discharge_m3_s', 'outflow']])
  assert.match(session.entries.outflow!.message!, /Still to fill in: Slope/)
})

test('an estimated time reads like a person would say it', () => {
  const said = [[0.089, 5.384], [170, 190], [120, 600], [30, 3600]].map(([low, high]) => estimated({ low: low!, high: high! }))
  assert.deepEqual(said, ['a few seconds', 'about 3 min', 'between 2 and 10 min', 'between 30 s and 60 min'])
})

test('a flood is said with its peak and its volume', () => {
  const flood = { answer: 'discharge_m3_s', lowest: 50, highest: 1200, highest_time_s: 108000, volume_m3: 2.1e8 }
  assert.equal(curveText(flood), 'from 50 to 1\u202f200 m³/s, peak after 30 h, 210 million m³')
})

test('two clicks near an edge give whole cells of that edge', () => {
  assert.deepEqual(reachBetween(ground, { x: 2.5, y: 112.5 }, { x: 7.5, y: 97.5 }), { edge: 'west', from_m: 95, to_m: 115 })
  assert.equal(reachBetween(ground, { x: 150, y: 100 }, { x: 150, y: 95 }), null)
})

test('two cells of the map give every whole cell between them', () => {
  const { min_northing_m: south, max_northing_m: north, ...sides } = areaBetween({ ...ground, cell_size_m: 0.1 }, { row: 13, column: 2 }, { row: 3, column: 2 })
  assert.deepEqual([Math.round((north - south) / 0.1), sides], [11, { min_easting_m: 0.2, max_easting_m: 3 * 0.1 }])
})

test('a place that was still above the depth at the end says so', () => {
  const reading = { max_depth_m: 1.234, max_depth_time_s: 900, elapsed_s: 900, quality: 'complete',
    at_end_note: 'The greatest water depth is reached at the end of the run.',
    thresholds: [{ depth_m: 0.5, arrival_time_s: 300, duration_s: 813, open_at_end: true }] }
  assert.equal(sentence(reading as Parameters<typeof sentence>[0]),
    'Highest depth 1.23 m. The greatest water depth is reached at the end of the run. Above 0.5 m for at least 13 min 33 s: still above at the end.')
})
