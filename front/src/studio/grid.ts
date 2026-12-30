import type { FieldName, Study } from './api.ts'

export const fieldLabels = {
  depth: 'Water depth',
  velocity_east: 'Eastward velocity',
  velocity_north: 'Northward velocity',
  dummy_signal: 'Synthetic signal',
  dummy_east_component: 'Synthetic east component',
  dummy_north_component: 'Synthetic north component',
} satisfies Record<FieldName, string>

export function mapGrid(study: Study) {
  const { grid, projected_crs } = study.domain
  const { columns, rows, cell_width_m: cellWidth, cell_height_m: cellHeight } = grid
  const centre = grid.pixel_registration === 'cell_centre'
  const west = grid.origin_easting_m - (centre ? cellWidth / 2 : 0)
  const south = grid.origin_corner === 'north_west'
    ? grid.origin_northing_m + (centre ? cellHeight / 2 : 0) - rows * cellHeight
    : grid.origin_northing_m - (centre ? cellHeight / 2 : 0)
  return { columns, rows, west, south, cellWidth, cellHeight, crs: `EPSG:${projected_crs.epsg}` }
}

export function northFirst(study: Study, values: readonly number[] | Float64Array) {
  const { rows, columns, row_order: order } = study.domain.grid
  if (order === 'north_to_south' && values instanceof Float64Array) return values
  const ordered = new Float64Array(rows * columns)
  for (let row = 0; row < rows; row++) {
    const source = order === 'north_to_south' ? row : rows - row - 1
    ordered.set(values.slice(source * columns, (source + 1) * columns), row * columns)
  }
  return ordered
}

export function terrainValues(study: Study) {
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

const decimal = new Intl.NumberFormat('en-GB', { maximumSignificantDigits: 9 })
const scientific = new Intl.NumberFormat('en-GB', { maximumSignificantDigits: 6, notation: 'scientific' })
export function number(value: number) {
  const magnitude = Math.abs(value)
  return (magnitude > 0 && magnitude < 0.001 ? scientific : decimal).format(value)
}
