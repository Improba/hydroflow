import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { mapApplicability } from './map/exclusions.ts'
import { readFrame } from './studio/api.ts'
import type { Study } from './studio/api.ts'
import { mapGrid, northFirst } from './studio/grid.ts'
import { describeOutletWarning } from './studio/run-warnings.ts'
import { routeFromHash, routeHref, runDiagnosticsHref } from './studio/screens.ts'

function dummyStudy(): Study {
  return JSON.parse(readFileSync(new URL('../../crates/hydroflow-model/examples/dummy.json', import.meta.url), 'utf8')) as Study
}

test('historical south-first cell-centred archives align values with north-first map coordinates', () => {
  const study = dummyStudy()
  study.domain.grid = {
    ...study.domain.grid,
    columns: 2,
    rows: 3,
    cell_width_m: 5,
    cell_height_m: 3,
    origin_easting_m: 702.5,
    origin_northing_m: 601.5,
    pixel_registration: 'cell_centre',
    row_order: 'south_to_north',
    origin_corner: 'south_west',
  }
  assert.deepEqual(mapGrid(study), {
    columns: 2, rows: 3, cellWidth: 5, cellHeight: 3, west: 700, south: 600, crs: 'EPSG:2154',
  })
  assert.deepEqual(northFirst(study, [1, 2, 3, 4, 5, 6]), Float64Array.of(5, 6, 3, 4, 1, 2))
  study.domain.grid = { ...study.domain.grid, origin_northing_m: 607.5, origin_corner: 'north_west', row_order: 'north_to_south' }
  assert.equal(mapGrid(study).south, 600)
  assert.deepEqual(northFirst(study, [5, 6, 3, 4, 1, 2]), Float64Array.of(5, 6, 3, 4, 1, 2))
})

test('recorded slices preserve f64 values and enforce the expected cell count', () => {
  const bytes = Uint8Array.of(0, 0, 0, 0, 0, 0, 224, 63, 0, 0, 0, 0, 0, 0, 0, 192).buffer
  assert.deepEqual(readFrame(bytes, 2), Float64Array.of(0.5, -2))
  assert.throws(() => readFrame(bytes, 1), /frame size does not match/)
})

test('only registered exclusions are placed on the north-first map', () => {
  const study = dummyStudy()
  const { domain } = study
  domain.grid = { ...domain.grid, columns: 2, rows: 3, row_order: 'south_to_north', origin_corner: 'south_west' }
  assert.deepEqual(mapApplicability(study), { kind: 'unverified', reason: 'missing_mask' })
  const mask: NonNullable<Study['domain']['exclusion_mask']> = {
    registration: { kind: 'unverified', reason: 'Unknown source coordinates' },
    provenance: { source: 'Test fixture', description: 'One exclusion on each edge' },
    excluded: [true, false, false, false, false, true],
  }
  domain.exclusion_mask = mask
  assert.deepEqual(mapApplicability(study), { kind: 'unverified', reason: 'registration' })
  mask.registration = { kind: 'registered', projected_crs: domain.projected_crs, grid: domain.grid }
  assert.deepEqual(mapApplicability(study), { kind: 'registered', excluded: Uint8Array.of(0, 1, 0, 0, 1, 0) })
  mask.excluded.fill(false)
  assert.deepEqual(mapApplicability(study), { kind: 'registered', excluded: null })
})

test('study and run deep links escape IDs and invalid locations return to Studies', () => {
  assert.deepEqual(routeFromHash(routeHref('run', 'run #1')), { page: 'run', id: 'run #1' })
  assert.deepEqual(routeFromHash('#/runs'), { page: 'runs' })
  assert.deepEqual(routeFromHash('#/study/%E0%A4%A'), { page: 'home' })
  assert.deepEqual(routeFromHash('#/study/a/b'), { page: 'home' })
})

test('diagnostics links select the requested run and preserve encoded IDs', () => {
  assert.deepEqual(routeFromHash(runDiagnosticsHref('run ? #1')), { page: 'run', id: 'run ? #1', view: 'diagnostics' })
})

test('known outlet warnings explain what happened at rounded simulated elapsed times', () => {
  assert.equal(describeOutletWarning(
    'Free outflow admitted backflow from t=5.679935931195396e2 s. Review the outlet prescription and diagnostics.backflow_m3.'),
  'Water entered through a free outlet. First recorded at 567.99 s of simulated time.')
  assert.equal(describeOutletWarning(
    'Free outflow used approximate critical or subcritical extrapolation from t=0e0 s. The result may depend on the initial water. Review it.'),
  'Free outflow used an approximate boundary condition, so the result may depend on the initial water. First recorded at 0 s of simulated time.')
  assert.match(describeOutletWarning('Free outflow admitted backflow from t=4e-4 s.') ?? '', /before 0.01 s/)
  assert.equal(describeOutletWarning('Free outflow admitted backflow from t=1e999 s.'), null)
  assert.equal(describeOutletWarning('Runtime limit reached.'), null)
})
