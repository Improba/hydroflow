import type { Study } from '../studio/api.ts'
import type { MapGrid } from './grid.ts'
import { rasterSize } from './rasters.ts'
import type { ColourRaster } from './rasters.ts'

export type MapApplicability =
  | { kind: 'unverified'; reason: 'missing_mask' | 'registration' }
  | { kind: 'registered'; excluded: Uint8Array | null }

const hatchShadow = [27, 37, 51, 240]
const hatchLight = [255, 241, 154, 240]
const hatchTint = [255, 241, 154, 55]

export function mapApplicability({ domain }: Study): MapApplicability {
  const mask = domain.exclusion_mask
  if (!mask) return { kind: 'unverified', reason: 'missing_mask' }
  const { rows, columns, row_order } = domain.grid
  if (mask.registration.kind !== 'registered' || mask.excluded.length !== rows * columns) {
    return { kind: 'unverified', reason: 'registration' }
  }
  if (!mask.excluded.some(Boolean)) return { kind: 'registered', excluded: null }
  const excluded = new Uint8Array(rows * columns)
  for (let row = 0; row < rows; row++) {
    const source = row_order === 'north_to_south' ? row : rows - 1 - row
    for (let col = 0; col < columns; col++) {
      excluded[row * columns + col] = Number(mask.excluded[source * columns + col])
    }
  }
  return { kind: 'registered', excluded }
}

export function exclusionRaster(grid: MapGrid, excluded: Uint8Array): ColourRaster {
  const { columns, rows } = grid
  const scale = Math.max(1, Math.min(16, Math.floor(2048 / Math.max(columns, rows))))
  const { width, height } = rasterSize({ ...grid, columns: columns * scale, rows: rows * scale }, 2048)
  const pixels = new Uint8ClampedArray(width * height * 4)
  for (let y = 0; y < height; y++) {
    const row = Math.floor((y + 0.5) * rows / height)
    for (let x = 0; x < width; x++) {
      const col = Math.floor((x + 0.5) * columns / width)
      if (!excluded[row * columns + col]) continue
      const stripe = (x + y) % 12
      const offset = (y * width + x) * 4
      // A point marker can cover the centre of a small exclusion. Outline the
      // outer edge inside the mask when the texture has enough pixels per cell.
      const index = row * columns + col
      const edge = scale === 16 && (
        (x % scale === 0 && (col === 0 || !excluded[index - 1])) ||
        (x % scale === scale - 1 && (col + 1 === columns || !excluded[index + 1])) ||
        (y % scale === 0 && (row === 0 || !excluded[index - columns])) ||
        (y % scale === scale - 1 && (row + 1 === rows || !excluded[index + columns]))
      )
      if (edge) pixels.set(stripe < 6 ? hatchLight : hatchShadow, offset)
      else if (stripe === 0) pixels.set(hatchShadow, offset)
      else if (stripe <= 2) pixels.set(hatchLight, offset)
      // Keep subpixel hatch gaps distinguishable when the texture has few pixels per cell.
      else if (scale < 4) pixels.set(hatchTint, offset)
    }
  }
  return { width, height, pixels }
}
