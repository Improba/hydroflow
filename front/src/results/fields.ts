import { message } from '../lang/index.ts'
import { fieldCellStates } from '../map/grid.ts'
import { request } from '../studio/api.ts'
import type { Manifest, Study } from '../studio/api.ts'
import type { Quality } from './types.ts'

export { fieldCellStates as peakCellStates }
export type PeakField = 'depth' | 'speed'
type StudyGrid = Study['domain']['grid']

export type PeakMetadata = {
  run_id: string
  field: PeakField
  unit: 'm' | 'm/s'
  grid: StudyGrid
  quality: Quality
  state: Manifest['state']
  frame_count: number
  expected_frame_count: number
  sampled_frame_count: number
  first_elapsed_s: number | null
  last_elapsed_s: number | null
  period_s: number
  dry_depth_m: number | null
}

export type PeakFieldData = {
  metadata: PeakMetadata
  /** Values and states in north-first map order, regardless of the archive grid order. */
  values: Float64Array
  states: Uint8Array
}

const qualities = new Set<unknown>(['pending', 'complete', 'partial', 'failed', 'unconverged'] satisfies Quality[])
const runStates = new Set<unknown>(['queued', 'running', 'completed', 'failed', 'cancelled', 'interrupted'] satisfies Manifest['state'][])

function finiteNonnegative(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value) && value >= 0
}

function count(value: unknown): value is number {
  return finiteNonnegative(value) && Number.isSafeInteger(value)
}

function record(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function validMetadata(metadata: unknown, runId: string, field: PeakField, grid: StudyGrid): metadata is PeakMetadata {
  if (!record(metadata) || metadata.run_id !== runId || metadata.field !== field ||
      metadata.unit !== (field === 'depth' ? 'm' : 'm/s') || !qualities.has(metadata.quality) || !runStates.has(metadata.state)) return false
  const { grid: storedGrid, frame_count: frames, expected_frame_count: expected, sampled_frame_count: sampled,
    first_elapsed_s: first, last_elapsed_s: last, period_s: period, dry_depth_m: threshold } = metadata
  if (!record(storedGrid) || !Object.entries(grid).every(([key, value]) => storedGrid[key] === value)) return false
  if (!count(frames) || !count(expected) || expected === 0 || !count(sampled) || sampled > frames || frames > expected ||
      !count(period) || period === 0 || (threshold !== null && !finiteNonnegative(threshold))) return false
  return sampled === 0 ? first === null && last === null
    : count(first) && count(last) && last - first === period * (sampled - 1)
}

export function readPeak(bytes: ArrayBuffer, runId: string, field: PeakField, grid: StudyGrid): PeakFieldData {
  if (bytes.byteLength < 4) throw new Error(message(texts => texts.results.peakMap.length))
  const data = new DataView(bytes)
  const metadataLength = data.getUint32(0, true)
  const samplesOffset = 4 + metadataLength
  if (samplesOffset > bytes.byteLength) throw new Error(message(texts => texts.results.peakMap.truncated))
  let metadata: unknown
  try {
    metadata = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(bytes, 4, metadataLength)))
  } catch {
    throw new Error(message(texts => texts.results.peakMap.unreadable))
  }
  if (!validMetadata(metadata, runId, field, grid)) throw new Error(message(texts => texts.results.peakMap.mismatch))

  const { columns, rows, row_order: order } = grid
  const cells = columns * rows
  const statesOffset = samplesOffset + cells * 8
  if (!count(cells) || cells === 0 || bytes.byteLength !== statesOffset + cells) {
    throw new Error(message(texts => texts.results.peakMap.size))
  }
  const values = new Float64Array(cells)
  const states = new Uint8Array(cells)
  for (let row = 0; row < rows; row++) {
    const storedRow = order === 'north_to_south' ? row : rows - row - 1
    for (let column = 0; column < columns; column++) {
      const source = storedRow * columns + column
      const target = row * columns + column
      const state = data.getUint8(statesOffset + source)
      if (state > fieldCellStates.unknown) throw new Error(message(texts => texts.results.peakMap.state))
      const value = state === fieldCellStates.missing ? NaN : data.getFloat64(samplesOffset + source * 8, true)
      if (state !== fieldCellStates.missing && !finiteNonnegative(value)) throw new Error(message(texts => texts.results.peakMap.value))
      states[target] = state
      values[target] = value
    }
  }
  return { metadata, values, states }
}

export async function loadPeak(runId: string, field: PeakField, grid: StudyGrid, signal?: AbortSignal) {
  const response = await request(`/api/v1/studio/runs/${encodeURIComponent(runId)}/peaks/${field}`, signal)
  return readPeak(await response.arrayBuffer(), runId, field, grid)
}

export function speedValues(east: Float64Array, north: Float64Array) {
  if (east.length !== north.length) throw new Error(message(texts => texts.results.peakMap.velocity))
  return Float64Array.from(east, (value, index) => {
    const speed = Math.hypot(value, north[index]!)
    return Number.isFinite(speed) ? speed : NaN
  })
}

function depthState(depth: number, dryDepth: number) {
  if (!finiteNonnegative(depth)) return fieldCellStates.missing
  return depth > dryDepth ? fieldCellStates.wet : fieldCellStates.dry
}

export function depthStates(depths: Float64Array, dryDepth: number) {
  return Uint8Array.from(depths, depth => depthState(depth, dryDepth))
}

export function extentValues(depths: Float64Array, dryDepth: number) {
  return Float64Array.from(depths, depth => {
    const state = depthState(depth, dryDepth)
    return state === fieldCellStates.missing ? NaN : Number(state === fieldCellStates.wet)
  })
}
