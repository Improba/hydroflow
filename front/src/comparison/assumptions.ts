import { cellCentre } from '../map/grid.ts'
import type { Study } from '../studio/api.ts'
import { mapGrid, number } from '../studio/grid.ts'
import { sameValue } from './model.ts'

const settings: Record<string, { label: string; unit?: string; cell?: boolean }> = {
  'model': { label: 'Physical model' },
  'conditions.duration_s': { label: 'Simulated duration', unit: 's' },
  'conditions.start_time_utc': { label: 'Start time (UTC)' },
  'conditions.boundaries': { label: 'Boundary conditions' },
  'conditions.initial.depth_m': { label: 'Initial water depth', unit: 'm', cell: true },
  'conditions.initial.qx_m2_s': { label: 'Initial eastward discharge per unit width', unit: 'm²/s', cell: true },
  'conditions.initial.qy_m2_s': { label: 'Initial northward discharge per unit width', unit: 'm²/s', cell: true },
  'domain.probes': { label: 'Probes' },
  'domain.sections': { label: 'Sections' },
  'domain.structures': { label: 'Hydraulic structures' },
  'domain.refinement': { label: 'Fine zones' },
  'domain.projected_crs.epsg': { label: 'Projected CRS (EPSG)' },
  'domain.terrain.elevation_m': { label: 'Terrain elevation', unit: 'm', cell: true },
  'domain.terrain_metadata.bed': { label: 'Bed assumption' },
  'domain.exclusion_mask': { label: 'Exclusion mask' },
  'domain.exclusion_mask.excluded': { label: 'Excluded cells', cell: true },
  'numerics.manning.default.n': { label: 'Manning roughness', unit: 's/m⅓' },
  'numerics.manning.default.source': { label: 'Manning roughness source' },
  'numerics.manning.zone_ids': { label: 'Manning roughness zone IDs', cell: true },
  'numerics.manning.zones': { label: 'Manning roughness zones' },
  'numerics.dry_depth': { label: 'Dry depth threshold', unit: 'm' },
  'numerics.cfl': { label: 'Courant number' },
  'numerics.scheme': { label: 'Numerical scheme' },
  'numerics.gravity': { label: 'Gravity', unit: 'm/s²' },
  'numerics.max_runtime_ms': { label: 'Maximum run time', unit: 'ms' },
  'numerics.threads': { label: 'Worker threads' },
  'outputs.every_steps': { label: 'Output interval' },
  'outputs.fields': { label: 'Saved fields' },
  'outputs.hazard.depth_thresholds_m': { label: 'Hazard depth thresholds', unit: 'm' },
}

const signals: Record<string, { label: string; unit: string }> = {
  inflow_m2_s: { label: 'Incoming flow per unit width', unit: 'm²/s' },
  stage_m: { label: 'Prescribed water level', unit: 'm' },
  depth_m: { label: 'Prescribed water depth', unit: 'm' },
  tangent_m_s: { label: 'Tangential velocity', unit: 'm/s' },
  bed_offset_m: { label: 'Periodic bed offset', unit: 'm' },
}

type Setting = { path: string; label: string; unit?: string; sideUnits?: readonly [string, string]; cell?: boolean }
export type ListChange = Setting & { kind: 'list'; left: unknown; right: unknown; indices: number[] }
export type Change = ListChange | (Setting & { kind: 'value' | 'mask'; left: unknown; right: unknown })

export function record(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === 'object' && !Array.isArray(value) ? value as Record<string, unknown> : null
}

export function humanName(key: string) {
  const name = key.replaceAll('_', ' ')
  return name.charAt(0).toUpperCase() + name.slice(1)
}

function setting(path: string, context: string): Setting {
  if (settings[path]) return { path, ...settings[path] }
  const parts = path.split('.')
  const last = parts.at(-1)!
  const signalKey = parts.find(key => Object.hasOwn(signals, key))
  const signal = signalKey && signals[signalKey]
  if (signal && context) {
    const suffix = { samples: ' · Saved input samples', interpolation: ' · Interpolation' }[last] ?? ''
    return { path, label: `${context} · ${signal.label}${suffix}`, unit: last === 'interpolation' ? undefined : signal.unit }
  }
  const near = parts.slice(0, -1).map(humanName).join(' · ')
  return { path, label: `${context || near} · ${humanName(last)}` }
}

export function listIndices(left: readonly unknown[], right: readonly unknown[]) {
  const indices: number[] = []
  for (let i = 0, end = Math.max(left.length, right.length); i < end; i++) {
    if (!sameValue(left[i], right[i])) indices.push(i)
  }
  return indices
}

type Boundary = Study['conditions']['boundaries'][number]
const boundaryKey = ({ edge, start_index, end_index_exclusive }: Boundary) =>
  `${edge}.${start_index}.${end_index_exclusive}`

function boundaryLabel({ edge, start_index, end_index_exclusive }: Boundary) {
  const first = start_index + 1
  const cells = first === end_index_exclusive ? `cell ${first}` : `cells ${first}–${end_index_exclusive}`
  return `${humanName(edge)} boundary (${cells})`
}

function compareValue(changes: Change[], left: unknown, right: unknown, path = '', context = '') {
  if (left === right) return
  const a = record(left)
  const b = record(right)
  if (path === 'conditions.boundaries') {
    const original = new Map((left as Boundary[]).map(item => [boundaryKey(item), item]))
    const variant = new Map((right as Boundary[]).map(item => [boundaryKey(item), item]))
    for (const key of new Set([...original.keys(), ...variant.keys()])) {
      const first = original.get(key)
      const second = variant.get(key)
      const label = boundaryLabel((first ?? second)!)
      compareValue(changes, first?.condition, second?.condition, `${path}.${key}.condition`, label)
    }
    return
  }
  const descriptor = setting(path, context)
  if (path === 'domain.exclusion_mask' && (!a || !b)) {
    changes.push({ ...descriptor, kind: 'mask', left, right })
    compareValue(changes, a?.excluded, b?.excluded, `${path}.excluded`)
    return
  }
  if (Array.isArray(left) || Array.isArray(right)) {
    const indices = listIndices(Array.isArray(left) ? left : [], Array.isArray(right) ? right : [])
    if (indices.length || !Array.isArray(left) || !Array.isArray(right)) {
      changes.push({ ...descriptor, kind: 'list', indices, left, right })
    }
    return
  }
  if ((a && b) || (a && right === undefined) || (b && left === undefined)) {
    for (const key of new Set([...Object.keys(a ?? {}), ...Object.keys(b ?? {})])) {
      if (!path && (key === 'name' || key === 'schema_version')) continue
      compareValue(changes, a?.[key], b?.[key], path ? `${path}.${key}` : key, context)
    }
    return
  }
  changes.push({ ...descriptor, kind: 'value', left, right })
}

export function differingAssumptions(left: Study, right: Study) {
  const changes: Change[] = []
  compareValue(changes, left, right)
  const path = 'outputs.every_steps'
  const interval = changes.find(change => change.path === path)
  const unitA = left.model === 'swe_2d' ? 's' : 'steps'
  const unitB = right.model === 'swe_2d' ? 's' : 'steps'
  if (unitA !== unitB) {
    const sideUnits = [unitA, unitB] as const
    if (interval) interval.sideUnits = sideUnits
    else changes.push({
      ...setting(path, ''), sideUnits, kind: 'value', left: left.outputs.every_steps, right: right.outputs.every_steps,
    })
  } else if (interval) interval.unit = unitA
  return changes
}

export function entryAt(value: unknown, index: number): unknown {
  return Array.isArray(value) ? value[index] : undefined
}

export function previewIndices({ indices, left, right, cell }: ListChange) {
  if (!cell) return indices.slice(0, 2)
  const sign = (index: number) => {
    const a = entryAt(left, index)
    const b = entryAt(right, index)
    return typeof a === 'number' && typeof b === 'number' ? Math.sign(b - a) : 0
  }
  const first = indices[0]!
  const other = indices.find(index => sign(index) === -sign(first) && index !== first) ?? indices[1]!
  return [first, other]
}

export function coordinates(study: Study, index: number) {
  const grid = mapGrid(study)
  const storedRow = Math.floor(index / grid.columns)
  const column = index % grid.columns
  const row = study.domain.grid.row_order === 'north_to_south' ? storedRow : grid.rows - storedRow - 1
  const cell = cellCentre(grid, row, column)
  return cell ? {
    label: `Row ${row + 1}, column ${column + 1}`,
    centre: `E ${number(cell.x)} m · N ${number(cell.y)} m`,
  } : null
}
