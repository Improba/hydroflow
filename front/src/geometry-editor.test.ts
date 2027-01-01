import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { cellCentre } from './map/grid.ts'
import { bounds, cropBetween, cropStudy, observationError, selection, studioGeometry } from './prepare/geometry.ts'
import type { Study } from './studio/api.ts'
import { mapGrid, terrainValues } from './studio/grid.ts'

function dummy(): Study {
  return JSON.parse(readFileSync(new URL('../../crates/hydroflow-model/examples/dummy.json', import.meta.url), 'utf8')) as Study
}

const sample = { left: 1, top: 0, right: 4, bottom: 2 }
const whole = { left: 0, top: 0, right: 4, bottom: 3 }

function withArrays(study: Study) {
  const values = Array.from({ length: 12 }, (_, i) => i)
  study.domain.terrain = { kind: 'grid', elevation_m: values }
  study.conditions.initial = { depth_m: values.map(n => n + 20), qx_m2_s: values, qy_m2_s: values.map(n => -n) }
  study.numerics = {
    gravity: 9.81, cfl: 0.5, dry_depth: 0.001, threads: 1,
    manning: { default: { n: 0.035, source: 'Test fixture' }, zone_ids: values.map(n => n % 2), zones: [{ n: 0.04, source: 'Test fixture' }] },
  }
  study.domain.terrain_metadata = {
    artefact_sha256: 'a'.repeat(64),
    bed: { kind: 'assumption', description: 'Test bed' },
    provenance: [{
      horizontal_reference: 'epsg_geo_key', input_sha256: 'b'.repeat(64), raster_sha256: 'c'.repeat(64),
      licence: 'Open Licence 2.0', source: 'Test fixture', source_date: '2026-01-01', transformations: [],
    }],
  }
  return study
}

function result(study: Study, cells = sample) {
  const cropped = cropStudy(study, cells)
  assert.ok(cropped.study, cropped.error)
  return cropped.study
}

function checkedPoint(easting_m: number, northing_m: number) {
  return { easting_m, northing_m }
}

test('north-first crop slices every cell array and retains the source registration and provenance', () => {
  const study = withArrays(dummy())
  const next = result(study)
  assert.equal(next.domain.grid.origin_easting_m, 700002.75)
  assert.equal(next.domain.grid.origin_northing_m, 6600000.75)
  assert.deepEqual(next.domain.terrain, { kind: 'grid', elevation_m: [1, 2, 3, 5, 6, 7] })
  assert.deepEqual(next.conditions.initial, { depth_m: [21, 22, 23, 25, 26, 27], qx_m2_s: [1, 2, 3, 5, 6, 7], qy_m2_s: [-1, -2, -3, -5, -6, -7] })
  assert.ok('manning' in next.numerics)
  assert.deepEqual(next.numerics.manning?.zone_ids, [1, 0, 1, 1, 0, 1])
  assert.equal(next.domain.terrain_metadata?.artefact_sha256, undefined)
  assert.deepEqual(next.domain.terrain_metadata?.bed, study.domain.terrain_metadata?.bed)
  assert.deepEqual(next.domain.terrain_metadata?.provenance, study.domain.terrain_metadata?.provenance?.map(source =>
    ({ ...source, transformations: ['clip_to_extent'] })))
  assert.deepEqual(study.domain.terrain_metadata?.provenance?.[0]?.transformations, [])
  assert.equal(study.domain.terrain_metadata?.artefact_sha256, 'a'.repeat(64))
  assert.deepEqual(next.conditions.boundaries.map(segment => [segment.edge, segment.start_index, segment.end_index_exclusive]),
    [['north', 0, 3], ['east', 0, 2], ['south', 0, 3], ['west', 0, 2]])
})

test('south-first cell-centred crop takes rows and edge segments in storage order', () => {
  const study = withArrays(dummy())
  study.domain.grid = { ...study.domain.grid, origin_corner: 'south_west', row_order: 'south_to_north',
    pixel_registration: 'cell_centre', origin_easting_m: 701.5, origin_northing_m: 6599994.5 }
  const east = study.conditions.boundaries[1]
  assert.ok(east)
  study.conditions.boundaries.splice(1, 1, { ...east, condition: { kind: 'wall' }, end_index_exclusive: 2 }, { ...east, start_index: 2 })
  const map = mapGrid(study)
  const first = cellCentre(map, 1, 3)
  const second = cellCentre(map, 0, 1)
  assert.ok(first && second)
  assert.deepEqual(selection(study, first), first)
  assert.deepEqual(cropBetween(first, second), sample)
  const next = result(study)
  assert.deepEqual(next.domain.terrain, { kind: 'grid', elevation_m: [5, 6, 7, 9, 10, 11] })
  assert.deepEqual(terrainValues(next), Float64Array.of(9, 10, 11, 5, 6, 7))
  assert.equal(next.domain.grid.origin_easting_m, 704)
  assert.equal(next.domain.grid.origin_northing_m, 6599997)
  assert.deepEqual(bounds(next.domain.grid), { west: 702.75, east: 710.25, south: 6599995.75, north: 6600000.75 })
  assert.deepEqual(bounds(study.domain.grid, sample), bounds(next.domain.grid))
  assert.deepEqual(next.conditions.boundaries.filter(segment => segment.edge === 'east'), [
    { ...east, condition: { kind: 'wall' }, end_index_exclusive: 1 }, { ...east, start_index: 1, end_index_exclusive: 2 },
  ])
  assert.equal(selection(next, first), null)
})

test('crop leaves unsupported boundary moves and excluded observations in the original study', () => {
  const study = dummy()
  assert.equal(result(study, whole), study)
  assert.match(cropStudy(study, { ...sample, right: 3 }).error ?? '', /moves the east boundary/)
  const east = study.conditions.boundaries[1]
  assert.ok(east)
  study.conditions.boundaries[1] = { ...east, start_index: 2 }
  study.conditions.boundaries.push({ edge: 'east', start_index: 0, end_index_exclusive: 2, condition: { kind: 'wall' } })
  assert.match(cropStudy(study, sample).error ?? '', /removes an open or prescribed segment/)
  study.domain.probes = [{ id: 'Bank', point: checkedPoint(700000.25, 6600000.75) }]
  assert.match(cropStudy(study, sample).error ?? '', /excludes probe “Bank”/)
  assert.equal(study.domain.probes[0]?.id, 'Bank')
  assert.equal(study.domain.grid.columns, 4)
})

test('exact observation coordinates include exterior edges and names are unique across both kinds', () => {
  const { domain } = dummy()
  const corner = checkedPoint(700000.25, 6599993.25)
  const opposite = checkedPoint(700010.25, 6600000.75)
  const cross = { id: 'Crossing', start: corner, end: opposite }
  assert.equal(observationError(domain, cross, null), null)
  domain.sections = [cross]
  assert.equal(observationError(domain, cross, cross.id), null)
  assert.match(observationError(domain, { id: cross.id, point: corner }, null) ?? '', /unique/)
  assert.equal(observationError(domain, { id: 'crossing', point: corner }, null), null)
  assert.match(observationError(domain, { id: 'Control\t', point: corner }, null) ?? '', /control characters/)
  assert.match(observationError(domain, { id: 'Outside', point: checkedPoint(700000.249999, 6599993.25) }, null) ?? '', /boundary/)
  assert.match(observationError(domain, { id: 'Collapsed', start: corner, end: corner }, null) ?? '', /distinct endpoints/)
  assert.deepEqual(studioGeometry(domain).sections, [cross])
})

test('a bed without raster sources remains a bed-only declaration after cropping', () => {
  const study = withArrays(dummy())
  study.domain.terrain_metadata = { bed: { kind: 'assumption', description: 'Existing bed' } }
  assert.deepEqual(result(study).domain.terrain_metadata, study.domain.terrain_metadata)
})

function withZone(study: Study, first_column: number, columns: number) {
  const ground = Array.from({ length: 3 * columns * 4 }, (_, i) => i / 8)
  study.domain.refinement = {
    zones: [{ id: 'Mill', outline: [[700005.25, 6599995.75], [700007.75, 6599995.75], [700007.75, 6599998.25]], level: 1 }],
    ground: { first_row: 0, first_column, rows: 3, columns, divisions: 2, elevation_m: ground,
      provenance: { horizontal_reference: 'epsg_geo_key', input_sha256: 'b'.repeat(64), raster_sha256: 'c'.repeat(64),
        licence: 'Test', source: 'Test fixture', source_date: '2026-01-01', transformations: [] } },
  }
  return study
}

/** Elevation of a sample at a position in the domain, independent of the rectangle that holds it. */
function sampleAt(study: Study, easting: number, northing: number) {
  const { grid, refinement } = study.domain
  const ground = refinement?.ground
  assert.ok(ground)
  const { west, north } = bounds(grid)
  const n = ground.divisions
  const column = Math.floor((easting - west) / grid.cell_width_m * n) - ground.first_column * n
  const row = Math.floor((north - northing) / grid.cell_height_m * n) - ground.first_row * n
  assert.ok(column >= 0 && column < ground.columns * n && row >= 0 && row < ground.rows * n)
  assert.equal(ground.elevation_m.length, ground.columns * n * ground.rows * n)
  return ground.elevation_m[row * ground.columns * n + column]
}

for (const order of ['north', 'south']) {
  test(`a ${order}-first crop keeps every fine elevation and zone at its coordinates`, () => {
    const study = withZone(withArrays(dummy()), 0, 4)
    if (order === 'south') study.domain.grid = { ...study.domain.grid, origin_corner: 'south_west', row_order: 'south_to_north',
      pixel_registration: 'cell_corner', origin_easting_m: 700000.25, origin_northing_m: 6599993.25 }
    for (const edge of study.conditions.boundaries) edge.condition = { kind: 'wall' }
    const before = structuredClone(study.domain.refinement)
    const next = result(study, { left: 1, top: 1, right: 4, bottom: 3 })
    assert.deepEqual(next.domain.refinement?.zones, study.domain.refinement?.zones)
    const extent = bounds(next.domain.grid)
    for (let x = extent.west + 0.6; x < extent.east; x += 1.25) {
      for (let y = extent.south + 0.6; y < extent.north; y += 1.25) {
        assert.equal(sampleAt(next, x, y), sampleAt(study, x, y))
      }
    }
    assert.deepEqual(next.domain.refinement?.ground?.provenance?.transformations, ['clip_to_extent'])
    assert.deepEqual(study.domain.refinement, before)
  })
}

test('a crop beside the fine ground moves it whole, and a crop through a zone is refused', () => {
  const study = withZone(withArrays(dummy()), 1, 3)
  for (const edge of study.conditions.boundaries) edge.condition = { kind: 'wall' }
  const next = result(study, { left: 1, top: 0, right: 4, bottom: 3 })
  assert.deepEqual(next.domain.refinement?.ground, { ...study.domain.refinement?.ground, first_column: 0 })
  assert.match(cropStudy(study, { left: 0, top: 0, right: 2, bottom: 3 }).error ?? '', /cuts fine zone “Mill”/)
})
