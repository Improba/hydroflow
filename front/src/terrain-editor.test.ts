import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { inspectTerrain } from './prepare/terrain-api.ts'
import { readBed, readExtent, replaceTerrain, terrainExtent } from './prepare/terrain.ts'
import type { Study } from './studio/api.ts'

function fixture(name = 'hydraulic'): Study {
  return JSON.parse(readFileSync(new URL(`../../crates/hydroflow-model/examples/${name}.json`, import.meta.url), 'utf8')) as Study
}

test('terrain replacement resets spatially coupled inputs and preserves the study controls', () => {
  const study = fixture()
  assert.ok('cfl' in study.numerics)
  const oldRoughness = { n: 0.02, source: 'Example default' }
  study.numerics.manning = { default: oldRoughness, zone_ids: [1], zones: [{ n: 0.03, source: 'Example override' }] }
  study.domain.probes = [{ id: 'Old probe', point: { easting_m: 0, northing_m: 0 } }]
  const domain: Study['domain'] = {
    ...study.domain,
    grid: { ...study.domain.grid, rows: 2, columns: 3 },
    terrain: { kind: 'grid', elevation_m: [2, 3, 5, 6, 8, 9] },
    terrain_metadata: { bed: { kind: 'bathymetry', source: 'Included survey' } },
  }
  const next = replaceTerrain(study, domain)
  assert.equal(next.domain.terrain, domain.terrain)
  assert.equal(next.domain.terrain_metadata, domain.terrain_metadata)
  assert.deepEqual(next.conditions.initial, { depth_m: [0, 0, 0, 0, 0, 0], qx_m2_s: [0, 0, 0, 0, 0, 0], qy_m2_s: [0, 0, 0, 0, 0, 0] })
  assert.deepEqual(next.conditions.boundaries, [
    { edge: 'north', start_index: 0, end_index_exclusive: 3, condition: { kind: 'wall' } },
    { edge: 'east', start_index: 0, end_index_exclusive: 2, condition: { kind: 'wall' } },
    { edge: 'south', start_index: 0, end_index_exclusive: 3, condition: { kind: 'wall' } },
    { edge: 'west', start_index: 0, end_index_exclusive: 2, condition: { kind: 'wall' } },
  ])
  assert.equal(next.conditions.duration_s, study.conditions.duration_s)
  assert.equal(next.conditions.start_time_utc, study.conditions.start_time_utc)
  assert.equal(next.outputs, study.outputs)
  assert.ok('cfl' in next.numerics)
  assert.deepEqual(next.numerics.manning, { default: oldRoughness, zone_ids: [], zones: [] })
  assert.deepEqual(next.domain.probes, [])
  assert.deepEqual(next.domain.sections, [])
  assert.equal(study.domain.probes.length, 1)
  assert.deepEqual(study.numerics.manning.zone_ids, [1])

  const dummy = fixture('dummy')
  const diagnostic = replaceTerrain(dummy, domain)
  assert.equal(diagnostic.conditions.initial, undefined)
  assert.equal(diagnostic.numerics, dummy.numerics)
})

test('terrain crop bounds use the outer raster edges and require a finite rectangle', () => {
  const grid = fixture().domain.grid
  const bounds = terrainExtent({ ...grid, columns: 3, rows: 2, cell_width_m: 4, cell_height_m: 2,
    origin_corner: 'north_west', pixel_registration: 'cell_centre', origin_easting_m: 102, origin_northing_m: 53 })
  assert.deepEqual(bounds, { min_easting_m: 100, max_easting_m: 112, min_northing_m: 50, max_northing_m: 54 })
  const data = new FormData()
  for (const [key, value] of Object.entries(bounds)) data.set(key, String(value))
  assert.deepEqual(readExtent(data), bounds)
  data.set('min_easting_m', '120')
  assert.throws(() => readExtent(data), /Lambert-93 bounds/)
  data.set('min_easting_m', '')
  assert.throws(() => readExtent(data), /Lambert-93 bounds/)
})

test('terrain bed declarations capture the intended evidence', () => {
  assert.deepEqual(readBed('assumption', '  Surveyed surface treated as bed  '),
    { kind: 'assumption', description: 'Surveyed surface treated as bed' })
  assert.deepEqual(readBed('bathymetry', 'Riverbed survey included'),
    { kind: 'bathymetry', source: 'Riverbed survey included' })
  assert.throws(() => readBed('assumption', '   '), /nonblank bed declaration/)
  assert.throws(() => readBed('bathymetry', 'Survey\nname'), /without control codes/)
})

test('local import digests exact bytes and uploads them in protocol order before decoding', async context => {
  const chunkSize = 512 * 1024
  const bytes = Buffer.concat([Buffer.alloc(chunkSize, 231), Buffer.from([8, 9, 10])])
  const digest = createHash('sha256').update(bytes).digest('hex')
  const chunks: Buffer[] = []
  const calls: string[] = []
  const offsets: number[] = []
  const options = { source: 'Fixture', licence: 'Test fixture', source_date: '2025-03-13' }
  context.mock.method(globalThis, 'fetch', (path: string, init?: RequestInit) => {
    calls.push(path)
    assert.equal(init?.method, 'POST')
    assert.equal(init?.credentials, 'omit')
    const request = JSON.parse(String(init?.body))
    assert.equal(request.input_sha256, digest)
    if (path === '/api/v1/terrain/upload-chunk') {
      assert.equal(request.size_bytes, bytes.length)
      offsets.push(request.offset_bytes)
      const chunk = Buffer.from(request.data_base64, 'base64')
      chunks.push(chunk)
      return Promise.resolve(Response.json({ input_sha256: digest, received_bytes: request.offset_bytes + chunk.length }))
    }
    assert.deepEqual(request.options, options)
    return Promise.resolve(Response.json({ artefact_sha256: 'a'.repeat(64), artefact_path: 'terrain-imports/fixture.json' }))
  })
  const signal = new AbortController().signal
  const file = new File([bytes], 'terrain.zip')
  await assert.rejects(inspectTerrain(file, { ...options, expected_sha256: '0'.repeat(64) }, signal, () => undefined), /expected SHA-256/)
  assert.deepEqual(calls, [])
  const progress: number[] = []
  const result = await inspectTerrain(file, options, signal, fraction => progress.push(fraction))
  assert.equal(result.artefact_sha256, 'a'.repeat(64))
  assert.deepEqual(calls, ['/api/v1/terrain/upload-chunk', '/api/v1/terrain/upload-chunk', '/api/v1/terrain/import'])
  assert.deepEqual(offsets, [0, chunkSize])
  assert.deepEqual(Buffer.concat(chunks), bytes)
  assert.deepEqual(progress, [chunkSize / bytes.length, 1])
})
