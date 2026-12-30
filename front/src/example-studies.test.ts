import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import type { Study } from './studio/api.ts'
import { applyExamplePreset, bridgeInflow, checkReyranFile, examplePreset, openExample, reyranBed } from './studio/example-studies.ts'

function bridgeFixture(file: string) {
  return readFileSync(new URL(`../../data/examples/bridge/${file}.json`, import.meta.url), 'utf8')
}

test('the offline bridge preset replaces only the supplied west boundary input', async () => {
  const original = await openExample('bridge')
  const expected = JSON.parse(bridgeFixture('study')) as Study
  assert.deepEqual(original, expected)
  assert.deepEqual(bridgeInflow(original)?.signal, JSON.parse(bridgeFixture('original-inflow')))
  assert.equal(examplePreset(original)?.id, 'reduced-inflow')

  const west = expected.conditions.boundaries.find(segment => segment.edge === 'west')
  assert.ok(west && west.condition.kind === 'hydraulic' && typeof west.condition.value === 'object'
    && 'discharge' in west.condition.value)
  west.condition.value.discharge.inflow_m2_s = JSON.parse(bridgeFixture('reduced-inflow'))

  const copy = applyExamplePreset(original)
  assert.deepEqual(copy, expected)
  assert.equal(bridgeInflow(copy)?.label, 'Reduced incoming flow')
  assert.equal(examplePreset(copy), null)
  assert.deepEqual(original, JSON.parse(bridgeFixture('study')))
})

test('the bridge preset requires a single west discharge boundary with the original input', async () => {
  const study = structuredClone(await openExample('bridge'))
  const west = study.conditions.boundaries.find(segment => segment.edge === 'west')!
  study.conditions.boundaries.push({ ...west, condition: { kind: 'wall' } })
  assert.equal(examplePreset(study), null)
  assert.throws(() => applyExamplePreset(study), /input is unavailable/)
})

test('the prepared Reyran picker and copy support the declared exercise roughness pair', async () => {
  const study = structuredClone(await openExample('bridge'))
  assert.throws(() => checkReyranFile(JSON.stringify(study)), /Choose a prepared 5 m Reyran gorge study/)
  assert.throws(() => checkReyranFile('not JSON'), /HydroFlow JSON format/)
  assert.throws(() => checkReyranFile('{"numerics":"invalid"}'), /Choose a prepared 5 m Reyran gorge study/)

  const digest = '0'.repeat(64)
  study.domain.terrain_metadata = {
    bed: { kind: 'assumption', description: 'Fictional 85 m NGF release.' },
    provenance: [{
      source: 'IGN, MNT LiDAR HD', source_date: '2021-01-01', licence: 'Test fixture',
      input_sha256: digest, raster_sha256: digest,
      horizontal_reference: 'epsg_geo_key', transformations: [],
    }],
  }
  study.domain.grid = { ...study.domain.grid, columns: 400, rows: 600, cell_width_m: 5, cell_height_m: 5 }
  assert.ok('dry_depth' in study.numerics)
  study.numerics.manning = { default: { n: 0.035, source: 'Exercise assumption' }, zones: [], zone_ids: [] }
  checkReyranFile(JSON.stringify(study))
  assert.equal(examplePreset(study)?.id, 'reyran-roughness')

  const copy = applyExamplePreset(study)
  const expected = structuredClone(study)
  assert.ok('dry_depth' in expected.numerics)
  expected.numerics.manning!.default.n = 0.045
  assert.deepEqual(copy, expected)
  assert.equal(study.numerics.manning.default.n, 0.035)
  assert.equal(examplePreset(copy), null)
  assert.ok(reyranBed({ ...copy, name: 'Roughness variant' }))
  checkReyranFile(JSON.stringify(copy))
})
