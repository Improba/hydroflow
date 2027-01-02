import { currentLanguage, format, t } from '../lang/index.ts'
import type { Study } from './api.ts'

type Gridded = Pick<Study, 'domain'>

export function mapGrid(study: Gridded) {
  const { grid, projected_crs } = study.domain
  const { columns, rows, cell_width_m: cellWidth, cell_height_m: cellHeight } = grid
  const centre = grid.pixel_registration === 'cell_centre'
  const west = grid.origin_easting_m - (centre ? cellWidth / 2 : 0)
  const south = grid.origin_corner === 'north_west'
    ? grid.origin_northing_m + (centre ? cellHeight / 2 : 0) - rows * cellHeight
    : grid.origin_northing_m - (centre ? cellHeight / 2 : 0)
  return { columns, rows, west, south, cellWidth, cellHeight, crs: `EPSG:${projected_crs.epsg}` }
}

export function northFirst(study: Gridded, values: readonly number[] | Float64Array) {
  const { rows, columns, row_order: order } = study.domain.grid
  if (order === 'north_to_south' && values instanceof Float64Array) return values
  const ordered = new Float64Array(rows * columns)
  for (let row = 0; row < rows; row++) {
    const source = order === 'north_to_south' ? row : rows - row - 1
    ordered.set(values.slice(source * columns, (source + 1) * columns), row * columns)
  }
  return ordered
}

/** What a value read in a divided cell rests on. The water level of a profile has its own rule. */
export function dividedNote(study: Study) {
  return study.domain.refinement ? t().common.divided : null
}

export function terrainValues(study: Gridded) {
  const { terrain, grid } = study.domain
  return terrain.kind === 'grid'
    ? northFirst(study, terrain.elevation_m)
    : new Float64Array(grid.rows * grid.columns).fill(terrain.elevation_m)
}

export function range(values: Float64Array) {
  let min = Infinity
  let max = -Infinity
  for (const value of values) {
    if (Number.isFinite(value)) {
      min = Math.min(min, value)
      max = Math.max(max, value)
    }
  }
  return Number.isFinite(min) ? [min, max] as const : null
}

export function number(value: number) {
  const magnitude = Math.abs(value)
  return format(value, magnitude > 0 && magnitude < 0.001
    ? { maximumSignificantDigits: 6, notation: 'scientific' } : { maximumSignificantDigits: 9 })
}

/** The only reading of a number that a person types: one decimal point, and spaces between thousands. French also takes
 * a decimal comma. English refuses every comma, as 1,234 would be a guess. NaN for any other text. */
export function readDecimal(text: string) {
  const shape = /^[+-]?(?:(?:\d+|\d{1,3}(?:[ \u00a0\u202f]\d{3})+)(?:[.,]\d*)?|[.,]\d+)(?:e[+-]?\d+)?$/iu
  const unclear = currentLanguage() === 'en' && text.includes(',')
  return !unclear && shape.test(text.trim()) ? Number(text.replace(/\s/gu, '').replace(',', '.')) : NaN
}
