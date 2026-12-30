import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { coordinates, differingAssumptions, listIndices, previewIndices } from './comparison/assumptions.ts'
import { compareProbe, fieldDifference, peakDifference, savedFrame } from './comparison/model.ts'
import type { SavedFrame } from './comparison/model.ts'
import { fieldRaster } from './map/rasters.ts'
import { savedDepthText } from './results/peak-depth.ts'
import type { PointSeries, SamplingSource } from './results/types.ts'
import type { Archive, Study } from './studio/api.ts'
import { mapGrid } from './studio/grid.ts'

function study(example = 'dummy'): Study {
  const path = new URL(`../../crates/hydroflow-model/examples/${example}.json`, import.meta.url)
  return JSON.parse(readFileSync(path, 'utf8')) as Study
}

function archived(runId: string, inputs: Study): Archive {
  inputs.domain.grid = { ...inputs.domain.grid, columns: 3, rows: 1 }
  return {
    study: inputs, quality: 'complete', frame_count: 1, period_s: 2,
    manifest: {
      run_id: runId, state: 'completed', schema_version: 1, resolved_study_sha256: '0'.repeat(64),
      engine: { version: 'test', commit: '0'.repeat(40), toolchain: 'test', machine: 'test', precision: 'f64', threads: 1 },
      resources: { cpu_threads: 1, field_bytes: 24 }, timestamps: { queued_at: inputs.conditions.start_time_utc },
      inputs: [], artefacts: [], warnings: [],
    },
  }
}

function frameResponse(values: number[]) {
  const buffer = new ArrayBuffer(values.length * 8)
  const view = new DataView(buffer)
  values.forEach((value, i) => view.setFloat64(i * 8, value, true))
  return new Response(buffer)
}

function painted(study: Study, { values, fieldKind, cellStates }: SavedFrame) {
  const raster = fieldRaster(mapGrid(study), values, null, fieldKind, undefined, cellStates)
  assert.ok(raster)
  return Array.from(raster.pixels)
}

test('comparison depth maps follow each run’s dry threshold while signed differences retain raw depths', async t => {
  const inputs = study('hydraulic')
  assert.ok('dry_depth' in inputs.numerics)
  inputs.numerics.dry_depth = 0.001
  const depth = inputs.outputs.fields.find(field => field.name === 'depth')
  assert.ok(depth)
  const a = archived('a', inputs)
  const b = archived('b', { ...structuredClone(inputs), numerics: { ...inputs.numerics, dry_depth: 0.002 } })
  const leftDepth = [0.0005, 0.001, 0.0015]
  const rightDepth = [0.001, 0.0005, 0.0015]
  t.mock.method(globalThis, 'fetch', async (path: string) => {
    if (path === '/api/v1/studio/runs/a/frames/0/depth') return frameResponse(leftDepth)
    if (path === '/api/v1/studio/runs/b/frames/0/depth') return frameResponse(rightDepth)
    assert.fail(`Unexpected frame request ${path}`)
  })
  const signal = new AbortController().signal
  const [left, right] = await Promise.all([savedFrame(a, 0, depth, signal), savedFrame(b, 0, depth, signal)])
  assert.deepEqual(painted(a.study, left), [0, 0, 0, 0, 0, 0, 0, 0, 167, 236, 210, 242])
  assert.deepEqual(painted(b.study, right), new Array<number>(12).fill(0))
  assert.deepEqual(Array.from(left.values), leftDepth)
  assert.deepEqual(Array.from(right.values), rightDepth)
  const delta = fieldDifference([left, right], null, false)
  assert.deepEqual(Array.from(delta), [0.0005, -0.0005, 0])
  assert.deepEqual(painted(a.study, { values: delta, fieldKind: 'scalar', cellStates: null }),
    [103, 200, 192, 242, 193, 135, 181, 242, 231, 229, 212, 242])
})

test('dummy grids preserve negative, zero and positive samples in the scalar palette', async t => {
  const run = archived('dummy', study())
  const output = run.study.outputs.fields[0]!
  t.mock.method(globalThis, 'fetch', async (path: string) => {
    assert.equal(path, '/api/v1/studio/runs/dummy/frames/0/dummy_signal')
    return frameResponse([-1, 0, 1])
  })
  const frame = await savedFrame(run, 0, output, new AbortController().signal)
  assert.deepEqual(Array.from(frame.values), [-1, 0, 1])
  assert.equal(frame.cellStates, null)
  assert.deepEqual(painted(run.study, frame), [193, 135, 181, 242, 231, 229, 212, 242, 103, 200, 192, 242])
})

test('subtracts the saved peaks even when they occur at different times', () => {
  const a = { value: 1.5, frame_index: 0, elapsed_s: 0 }
  const b = { value: 1.25, frame_index: 2, elapsed_s: 8 }
  assert.deepEqual(peakDifference(a, b), { value: -0.25, direction: 'Lower in B' })
  assert.deepEqual(peakDifference(b, a), { value: 0.25, direction: 'Higher in B' })
  assert.deepEqual(peakDifference(a, { ...b, value: 1.5 }), { value: 0, direction: 'Same in both runs' })
})

test('withholds the difference when either peak is unavailable', () => {
  const peak = { value: 0, frame_index: 0, elapsed_s: 0 }
  assert.equal(peakDifference(null, peak), null)
  assert.equal(peakDifference(peak, null), null)
  assert.equal(peakDifference(peak, { ...peak, value: Infinity }), null)
})

function pointReading(run: Archive, value: number): { source: SamplingSource; data: PointSeries } {
  return {
    source: {
      run_id: run.manifest.run_id, state: 'completed', quality: 'complete', model: run.study.model,
      start_time_utc: run.study.conditions.start_time_utc, stored_frames: 1, scheduled_frames: 1,
      period_s: run.period_s, interval: { first_elapsed_s: 0, last_elapsed_s: 0 },
    },
    data: {
      kind: 'point', id: 'Downstream gauge', point: { easting_m: 2, northing_m: 3 },
      applicability: { status: 'outside_mask' }, units: { depth: 'm', velocity: 'm/s' }, samples: [],
      peaks: { depth: { value, frame_index: 0, elapsed_s: 0 }, speed: null },
    },
  }
}

test('describes the greater saved depth by its current study name and run side at an unrelated probe', () => {
  const left = archived('a', { ...study('hydraulic'), name: 'Channel baseline' })
  const right = archived('b', { ...study('hydraulic'), name: 'Channel roughness variant' })
  const a = pointReading(left, 1.503)
  const b = pointReading(right, 1.504)
  assert.equal(savedDepthText(a.data.peaks.depth, 'm', 'rounded'), '1.50 m at 0 s')
  assert.equal(savedDepthText(b.data.peaks.depth, 'm', 'rounded'), '1.50 m at 0 s')
  assert.equal(savedDepthText(b.data.peaks.depth, 'm', 'exact'), '1.504 m at 0 s')
  assert.deepEqual(compareProbe([left, right], a, b).order,
    { kind: 'greater', side: 'B', studyName: 'Channel roughness variant' })
  right.study.name = 'Renamed roughness test'
  assert.deepEqual(compareProbe([right, left], b, a).order,
    { kind: 'greater', side: 'A', studyName: 'Renamed roughness test' })
  assert.deepEqual(compareProbe([right, left], b, pointReading(left, 1.504)).order, { kind: 'equal' })
})

test('withholds saved peak ordering for missing or inapplicable observations', () => {
  const left = archived('a', study('hydraulic'))
  const right = archived('b', study('hydraulic'))
  const a = pointReading(left, 1.75)
  const b = pointReading(right, 1.5)
  const runs = [left, right] as const
  assert.equal(compareProbe(runs, a, null).order, null)
  b.data.applicability = { status: 'excluded', position: 'edge' }
  assert.equal(compareProbe(runs, a, b).order, null)
  b.data.applicability = { status: 'unverified', reason: 'missing_mask' }
  assert.equal(compareProbe(runs, a, b).order, null)
  b.data.applicability = { status: 'outside_mask' }
  b.source.period_s += 1
  assert.equal(compareProbe(runs, a, b).order, null)
  b.source.period_s = a.source.period_s
  b.data.peaks.depth = null
  assert.equal(compareProbe(runs, a, b).order, null)
})

test('counts and locates changed grid cells while retaining every entry for inspection', () => {
  const left = study()
  left.domain.grid = {
    ...left.domain.grid,
    columns: 4, rows: 4, origin_easting_m: 100, origin_northing_m: 200, cell_width_m: 2, cell_height_m: 3,
    origin_corner: 'south_west', row_order: 'south_to_north', pixel_registration: 'cell_corner',
  }
  left.conditions.initial = { depth_m: new Array<number>(16).fill(2), qx_m2_s: [], qy_m2_s: [] }
  const right = structuredClone(left)
  right.name = 'Edited'
  const depth = right.conditions.initial!.depth_m
  for (const index of [1, 2, 5, 6]) depth[index] = 3
  depth[14] = 1
  const changes = differingAssumptions(left, right)
  assert.equal(changes.length, 1)
  const change = changes[0]
  assert.ok(change?.kind === 'list')
  assert.equal(change.path, 'conditions.initial.depth_m')
  assert.equal(change.unit, 'm')
  assert.deepEqual(change.indices, [1, 2, 5, 6, 14])
  assert.deepEqual(previewIndices(change), [1, 14])
  assert.deepEqual(coordinates(left, 1), { label: 'Row 4, column 2', centre: 'E 103 m · N 201.5 m' })
  assert.deepEqual(coordinates(left, 14), { label: 'Row 1, column 3', centre: 'E 105 m · N 210.5 m' })
})

test('retains additions and removals in a long list', () => {
  const a = new Array<number>(240_000).fill(0)
  const b = new Array<number>(239_998).fill(0)
  b[18] = 1
  b[130_000] = 2
  assert.deepEqual(listIndices(a, b), [18, 130_000, 239_998, 239_999])
  assert.deepEqual(listIndices(b, a), [18, 130_000, 239_998, 239_999])
})

test('identifies the boundary and units of an edited incoming-flow series', () => {
  const left = study()
  left.conditions.boundaries = [{
    edge: 'north', start_index: 0, end_index_exclusive: 2,
    condition: { kind: 'hydraulic', value: { discharge: { inflow_m2_s: {
      series: { interpolation: 'linear', samples: [{ time_s: 0, value: 3 }, { time_s: 4, value: 6 }] },
    } } } },
  }]
  const right = structuredClone(left)
  const condition = right.conditions.boundaries[0]!.condition
  assert.ok(condition.kind === 'hydraulic' && typeof condition.value === 'object' && 'discharge' in condition.value)
  const inflow = condition.value.discharge.inflow_m2_s
  assert.ok('series' in inflow)
  inflow.series.samples[1]!.value = 4
  const changes = differingAssumptions(left, right)
  assert.equal(changes.length, 1)
  assert.deepEqual(changes[0], {
    kind: 'list',
    path: 'conditions.boundaries.north.0.2.condition.value.discharge.inflow_m2_s.series.samples',
    label: 'North boundary (cells 1–2) · Incoming flow per unit width · Saved input samples',
    unit: 'm²/s', indices: [1],
    left: [{ time_s: 0, value: 3 }, { time_s: 4, value: 6 }],
    right: [{ time_s: 0, value: 3 }, { time_s: 4, value: 4 }],
  })
})

test('describes output intervals in seconds for hydraulics and steps for diagnostic runs', () => {
  const left = study()
  const right = structuredClone(left)
  right.outputs.every_steps += 1
  const interval = (changes: ReturnType<typeof differingAssumptions>) =>
    changes.find(change => change.path === 'outputs.every_steps')
  assert.equal(interval(differingAssumptions(left, right))?.unit, 'steps')
  left.model = 'swe_2d'
  assert.deepEqual(interval(differingAssumptions(left, right))?.sideUnits, ['s', 'steps'])
  right.model = 'swe_2d'
  assert.equal(interval(differingAssumptions(left, right))?.unit, 's')
  right.model = 'dummy'
  right.outputs.every_steps = left.outputs.every_steps
  assert.deepEqual(interval(differingAssumptions(left, right))?.sideUnits, ['s', 'steps'])
})
