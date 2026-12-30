import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { coordinates, differingAssumptions, listIndices, previewIndices } from './comparison/assumptions.ts'
import { peakDifference } from './comparison/model.ts'
import type { Study } from './studio/api.ts'

function study(): Study {
  return JSON.parse(readFileSync(new URL('../../crates/hydroflow-model/examples/dummy.json', import.meta.url), 'utf8')) as Study
}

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
