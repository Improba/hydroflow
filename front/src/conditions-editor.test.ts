import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { en } from './lang/en/index.ts'
import { boundaryReason, boundaryType, hydraulicSegmentSpan, readBoundary, readSignal, showsInletSlope, signalDraft, tangentHelp, updateBoundary, updateInitialWater, updateManning } from './prepare/conditions-model.ts'
import type { BoundaryCondition, Segment } from './prepare/conditions-model.ts'
import type { Study } from './studio/api.ts'

function lake(): Study {
  const file = new URL('../../crates/hydroflow-model/examples/hydraulic.json', import.meta.url)
  return JSON.parse(readFileSync(file, 'utf8')) as Study
}

test('boundary labels cover diagnostic, string-valued and structured conditions', () => {
  const cases: [BoundaryCondition, string][] = [
    [{ kind: 'wall' }, 'Mirror wall'],
    [{ kind: 'open' }, 'Open'],
    [{ kind: 'hydraulic', value: 'wall' }, 'Mirror wall'],
    [{ kind: 'hydraulic', value: 'outflow' }, 'Free outflow'],
    [{ kind: 'hydraulic', value: { level: { stage_m: { constant: 2 } } } }, 'Prescribed level'],
    [{ kind: 'hydraulic', value: { discharge: { inflow_m2_s: { constant: 0.9 } } } }, 'Prescribed inflow'],
    [{ kind: 'hydraulic', value: { supercritical_inflow: { depth_m: { constant: 1 }, inflow_m2_s: { constant: 4 } } } },
      'Supercritical inflow'],
    [{ kind: 'hydraulic', value: { periodic: { bed_offset_m: 0 } } }, 'Periodic'],
  ]
  for (const [condition, label] of cases) assert.equal(en.common.boundaries[boundaryType(condition)], label)
})

test('a pasted reduced hydrograph changes only the incoming flow', () => {
  const study = lake()
  const east = study.conditions.boundaries.find(segment => segment.edge === 'east')!
  const existing = { kind: 'hydraulic', value: { supercritical_inflow: {
    inflow_m2_s: { series: { interpolation: 'hold', samples: [{ time_s: 0, value: 0.6 }, { time_s: 4, value: 0.3 }] } },
    depth_m: { constant: 0.2 },
    tangent_m_s: { series: { interpolation: 'linear', samples: [{ time_s: 0, value: -0.07 }, { time_s: 4, value: 0.01 }] } },
  } } } satisfies BoundaryCondition
  const original = updateBoundary(study, 'east', east, existing)
  const snapshot = structuredClone(original)
  const segment = original.conditions.boundaries.find(item => item.edge === 'east')!
  const inflow = {
    ...signalDraft(existing.value.supercritical_inflow.inflow_m2_s),
    samples: 'time_s,value\r\n0,0.5\r\n4,0.25',
  }
  const condition = readBoundary({ type: 'supercritical_inflow', inflow }, segment.condition, 0.000001)
  const actual = updateBoundary(original, 'east', segment, condition)
  const expected = structuredClone(original)
  const value = expected.conditions.boundaries.find(item => item.edge === 'east')!.condition
  assert(value.kind === 'hydraulic' && typeof value.value === 'object' && 'supercritical_inflow' in value.value)
  value.value.supercritical_inflow.inflow_m2_s = {
    series: { interpolation: 'hold', samples: [{ time_s: 0, value: 0.5 }, { time_s: 4, value: 0.25 }] },
  }
  assert.deepEqual(actual, expected)
  assert.deepEqual(original, snapshot)
})

test('signals identify the first invalid sample or value', () => {
  const draft = { ...signalDraft(), mode: 'series' as const }
  assert.throws(() => readSignal(draft, () => 'Inflow', 0), /at least one sample/)
  assert.throws(() => readSignal({ ...draft, samples: '1,0.1' }, () => 'Inflow', 0), /start at time 0/)
  assert.throws(() => readSignal({ ...draft, samples: '0,0.1\n0,0.2' }, () => 'Inflow', 0), /sample 2 time must be greater than 0/)
  assert.throws(() => readSignal({ ...draft, samples: '0,0.1\n2,0' }, () => 'Inflow', 0), /sample 2 value must be greater than 0/)
  assert.throws(() => readSignal({ ...draft, samples: '0,0.1\n2,1e999' }, () => 'Inflow', 0), /sample 2 value must be a finite number/)
  assert.deepEqual(readSignal({ ...draft, samples: '0\t-0.1\n2\t0.4' }, () => 'Water level'), {
    series: { interpolation: 'linear', samples: [{ time_s: 0, value: -0.1 }, { time_s: 2, value: 0.4 }] },
  })
})

test('a new periodic edge uses the paired opposite offset and keeps other edges intact', () => {
  const study = lake()
  const west = study.conditions.boundaries.find(segment => segment.edge === 'west')!
  const periodic = readBoundary({ type: 'periodic', offset: '0.25' }, west.condition, 0)
  const paired = updateBoundary(study, 'west', west, periodic)
  assert.deepEqual(paired.conditions.boundaries.map(segment => segment.condition), [
    { kind: 'wall' },
    { kind: 'hydraulic', value: { periodic: { bed_offset_m: -0.25 } } },
    { kind: 'wall' },
    { kind: 'hydraulic', value: { periodic: { bed_offset_m: 0.25 } } },
  ])
  const pairedWest = paired.conditions.boundaries.find(segment => segment.edge === 'west')!
  const reopened = updateBoundary(paired, 'west', pairedWest, { kind: 'hydraulic', value: 'outflow' })
  assert.deepEqual(reopened.conditions.boundaries.map(segment => segment.condition), [
    { kind: 'wall' }, { kind: 'wall' }, { kind: 'wall' }, { kind: 'hydraulic', value: 'outflow' },
  ])
})

test('a segmented outlet edit preserves storage order, the other conditions, and every endpoint', () => {
  const study = lake()
  const west = study.conditions.boundaries.find(segment => segment.edge === 'west')!
  const north = { ...west, end_index_exclusive: 1, condition: { kind: 'hydraulic', value: 'wall' } } satisfies Segment
  const south = { ...west, start_index: 1, condition: { kind: 'hydraulic', value: 'outflow' } } satisfies Segment
  // Input order can differ from geographic order.
  study.conditions.boundaries = [south, ...study.conditions.boundaries.filter(segment => segment !== west), north]
  const before = structuredClone(study)
  const reopened = updateBoundary(study, 'west', north, { kind: 'hydraulic', value: 'outflow' })
  const expected = structuredClone(before)
  expected.conditions.boundaries.at(-1)!.condition = { kind: 'hydraulic', value: 'outflow' }
  assert.deepEqual(reopened, expected)
  assert.deepEqual(study, before)
  assert.throws(() => updateBoundary(study, 'west', south, {
    kind: 'hydraulic', value: { periodic: { bed_offset_m: 0 } },
  }), /every condition except supercritical inflows and periodic ones/)
  assert.throws(() => updateBoundary(study, 'west', undefined, { kind: 'wall' }),
    /every condition except supercritical inflows and periodic ones/)
  const level = { kind: 'hydraulic', value: { level: { stage_m: { constant: 1.5 } } } } satisfies Segment['condition']
  const held = updateBoundary(study, 'west', north, level)
  expected.conditions.boundaries.at(-1)!.condition = level
  assert.deepEqual(held, expected)
})

test('segment spans follow the row and column directions and use outer cell edges', () => {
  const study = lake()
  assert.deepEqual(hydraulicSegmentSpan(study, {
    edge: 'west', start_index: 1, end_index_exclusive: 2, condition: { kind: 'wall' },
  }), {
    axis: 'Northing', indices: 'Rows increase from north to south.', cells: 'Row 2',
    start_m: 6599997.75, end_m: 6599994.75, length_m: 3,
  })
  study.domain.grid.pixel_registration = 'cell_centre'
  assert.deepEqual(hydraulicSegmentSpan(study, {
    edge: 'south', start_index: 1, end_index_exclusive: 3, condition: { kind: 'wall' },
  }), {
    axis: 'Easting', indices: 'Columns increase from west to east.', cells: 'Columns 2 to 3',
    start_m: 700002.75, end_m: 700012.75, length_m: 10,
  })
})

test('editing one component of initial water retains spatial values in the other components', () => {
  const study = lake()
  const initial = study.conditions.initial!
  const depth = updateInitialWater(study, { depth_m: { mode: 'grid', text: '1, 0.8, 0.7\n0.61, 0.5, 0.4' } })
  assert.deepEqual(depth.conditions.initial, { ...initial, depth_m: [1, 0.8, 0.7, 0.61, 0.5, 0.4] })
  const north = updateInitialWater(study, { qy_m2_s: { mode: 'uniform', text: '-0.25' } })
  assert.deepEqual(north.conditions.initial, { ...initial, qy_m2_s: Array<number>(6).fill(-0.25) })
  assert.throws(() => updateInitialWater(study, { depth_m: { mode: 'grid', text: '1 2 3\n2 -1 3' } }),
    /row 2, column 2 must be nonnegative/)
})

test('zonal Manning changes preserve storage order and require valid zone assignments and sources', () => {
  const study = lake()
  assert('manning' in study.numerics && study.numerics.manning)
  const original = study.numerics.manning
  const base = { n: '0.05', source: 'Test assumption for this grid' }
  const updated = updateManning(study, { mode: 'zoned', base, grid: '0 1 1\n1 0 0' })
  assert('manning' in updated.numerics && updated.numerics.manning)
  assert.deepEqual(updated.numerics.manning, {
    default: { n: 0.05, source: base.source },
    zones: original.zones,
    zone_ids: [0, 1, 1, 1, 0, 0],
  })
  assert.throws(() => updateManning(study, { mode: 'zoned', grid: '0 1 1\n2 0 0' }), /row 2, column 1/)
  assert.throws(() => updateManning(study, { mode: 'zoned', zones: [] }), /complete zone ID grid/)
  assert.throws(() => updateManning(study, { mode: 'zoned', base: { ...base, source: ' ' } }), /citation or documented assumption/)
  assert.deepEqual(updateManning(study, { mode: 'uniform' }).numerics, {
    ...study.numerics, manning: { default: original.default, zones: [], zone_ids: [] },
  })
  assert.equal('manning' in updateManning(study, { mode: 'off' }).numerics, false)
})

test('free outflow and tangent speed are described for the scheme of the study', () => {
  const first = lake()
  const staggered = structuredClone(first)
  assert('solver' in staggered.numerics || 'cfl' in staggered.numerics)
  Object.assign(staggered.numerics, { scheme: { kind: 'staggered' } })
  assert.match(boundaryReason('outflow', first), /copies the interior state/)
  assert.match(boundaryReason('supercritical_inflow', staggered), /refuses this condition/)
  assert.match(boundaryReason('river_level', staggered), /refuses this condition.*water level.*river inflow.*normal depth/)
  assert.match(boundaryReason('river_level', first), /may lie below part of the bed/)
  assert.match(boundaryReason('supercritical_inflow', first), /both inlet depth and inward discharge/)
  assert.match(boundaryReason('outflow', staggered), /none comes in.*depend on the initial water/)
  assert.match(tangentHelp(staggered), /only zero/)
  assert.doesNotMatch(boundaryReason('level', first), /stands still/)
  assert.match(boundaryReason('level', staggered), /water outside stands still.*river inflow/)
})

test('a stopped inflow is refused and points to a wall', () => {
  const inflow = { ...signalDraft(), mode: 'series' as const, samples: '0,0.1\n2,0' }
  assert.throws(() => readBoundary({ type: 'discharge', inflow }, undefined, 0), /greater than 0.*mirror wall/)
})

test('river slopes are asked for, never guessed, and never pass from an inlet to an outlet', () => {
  const study = lake()
  const river = { ...signalDraft(), constant: '12' }
  assert.deepEqual(readBoundary({ type: 'river_inflow', river }, undefined, 0),
    { kind: 'hydraulic', value: { river_inflow: { discharge_m3_s: { constant: 12 } } } })
  const sloped = readBoundary({ type: 'river_inflow', river, inletSlope: '0.01' }, undefined, 0)
  assert.deepEqual(sloped, { kind: 'hydraulic', value: { river_inflow: { discharge_m3_s: { constant: 12 }, slope: 0.01 } } })
  assert.throws(() => readBoundary({ type: 'normal_depth' }, sloped, 0), /Outlet slope must be a finite number/)
  assert.throws(() => readBoundary({ type: 'normal_depth', outletSlope: '0' }, undefined, 0), /Outlet slope must be greater than 0/)
  const outlet = readBoundary({ type: 'normal_depth', outletSlope: '0.02' }, undefined, 0)
  assert.deepEqual(outlet, { kind: 'hydraulic', value: { normal_depth: { slope: 0.02 } } })
  assert.equal('slope' in (readBoundary({ type: 'river_inflow', river }, outlet, 0) as { value: { river_inflow: object } }).value.river_inflow, false)
  // Clearing the field drops the slope, other edits keep it.
  const other = { ...river, constant: '0' }
  assert.deepEqual(readBoundary({ type: 'river_inflow', river: other }, sloped, 0),
    { kind: 'hydraulic', value: { river_inflow: { discharge_m3_s: { constant: 0 }, slope: 0.01 } } })
  assert.deepEqual(readBoundary({ type: 'river_inflow', inletSlope: ' ' }, sloped, 0),
    { kind: 'hydraulic', value: { river_inflow: { discharge_m3_s: { constant: 12 } } } })
  assert.throws(() => readBoundary({ type: 'river_inflow', river: { ...river, constant: '-1' } }, undefined, 0), /zero or greater/)
  assert.equal(showsInletSlope(study), false)
  Object.assign(study.numerics, { scheme: { kind: 'staggered' } })
  assert.equal(showsInletSlope(study), true)
})

test('a river level is asked for and never taken from a prescribed level', () => {
  const level = { kind: 'hydraulic', value: { level: { stage_m: { constant: 2 } } } } satisfies BoundaryCondition
  assert.throws(() => readBoundary({ type: 'river_level' }, level, 0), /River level must be a finite number/)
  const river = readBoundary({ type: 'river_level', riverStage: { ...signalDraft(), constant: '-1.5' } }, level, 0)
  assert.deepEqual(river, { kind: 'hydraulic', value: { river_level: { stage_m: { constant: -1.5 } } } })
  assert.deepEqual(readBoundary({ type: 'river_level' }, river, 0), river)
})
