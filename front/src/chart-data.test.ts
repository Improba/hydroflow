import assert from 'node:assert/strict'
import { test } from 'node:test'
import { frameOffset, profilePlot, profileSpanAt, sampleAtOrBefore, seriesPlot } from './results/chart-data.ts'
import type { ProfileSpan, SampledProfile, SamplingSource } from './results/types.ts'

const start = { easting_m: 3, northing_m: 5 }
const end = { easting_m: 7, northing_m: 5 }
const source: SamplingSource = {
  run_id: 'partial-run', state: 'interrupted', quality: 'partial', model: 'swe_2d',
  start_time_utc: '2026-01-01T00:00:00Z', stored_frames: 3, scheduled_frames: 5, period_s: 2,
  interval: { first_elapsed_s: 0, last_elapsed_s: 4 },
}

test('time selection resolves exact saved samples and floors between them', () => {
  const samples = [
    { frame_index: 0, elapsed_s: 0, discharge_m3_s: 5 },
    { frame_index: 1, elapsed_s: 2, discharge_m3_s: null },
    { frame_index: 2, elapsed_s: 4, discharge_m3_s: -5 },
  ]
  assert.equal(sampleAtOrBefore(samples, 0), 0)
  assert.equal(sampleAtOrBefore(samples, 1.8, .1), 0)
  assert.equal(sampleAtOrBefore(samples, 1.95, .1), 1)
  assert.equal(sampleAtOrBefore(samples, 2), 1)
  assert.equal(sampleAtOrBefore(samples, 3.4), 1)
  assert.equal(sampleAtOrBefore(samples, 9), 2)
  assert.equal(sampleAtOrBefore(samples, -.5), -1)
  assert.equal(frameOffset(samples, 3), -1)
  assert.equal(frameOffset([], 0), -1)

  const plot = seriesPlot({ source, data: { kind: 'section', start, end, samples, unit: 'm³/s', peak: null } })
  assert.deepEqual(plot.domain, [0, 4])
  assert.deepEqual(plot.x, [0, 2, 4])
  assert.deepEqual(plot.columns.map(column => [column.label, column.unit, column.values]), [
    ['Signed discharge', 'm³/s', [5, null, -5]],
  ])
  assert.deepEqual(plot.marks, [{ start: 2, end: 2, kind: 'missing' }])
})

test('point chart keeps recorded zero, signed velocity and missing values separate', () => {
  const plot = seriesPlot({ source, data: {
    kind: 'point', point: start, applicability: { status: 'outside_mask' },
    units: { depth: 'm', velocity: 'm/s' }, peaks: { depth: null, speed: null }, samples: [
      { frame_index: 0, elapsed_s: 0,
        depth_m: 0, speed_m_s: 0, velocity_east_m_s: 0, velocity_north_m_s: 0, wetness: 'dry' },
      { frame_index: 1, elapsed_s: 2,
        depth_m: .002, speed_m_s: 5, velocity_east_m_s: -3, velocity_north_m_s: 4, wetness: 'thin_film' },
      { frame_index: 2, elapsed_s: 4,
        depth_m: null, speed_m_s: null, velocity_east_m_s: null, velocity_north_m_s: null, wetness: 'missing' },
    ],
  } })
  assert.deepEqual(plot.columns.map(column => [column.scale, column.unit, column.values]), [
    ['depth', 'm', [0, .002, null]],
    ['velocity', 'm/s', [0, 5, null]],
    ['velocity', 'm/s', [0, -3, null]],
    ['velocity', 'm/s', [0, 4, null]],
  ])
  assert.deepEqual(plot.marks.map(mark => mark.kind), ['dry', 'thin_film', 'missing'])
})

test('profile uses actual span endpoints and retains dry surface and distance gaps', () => {
  const wet: ProfileSpan = {
    start_distance_m: 0, end_distance_m: .75, bed_m: 2, surface_m: 3, depth_m: 1,
    cell: { row: 2, column: 8 }, wetness: 'wet', velocity_east_m_s: 1, velocity_north_m_s: 0, speed_m_s: 1,
  }
  const profile: SampledProfile = {
    source, start, end, length_m: 4, frame_index: 1, elapsed_s: 2,
    units: { distance: 'm', depth: 'm', bed: 'm', surface: 'm', velocity: 'm/s' },
    spans: [wet, { ...wet, start_distance_m: .75, end_distance_m: 2, bed_m: 4, surface_m: null, depth_m: 0,
      velocity_east_m_s: 0, speed_m_s: 0, wetness: 'dry' },
    { ...wet, start_distance_m: 3.5, end_distance_m: 4, bed_m: 8, surface_m: 9 }],
  }
  const plot = profilePlot(profile)
  assert.deepEqual(plot.domain, [0, 4])
  assert.deepEqual(plot.x, [0, .75, 3.5])
  assert.deepEqual(plot.ends, [.75, 2, 4])
  assert.deepEqual(plot.columns.map(column => column.values), [[2, 4, 8], [3, null, 9]])
  assert.deepEqual(plot.marks, [{ start: .75, end: 2, kind: 'dry' }])
  assert.equal(profileSpanAt(profile.spans, .749), 0)
  assert.equal(profileSpanAt(profile.spans, .75), 1)
  assert.equal(profileSpanAt(profile.spans, 2.5), -1)
  assert.equal(profileSpanAt(profile.spans, 3.5), 2)
  assert.equal(profileSpanAt(profile.spans, 4), 2)
  assert.equal(profileSpanAt(profile.spans, 4.1), -1)
})

test('frame and time lookups keep exact identity in a long record', () => {
  const samples = Array.from({ length: 100_000 }, (_, i) => ({
    frame_index: i + 1, elapsed_s: (i + 1) * 2, discharge_m3_s: i - 50_000,
  }))
  assert.equal(frameOffset(samples, 0), -1)
  assert.equal(frameOffset(samples, 100_000), 99_999)
  assert.equal(sampleAtOrBefore(samples, 199_997.2), 99_997)
  assert.equal(sampleAtOrBefore(samples, 200_000), 99_999)
})
