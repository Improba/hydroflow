import { fieldCellStates, sampleState } from './grid.ts'
import type { FieldKind, MapGrid, Samples } from './grid.ts'

export interface ColourRaster {
  width: number
  height: number
  cover?: MapGrid['cover']
  pixels: Uint8ClampedArray<ArrayBuffer>
}

export const mapBackground = '#26323a'
export const basemapOpacity = 0.62

// Palette breaks are expressed in the displayed field's SI unit.
export const fieldBands = {
  depth: { breaks: [0.25, 1, 3], colours: ['#a7ecd2', '#56d5c7', '#258dba', '#2e60a9'] },
  velocity: {
    breaks: [-3, -1.5, -0.5, 0.5, 1.5, 3],
    colours: ['#ad4f4a', '#db8569', '#efb388', '#e7e5d4', '#99c4dd', '#5b9ac9', '#4266ab'],
  },
  scalar: { breaks: [0], colours: ['#c187b5', '#e7e5d4', '#67c8c0'] },
  speed: { breaks: [0.5, 1.5, 3], colours: ['#ead9fa', '#bc98e5', '#9062c6', '#673b9b'] },
  extent: { breaks: [], colours: ['#62d8ef'] },
}

/** Above this, a texture can fail to load. Grids with a longer side stay a little reduced at any zoom. */
export const maxDots = 8192

/** Cells along each side of a block, so that no block is thinner than a pixel of a map this wide and high. */
export function blockSize(grid: MapGrid, [width, height]: readonly [number, number], limit = maxDots) {
  const least = Math.max(grid.columns / Math.max(1, Math.min(width, limit)), grid.rows / Math.max(1, Math.min(height, limit)))
  let block = 1
  // 1, 2, 3, 4, 6, 8, 12…
  while (block < least) block = block === 1 ? 2 : block % 3 ? block * 1.5 : block * 4 / 3
  return block
}

/** Cut a grid in blocks of n × n cells, each cell in one block only. The cells left in the east and south join
 * the last block, which then fills two dots: the map draws the second over the cells left only. */
export function blocks(grid: MapGrid, n: number) {
  const [columns, rows] = [Math.ceil(grid.columns / n), Math.ceil(grid.rows / n)]
  const [lastColumn, lastRow] = [Math.max(1, Math.floor(grid.columns / n)) - 1, Math.max(1, Math.floor(grid.rows / n)) - 1]
  const first = (row: number, column: number) => Math.min(lastRow, row) * columns + Math.min(lastColumn, column)
  return {
    grid: { ...grid, columns, rows, cellWidth: grid.cellWidth * n, cellHeight: grid.cellHeight * n,
      cover: [grid.columns / n / columns, grid.rows / n / rows] as const },
    /** The value of each dot, from a value per block that visiting its cells builds. */
    dots<T extends Uint8Array | Uint32Array | Float64Array>(values: T, visit: (block: number, cell: number) => void) {
      for (let row = 0, cell = 0; row < grid.rows; row++) {
        for (let column = 0; column < grid.columns; column++) visit(first(Math.floor(row / n), Math.floor(column / n)), cell++)
      }
      return values.map((_, dot) => values[first(Math.floor(dot / columns), dot % columns)]!) as T
    },
    count: columns * rows,
  }
}

/** Mean of the known heights of each block. */
export function reduceGround(grid: MapGrid, ground: Samples | null, block: number) {
  if (!ground || block === 1) return { grid, ground }
  const { grid: reduced, dots, count } = blocks(grid, block)
  const [means, known] = [new Float64Array(count).fill(NaN), new Uint32Array(count)]
  return { grid: reduced, ground: dots(means, (dot, cell) => {
    const height = ground[cell]!
    if (Number.isFinite(height)) means[dot] = known[dot]!++ ? means[dot]! + (height - means[dot]!) / known[dot]! : height
  }) }
}

/** A block is excluded as soon as one of its cells is. */
export function reduceExclusions(grid: MapGrid, excluded: Uint8Array, block: number) {
  const { grid: reduced, dots, count } = blocks(grid, block)
  const any = new Uint8Array(count)
  return { grid: reduced, excluded: dots(any, (dot, cell) => { any[dot]! |= excluded[cell]! }) }
}

const weight = { dry: 1, missing: 2, unknown: 3, wet: 4 }

/** Each block shows one of its cells: a wet one if there is any, and the one whose value is furthest from zero. */
export function reduceField(grid: MapGrid, field: Samples | null, wetMask: Uint8Array | null, kind: FieldKind, cellStates: Uint8Array | null | undefined, block: number) {
  if (!field || block === 1) return { grid, field, wetMask, cellStates }
  const { grid: reduced, dots, count } = blocks(grid, block)
  const [chosen, weights] = [new Uint32Array(count), new Uint8Array(count)]
  const shown = dots(chosen, (dot, cell) => {
    const value = field[cell]
    const heavy = weight[sampleState(value, wetMask?.[cell], kind, cellStates?.[cell])]
    if (heavy < weights[dot]! || (heavy === weights[dot] && !(Math.abs(value!) > Math.abs(field[chosen[dot]!]!)))) return
    weights[dot] = heavy
    chosen[dot] = cell
  })
  const states = (all: Uint8Array) => Uint8Array.from(shown, cell => all[cell]!)
  return { grid: reduced, field: Float64Array.from(shown, cell => field[cell]!), wetMask: wetMask && states(wetMask), cellStates: cellStates && states(cellStates) }
}

export function rasterSize(grid: MapGrid, limit: number) {
  const ratio = Math.min(1, limit / Math.max(grid.rows, grid.columns))
  return { width: Math.max(1, Math.round(grid.columns * ratio)), height: Math.max(1, Math.round(grid.rows * ratio)) }
}

export function elevationRange(ground: Samples | null) {
  let min = Infinity
  let max = -Infinity
  if (ground) {
    for (const value of ground) {
      if (!Number.isFinite(value)) continue
      min = Math.min(min, value)
      max = Math.max(max, value)
    }
  }
  return min === Infinity ? null : { min, max }
}

function makeRaster(grid: MapGrid, limit: number, encode: (row: number, column: number, pixels: Uint8ClampedArray, offset: number) => void): ColourRaster {
  const { width, height } = rasterSize(grid, limit)
  const pixels = new Uint8ClampedArray(width * height * 4)
  for (let y = 0; y < height; y++) {
    const row = Math.floor((y + 0.5) * grid.rows / height)
    for (let x = 0; x < width; x++) {
      const column = Math.floor((x + 0.5) * grid.columns / width)
      encode(row, column, pixels, (y * width + x) * 4)
    }
  }
  return { width, height, pixels, cover: grid.cover }
}

function paintHatch(row: number, column: number, pixels: Uint8ClampedArray, offset: number) {
  pixels.set((row + column) % 4 < 2 ? [197, 149, 109, 255] : [100, 79, 74, 255], offset)
}

function contourSpacing(span: number): number | null {
  if (span < 1) return null
  const target = span / 10
  const order = Math.pow(10, Math.floor(Math.log10(target)))
  const step = [1, 2, 5, 10].find(candidate => candidate * order >= target) ?? 10
  return step * order
}

export function terrainRaster(grid: MapGrid, ground: Samples | null, range = elevationRange(ground), limit = maxDots) {
  if (!ground || !range) return null
  const heightSpan = Math.max(1, range.max - range.min)
  const contourInterval = contourSpacing(range.max - range.min)
  const { cellWidth, cellHeight, columns, rows } = grid
  const raster = makeRaster(grid, limit, (row, column, pixels, offset) => {
    const elevation = ground[row * columns + column] ?? NaN
    if (!Number.isFinite(elevation)) {
      paintHatch(row, column, pixels, offset)
      return
    }
    const left = Math.max(0, column - 1)
    const right = Math.min(columns - 1, column + 1)
    const above = Math.max(0, row - 1)
    const below = Math.min(rows - 1, row + 1)
    const west = ground[row * columns + left] ?? NaN
    const east = ground[row * columns + right] ?? NaN
    const north = ground[above * columns + column] ?? NaN
    const south = ground[below * columns + column] ?? NaN
    const dx = (east - west) / ((right - left) * cellWidth) || 0
    const dy = (north - south) / ((below - above) * cellHeight) || 0
    const normal = Math.hypot(dx, dy, 1)
    const light = Math.max(0, (0.50 * dx - 0.55 * dy + 0.67) / normal)
    const fill = Math.max(0, (-0.55 * dx + 0.20 * dy + 0.81) / normal)
    const altitude = (elevation - range.min) / heightSpan
    let tone = 104 * (0.78 * light + 0.22 * fill - 0.70)
    if (contourInterval) {
      const level = Math.round(elevation / contourInterval)
      const distance = Math.abs(elevation - level * contourInterval)
      const footprint = Math.abs(dx) * cellWidth + Math.abs(dy) * cellHeight
      if (footprint > 0) {
        const stroke = Math.min(0.65 * footprint, 0.18 * contourInterval)
        tone -= (level % 5 === 0 ? 34 : 24) * Math.max(0, 1 - distance / stroke)
      }
    }
    pixels[offset] = 101 + tone + 87 * altitude
    pixels[offset + 1] = 126 + tone + 49 * altitude
    pixels[offset + 2] = 110 + tone + 33 * altitude
    pixels[offset + 3] = 255
  })
  return { ...raster, contourInterval }
}

export function fieldRaster(
  grid: MapGrid, field: Samples | null, wetMask: Uint8Array | null, kind: FieldKind, limit = maxDots,
  cellStates?: Uint8Array | null,
) {
  if (!field || ((kind === 'velocity' || kind === 'speed') && !wetMask && !cellStates)) return null
  const { breaks, colours } = fieldBands[kind]
  const palette = colours.map(colour => {
    const rgb = Number.parseInt(colour.slice(1), 16)
    return [rgb >> 16, (rgb >> 8) & 255, rgb & 255, 242]
  })
  return makeRaster(grid, limit, (row, column, pixels, offset) => {
    const index = row * grid.columns + column
    const value = field[index]
    const cellState = cellStates ? cellStates[index] ?? fieldCellStates.missing : undefined
    const state = sampleState(value, wetMask?.[index], kind, cellState)
    if (state === 'missing') paintHatch(row, column, pixels, offset)
    if (state === 'unknown') pixels.set([150, 142, 163, 255], offset)
    if (state === 'wet') {
      const bound = kind === 'scalar' ? Math.sign(value!) + 1 : breaks.findIndex(limit => value! < limit)
      pixels.set(palette[bound < 0 ? palette.length - 1 : bound]!, offset)
    }
  })
}

export function rasterCanvas(raster: ColourRaster | null) {
  if (!raster) return null
  const canvas = document.createElement('canvas')
  canvas.width = raster.width
  canvas.height = raster.height
  canvas.getContext('2d')?.putImageData(new ImageData(raster.pixels, raster.width, raster.height), 0, 0)
  return canvas
}

/** Draw a raster over a map, without what lies past its real extent. */
export function drawRaster(context: CanvasRenderingContext2D, canvas: HTMLCanvasElement | null, raster: ColourRaster | null, place: readonly [number, number, number, number]) {
  const [x, y] = raster?.cover ?? [1, 1]
  if (canvas) context.drawImage(canvas, 0, 0, canvas.width * x, canvas.height * y, ...place)
}
