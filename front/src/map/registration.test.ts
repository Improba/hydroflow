import assert from 'node:assert/strict'
import { test } from 'node:test'
import { basemapRequest } from './basemap.ts'
import { exclusionRaster } from './exclusions.ts'
import { cellAtLocalPoint, cellCentre, keyboardCell, sampleState } from './grid.ts'
import type { MapGrid } from './grid.ts'
import { fieldRaster, terrainRaster } from './rasters.ts'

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

test('exclusion hatching remains within flagged cells with gaps for the underlying field', () => {
  const mask = Uint8Array.of(0, 0, 1, 0, 0, 0)
  const { pixels, width, height } = exclusionRaster(grid, mask)
  let hatch = 0
  let gaps = 0
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const alpha = pixels[(y * width + x) * 4 + 3]
      if (x < width * 2 / 3 || y >= height / 2) assert.equal(alpha, 0)
      else {
        const border = x === width * 2 / 3 || y === 0 || x === width - 1 || y === height / 2 - 1
        if (border) assert.ok(alpha !== undefined && alpha > 0, 'Outline must survive a marker covering the cell centre')
        if (alpha) hatch++
        else gaps++
      }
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
