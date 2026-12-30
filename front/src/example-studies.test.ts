import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import reyranManifest from '../../data/examples/reyran/manifest.json' with { type: 'json' }
import type { Study } from './studio/api.ts'
import { applyExamplePreset, bridgeInflow, examplePreset, openExample, readReyranFile, reyranBed } from './studio/example-studies.ts'

function bridgeFixture(file: string) {
  return readFileSync(new URL(`../../data/examples/bridge/${file}.json`, import.meta.url), 'utf8')
}

test('the offline bridge preset replaces only the supplied west boundary input', async () => {
  const original = await openExample('bridge')
  const expected = JSON.parse(bridgeFixture('study')) as Study
  assert.deepEqual(original, expected)
  assert.deepEqual(bridgeInflow(original)?.signal, JSON.parse(bridgeFixture('original-inflow')))
  const preset = examplePreset(original)
  assert.equal(preset?.id, 'reduced-inflow')
  assert.deepEqual(preset.changes, [{ time: 126, from: 0.9, to: 0.5 }, { time: 156, from: 0.9, to: 0.5 }])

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

test('the Reyran roughness preset preserves the other study settings', async () => {
  const study = structuredClone(await openExample('bridge'))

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
  assert.equal(examplePreset(study)?.id, 'reyran-roughness')

  const copy = applyExamplePreset(study)
  const expected = structuredClone(study)
  assert.ok('dry_depth' in expected.numerics)
  expected.numerics.manning!.default.n = 0.045
  assert.deepEqual(copy, expected)
  assert.equal(study.numerics.manning.default.n, 0.035)
  assert.equal(examplePreset(copy), null)
  assert.ok(reyranBed({ ...copy, name: 'Roughness variant' }))
})

test('the prepared Reyran picker rejects an altered release with the registered size and metadata', async () => {
  const baseline = reyranManifest.inputs.baseline
  const study = structuredClone(await openExample('bridge'))
  const cells = reyranManifest.grid.rows * reyranManifest.grid.columns
  study.domain.grid = reyranManifest.grid as Study['domain']['grid']
  study.domain.terrain_metadata = { bed: { kind: 'assumption', description: baseline.bed } }
  study.conditions.initial = { depth_m: new Array(cells).fill(0), qx_m2_s: new Array(cells).fill(0), qy_m2_s: new Array(cells).fill(0) }
  assert.ok(reyranBed(study))
  const source = JSON.stringify(study)
  const sameSize = new Blob([source, ' '.repeat(baseline.input_bytes - Buffer.byteLength(source))])
  assert.equal(sameSize.size, baseline.input_bytes)
  await assert.rejects(readReyranFile(sameSize), /matches the example manifest/)
  await assert.rejects(readReyranFile(new Blob(['not JSON'])), /matches the example manifest/)
})
