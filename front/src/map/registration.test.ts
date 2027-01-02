import assert from 'node:assert/strict'
import { test } from 'node:test'
import { basemapRequest } from './basemap.ts'
import { exclusionRaster } from './exclusions.ts'
import { cellAtLocalPoint, cellCentre, keyboardCell, sampleState } from './grid.ts'
import type { MapGrid } from './grid.ts'
import { blockSize, fieldRaster, reduceField, reduceGround, terrainRaster } from './rasters.ts'

const grid: MapGrid = { columns: 3, rows: 2, west: 700_000, south: 6_600_000, cellWidth: 5, cellHeight: 8, crs: 'EPSG:2154' }

test('north-first cell centres use the exact projected origin and rectangular cell sizes', () => {
  assert.deepEqual(cellCentre(grid, 0, 0), { row: 0, column: 0, index: 0, x: 700_002.5, y: 6_600_012 })
  assert.deepEqual(cellCentre(grid, 1, 2), { row: 1, column: 2, index: 5, x: 700_012.5, y: 6_600_004 })
  for (const [x, y, index] of [[0.001, 15.999, 0], [14.999, 15.999, 2], [0.001, 0.001, 3], [14.999, 0.001, 5], [5, 8, 4]] as const) {
    assert.equal(cellAtLocalPoint(grid, x, y)?.index, index)
  }
  for (const [x, y] of [[-0.001, 8], [15, 8], [5, 16.001], [5, 0]] as const) {
    assert.equal(cellAtLocalPoint(grid, x, y), null)
  }
  assert.equal(cellAtLocalPoint(grid, 0, 16)?.index, 0)
  assert.equal(keyboardCell(grid, cellCentre(grid, 1, 1), 'ArrowUp')?.index, 1)
})

test('the north-first map palette keeps dry, missing, wet zero velocity and signed signals distinct', () => {
  const velocities = Float64Array.of(0, 0, NaN, -2, 2, 0)
  const counts = Uint8Array.of(0, 1, 1, 1, 1, 1)
  assert.equal(fieldRaster(grid, velocities, null, 'velocity'), null)
  assert.equal(sampleState(0, undefined, 'velocity'), 'unknown')
  const image = fieldRaster(grid, velocities, counts, 'velocity')
  assert.ok(image)
  const rgba = (index: number) => Array.from(image.pixels.slice(index * 4, index * 4 + 4))
  assert.equal(rgba(0)[3], 0)
  assert.notDeepEqual(rgba(1), rgba(2))
  assert.notDeepEqual(rgba(3), rgba(4))
  assert.equal(sampleState(0, undefined, 'depth'), 'dry')
  assert.equal(sampleState(-1, undefined, 'depth'), 'missing')
  assert.equal(sampleState(-1, undefined, 'scalar'), 'wet')
  const ground = terrainRaster(grid, Float64Array.of(10, 5, NaN, 30, 40, 35))
  assert.ok(ground)
  assert.notDeepEqual(ground.pixels.slice(0, 4), ground.pixels.slice(12, 16))
  assert.equal(ground.pixels[11], 255)
})

test('a reduced map keeps one wet cell, the furthest value from zero and the mean ground', () => {
  const wide: MapGrid = { ...grid, columns: 5, rows: 2, cellWidth: 6 }
  assert.deepEqual([5, 4, 2, 1].map(pixels => blockSize(wide, pixels)), [1, 2, 3, 6])
  // Columns 0 to 4. The first dot takes columns 0 and 1, the second 1 to 3, the third 3 and 4.
  const depths = Float64Array.of(0, 0.2, 0, 0, NaN, 0, 0, 0, 0, 0)
  const water = reduceField(wide, depths, null, 'depth', null, 2)
  assert.deepEqual(water.field, Float64Array.of(0.2, 0.2, NaN))
  assert.deepEqual([water.grid.columns, water.grid.rows, water.grid.cellWidth, water.grid.cellHeight], [3, 1, 10, 16])
  const states = Uint8Array.of(2, 1, 1, 1, 0, 1, 1, 1, 3, 1)
  const speeds = reduceField(wide, Float64Array.of(-3, 9, 1, 1, 0, 2, 2, 2, 5, 1), null, 'velocity', states, 2)
  assert.deepEqual([speeds.field, speeds.cellStates], [Float64Array.of(-3, 5, 5), Uint8Array.of(2, 3, 3)])
  assert.deepEqual(reduceGround(wide, Float64Array.of(1, 2, NaN, NaN, NaN, 3, 6, NaN, NaN, NaN), 2).ground, Float64Array.of(3, 4, NaN))
  assert.equal(reduceField(wide, depths, null, 'depth', null, 1).field, depths)
})

test('exclusion hatching remains within flagged cells with gaps for the underlying field', () => {
  const mask = Uint8Array.of(0, 0, 1, 0, 0, 0)
  const { pixels, width, height } = exclusionRaster(grid, mask)
  let hatch = 0
  let gaps = 0
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const alpha = pixels[(y * width + x) * 4 + 3]
      if (x < width * 2 / 3 || y >= height / 2) assert.equal(alpha, 0)
      else if (alpha) hatch++
      else gaps++
    }
  }
  assert.ok(hatch > 0 && gaps > hatch)
})

test('Plan IGN sends only a registered Lambert-93 bounding box and the allowlisted layer', () => {
  assert.equal(basemapRequest({ ...grid, crs: null }), null)
  assert.equal(basemapRequest({ ...grid, crs: 'EPSG:32631' }), null)
  const request = basemapRequest(grid)
  assert.equal(request?.origin, 'https://data.geopf.fr')
  assert.equal(request?.pathname, '/wms-r')
  assert.equal(request?.searchParams.get('BBOX'), '700000,6600000,700015,6600016')
  assert.equal(request?.searchParams.get('LAYERS'), 'GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2')
  assert.equal(request?.searchParams.get('CRS'), 'EPSG:2154')
  assert.equal(request?.searchParams.get('WIDTH'), '960')
  assert.equal(request?.searchParams.get('HEIGHT'), '1024')
})
