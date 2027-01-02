import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fieldRaster } from './map/rasters.ts'
import { depthStates, extentValues, loadPeak, readPeak, speedValues } from './results/fields.ts'
import type { PeakMetadata } from './results/fields.ts'

const grid = {
  columns: 3, rows: 2, origin_easting_m: 700_000, origin_northing_m: 6_600_000,
  origin_corner: 'south_west', pixel_registration: 'cell_corner', axis_order: 'easting_northing',
  row_order: 'south_to_north', cell_width_m: 5, cell_height_m: 8, missing_data: 'reject',
} as const
const map = { columns: 3, rows: 2, west: 700_000, south: 6_600_000, cellWidth: 5, cellHeight: 8, crs: 'EPSG:2154' }
const metadata: PeakMetadata = {
  run_id: 'run-test', field: 'depth', unit: 'm', grid, quality: 'partial', state: 'interrupted',
  frame_count: 7, expected_frame_count: 10, sampled_frame_count: 7,
  first_elapsed_s: 0, last_elapsed_s: 60, period_s: 10, dry_depth_m: 0.01,
}

function peakBytes(meta: PeakMetadata, values: number[], states: number[]) {
  const json = new TextEncoder().encode(JSON.stringify(meta))
  const bytes = new Uint8Array(4 + json.length + 8 * values.length + states.length)
  const data = new DataView(bytes.buffer)
  data.setUint32(0, json.length, true)
  bytes.set(json, 4)
  values.forEach((value, cell) => data.setFloat64(4 + json.length + 8 * cell, value, true))
  bytes.set(states, 4 + json.length + 8 * values.length)
  return bytes.buffer
}

test('peak depth reorders both arrays, preserves thin dry maxima and carries the saved interval', () => {
  const bytes = peakBytes(metadata, [0.009, 0, 9.5, 3.75, 2, 0], [1, 0, 2, 2, 2, 1])
  const decoded = readPeak(bytes, 'run-test', 'depth', grid)
  assert.deepEqual([...decoded.values], [3.75, 2, 0, 0.009, NaN, 9.5])
  assert.deepEqual([...decoded.states], [2, 2, 1, 1, 0, 2])
  assert.deepEqual(decoded.metadata, metadata)
})

test('peak speed reads the north-first archive and preserves unknown wetness and zero speed', async t => {
  const northGrid = { ...grid, origin_corner: 'north_west', row_order: 'north_to_south' } as const
  const header = { ...metadata, field: 'speed', unit: 'm/s', grid: northGrid } as const
  const bytes = peakBytes(header, [5, 0, 8, 0, 1, 7], [3, 3, 3, 0, 3, 3])
  const signal = new AbortController().signal
  const get = t.mock.method(globalThis, 'fetch', async (path: string, init?: RequestInit) => {
    assert.equal(path, '/api/v1/studio/runs/run-test/peaks/speed')
    assert.equal(init?.signal, signal)
    return new Response(bytes)
  })
  const decoded = await loadPeak('run-test', 'speed', northGrid, signal)
  assert.equal(get.mock.calls.length, 1)
  assert.deepEqual([...decoded.values], [5, 0, 8, NaN, 1, 7])
  assert.deepEqual([...decoded.states], [3, 3, 3, 0, 3, 3])
})

test('an unsampled peak map carries no interval and all cells are unavailable', () => {
  const header = { ...metadata, sampled_frame_count: 0, first_elapsed_s: null, last_elapsed_s: null }
  const values = [0, 0, 0, 0, 0, 0]
  const decoded = readPeak(peakBytes(header, values, values), 'run-test', 'depth', grid)
  assert.deepEqual([...decoded.values], Array(6).fill(NaN))
  assert.equal(decoded.metadata.sampled_frame_count, 0)
})

test('peak decoder rejects truncated payloads and mismatched field, run, registration and counts', () => {
  const values = [1, 2, 3, 4, 5, 6]
  const states = [2, 2, 2, 2, 2, 2]
  const bytes = peakBytes(metadata, values, states)
  assert.throws(() => readPeak(bytes.slice(0, 3), 'run-test', 'depth', grid), /metadata length/)
  assert.throws(() => readPeak(bytes.slice(0, 5), 'run-test', 'depth', grid), /metadata is truncated/)
  assert.throws(() => readPeak(bytes.slice(0, -1), 'run-test', 'depth', grid), /size/)
  assert.throws(() => readPeak(bytes, 'other-run', 'depth', grid), /metadata/)
  assert.throws(() => readPeak(bytes, 'run-test', 'speed', grid), /metadata/)
  assert.throws(() => readPeak(bytes, 'run-test', 'depth', { ...grid, origin_easting_m: 701_000 }), /metadata/)
  for (const changes of [{ sampled_frame_count: 8 }, { expected_frame_count: 6 }, { last_elapsed_s: 70 }, { unit: 'm/s' }]) {
    const invalid = peakBytes({ ...metadata, ...changes } as PeakMetadata, values, states)
    assert.throws(() => readPeak(invalid, 'run-test', 'depth', grid), /metadata/)
  }
  assert.throws(() => readPeak(peakBytes(metadata, values, [2, 2, 2, 2, 2, 4]), 'run-test', 'depth', grid), /cell state/)
  assert.throws(() => readPeak(peakBytes(metadata, [1, 2, -3, 4, 5, 6], states), 'run-test', 'depth', grid), /invalid value/)
})

test('instantaneous speed uses both components and extent uses the strict dry threshold', () => {
  const speed = speedValues(Float64Array.of(-3, 0, 8, NaN, 3, Number.MAX_VALUE),
    Float64Array.of(4, 0, -15, 2, Infinity, Number.MAX_VALUE))
  assert.deepEqual([...speed], [5, 0, 17, NaN, NaN, NaN])
  assert.throws(() => speedValues(Float64Array.of(1), Float64Array.of(1, 2)), /different sizes/)
  const depths = Float64Array.of(0, 0.009, 0.01, 0.011, NaN, -0.5)
  assert.deepEqual([...extentValues(depths, 0.01)], [0, 0, 0, 1, NaN, NaN])
  assert.deepEqual([...depthStates(depths, 0.01)], [1, 1, 1, 2, 0, 0])
})

test('speed distinguishes wet zero from dry and missing depth, and extent colours only inundated cells', () => {
  const speed = Float64Array.of(0, 0, 2, 5, 8, 5)
  assert.equal(fieldRaster(map, speed, null, 'speed'), null)
  const states = Uint8Array.of(1, 2, 0, 2, 3, 2)
  const rendered = fieldRaster(map, speed, null, 'speed', undefined, states)
  assert.ok(rendered)
  const rgba = (cell: number) => [...rendered.pixels.slice(cell * 4, cell * 4 + 4)]
  assert.deepEqual(rgba(0), [0, 0, 0, 0])
  for (const other of [0, 1, 2]) assert.notDeepEqual(rgba(4), rgba(other))
  assert.equal(rgba(1)[3], 242)
  assert.equal(rgba(2)[3], 255)
  assert.notDeepEqual(rgba(1), rgba(3))
  assert.deepEqual(rgba(3), rgba(5))

  const extent = fieldRaster(map, Float64Array.of(0, 1, NaN, 1, 0, NaN), null, 'extent')
  assert.ok(extent)
  assert.deepEqual([3, 7, 11, 15, 19, 23].map(index => extent.pixels[index]), [0, 242, 255, 242, 0, 255])
  assert.deepEqual(extent.pixels.slice(4, 8), extent.pixels.slice(12, 16))
})
