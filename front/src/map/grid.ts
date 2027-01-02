export interface MapGrid {
  columns: number
  rows: number
  west: number
  south: number
  cellWidth: number
  cellHeight: number
  crs: string | null
  /** Of a reduced grid, the part of its width and height that lies in the real one. */
  cover?: readonly [number, number]
}

export interface MapCell {
  row: number
  column: number
  index: number
  x: number
  y: number
}

export type MapMode = 'plan' | 'relief'
export type FieldKind = 'depth' | 'velocity' | 'scalar' | 'speed' | 'extent'
export type Samples = Float32Array | Float64Array

export const maxZoom = 24
export const fieldCellStates = { missing: 0, dry: 1, wet: 2, unknown: 3 } as const

export function gridSize(grid: MapGrid) {
  return { width: grid.columns * grid.cellWidth, height: grid.rows * grid.cellHeight }
}

export function cellCentre(grid: MapGrid, row: number, column: number): MapCell | null {
  if (!Number.isInteger(row) || !Number.isInteger(column) ||
      row < 0 || column < 0 || row >= grid.rows || column >= grid.columns) return null
  return {
    row, column, index: row * grid.columns + column,
    x: grid.west + (column + 0.5) * grid.cellWidth,
    y: grid.south + (grid.rows - row - 0.5) * grid.cellHeight,
  }
}

/** Local coordinates are relative to the southwest grid corner, in metres. */
export function cellAtLocalPoint(grid: MapGrid, x: number, y: number): MapCell | null {
  const { width, height } = gridSize(grid)
  // The study origin is northwest. Outer north and west edges belong to the grid.
  if (!(x >= 0 && x < width && y > 0 && y <= height)) return null
  const column = Math.min(grid.columns - 1, Math.floor(x / grid.cellWidth))
  const row = Math.min(grid.rows - 1, Math.floor((height - y) / grid.cellHeight))
  return cellCentre(grid, row, column)
}

/** As above, and a click just past the edge takes the nearest cell. */
export function cellNearLocalPoint(grid: MapGrid, x: number, y: number) {
  const { width, height } = gridSize(grid)
  const margin = 0.04 * Math.max(width, height)
  if (x < -margin || y < -margin || x > width + margin || y > height + margin) return null
  const [dx, dy] = [grid.cellWidth / 2, grid.cellHeight / 2]
  return cellAtLocalPoint(grid, Math.max(dx, Math.min(width - dx, x)), Math.max(dy, Math.min(height - dy, y)))
}

export function sampleState(value: number | undefined, wet: number | undefined, kind: FieldKind, state?: number) {
  if (value === undefined || !Number.isFinite(value) || ((kind === 'depth' || kind === 'speed') && value < 0)) return 'missing'
  if (kind === 'extent' && value !== 0 && value !== 1) return 'missing'
  if (state !== undefined) {
    if (state === fieldCellStates.dry) return 'dry'
    if (state === fieldCellStates.wet) return 'wet'
    if (state === fieldCellStates.unknown) return 'unknown'
    return 'missing'
  }
  if ((kind === 'velocity' || kind === 'speed') && wet === undefined) return 'unknown'
  if (wet === 0 || (wet === undefined && (kind === 'depth' || kind === 'extent') && value === 0)) return 'dry'
  return 'wet'
}

const direction: Readonly<Record<string, readonly [number, number]>> = {
  ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0],
}

export function keyboardCell(grid: MapGrid, previous: MapCell | null, key: string) {
  const step = direction[key]
  if (!step) return null
  if (!previous) return cellCentre(grid, Math.floor(grid.rows / 2), Math.floor(grid.columns / 2))
  const row = Math.max(0, Math.min(grid.rows - 1, previous.row + step[0]))
  const column = Math.max(0, Math.min(grid.columns - 1, previous.column + step[1]))
  return cellCentre(grid, row, column)
}
