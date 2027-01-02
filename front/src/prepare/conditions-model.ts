import type { components } from '../generated/openapi.ts'
import type { Study } from '../studio/api.ts'
import { mapGrid } from '../studio/grid.ts'

export type Edge = components['schemas']['InputEdge']
export type Segment = components['schemas']['InputBoundarySegment']
export type BoundaryCondition = Segment['condition']
export type Signal = components['schemas']['InputSignal']
export type Interpolation = components['schemas']['InputInterpolation']
export type InitialWater = components['schemas']['InputInitialWater']
export type Manning = components['schemas']['InputManning']
export type Roughness = components['schemas']['InputRoughness']
export type RoughnessDraft = { n: string; source: string }
export type ManningDraft = {
  mode: 'off' | 'uniform' | 'zoned'
  base?: RoughnessDraft
  zones?: RoughnessDraft[]
  grid?: string
}
export type WaterField = keyof InitialWater
export type WaterDraft = Partial<Record<WaterField, { mode: 'uniform' | 'grid'; text: string }>>
export const initialFields = {
  depth_m: { id: 'depth', label: 'Initial depth', unit: 'm', rest: 'Zero depth starts the grid dry.' },
  qx_m2_s: { id: 'east-discharge', label: 'Initial eastward discharge', unit: 'm²/s', rest: 'Zero eastward discharge starts the water at rest in this direction.' },
  qy_m2_s: { id: 'north-discharge', label: 'Initial northward discharge', unit: 'm²/s', rest: 'Zero northward discharge starts the water at rest in this direction.' },
} as const
const waterFields: WaterField[] = ['depth_m', 'qx_m2_s', 'qy_m2_s']

export function updateInitialWater(study: Study, draft: WaterDraft): Study {
  const { rows, columns } = study.domain.grid
  const initial = {} as InitialWater
  for (const field of waterFields) {
    const previous = study.conditions.initial?.[field]
    const edited = draft[field]
    const label = initialFields[field].label
    const valid = (value: number) => field !== 'depth_m' || value >= 0
    if (!edited) {
      initial[field] = previous ?? Array<number>(rows * columns).fill(0)
    } else if (edited.mode === 'uniform') {
      const value = readNumber(edited.text, label)
      if (!valid(value)) throw new Error(`${label} must be nonnegative.`)
      initial[field] = Array<number>(rows * columns).fill(value)
    } else {
      initial[field] = readGrid(edited.text, rows, columns, label, valid, 'must be nonnegative.')
    }
  }
  return { ...study, conditions: { ...study.conditions, initial } }
}

export function roughnessDraft(roughness?: Roughness): RoughnessDraft {
  return { n: String(roughness?.n ?? ''), source: roughness?.source ?? '' }
}

function readRoughness(draft: RoughnessDraft, label: string): Roughness {
  const n = readNumber(draft.n, `${label} Manning n`)
  if (n < 0) throw new Error(`${label} Manning n must be nonnegative.`)
  if (!draft.source.trim()) throw new Error(`${label} roughness needs a citation or documented assumption.`)
  return { n, source: draft.source }
}

export function updateManning(study: Study, draft: ManningDraft): Study {
  if (!('dry_depth' in study.numerics)) throw new Error('Manning friction requires the hydraulic model.')
  const { manning: previous, ...numerics } = study.numerics
  if (draft.mode === 'off') return { ...study, numerics }
  const base = draft.base ? readRoughness(draft.base, 'Base') : previous?.default ?? readRoughness(roughnessDraft(), 'Base')
  let zones: Roughness[] = []
  let zone_ids: number[] = []
  if (draft.mode === 'zoned') {
    zones = draft.zones?.map((zone, index) => {
      const old = previous?.zones[index]
      return old && zone.n === String(old.n) && zone.source === old.source ? old : readRoughness(zone, `Zone ${index + 1}`)
    }) ?? previous?.zones ?? []
    const { rows, columns } = study.domain.grid
    const valid = (value: number) => Number.isInteger(value) && value >= 0 && value <= zones.length
    zone_ids = draft.grid === undefined ? previous?.zone_ids ?? []
      : readGrid(draft.grid, rows, columns, 'Zone ID grid', valid, `must be a whole number from 0 to ${zones.length}.`)
    if (zone_ids.length !== rows * columns || zone_ids.some(id => !valid(id))) {
      throw new Error(`Provide a complete zone ID grid with IDs from 0 to ${zones.length}.`)
    }
  }
  return { ...study, numerics: { ...numerics, manning: { default: base, zones, zone_ids } } }
}

export const edges: Edge[] = ['north', 'east', 'south', 'west']
export const edgeNames = { north: 'North', east: 'East', south: 'South', west: 'West' } as const
export const oppositeEdge = { north: 'south', east: 'west', south: 'north', west: 'east' } as const
export const boundaryTypes = {
  wall: 'Mirror wall',
  outflow: 'Free outflow',
  level: 'Prescribed level',
  discharge: 'Prescribed inflow',
  supercritical_inflow: 'Supercritical inflow',
  periodic: 'Periodic',
  river_inflow: 'River inflow',
  river_level: 'River level',
  normal_depth: 'Normal-depth outlet',
  open: 'Open',
} as const
export type BoundaryType = keyof typeof boundaryTypes
export const segmentedHydraulicTypes: readonly BoundaryType[] = ['wall', 'outflow', 'level', 'discharge', 'river_inflow', 'river_level', 'normal_depth']

export function hydraulicSegmentSpan(study: Study, segment: Segment) {
  const { west, south, rows, cellWidth, cellHeight } = mapGrid(study)
  const { edge, start_index: start, end_index_exclusive: end } = segment
  const vertical = edge === 'east' || edge === 'west'
  const spacing = vertical ? cellHeight : cellWidth
  const origin = vertical ? south + rows * cellHeight : west
  const direction = vertical ? -1 : 1
  const axis = vertical ? 'Northing' : 'Easting'
  const indices = vertical ? 'Rows increase from north to south.' : 'Columns increase from west to east.'
  const noun = vertical ? 'Row' : 'Column'
  const cells = start + 1 === end ? `${noun} ${end}` : `${noun}s ${start + 1} to ${end}`
  return {
    axis, indices, cells,
    start_m: origin + direction * start * spacing,
    end_m: origin + direction * end * spacing,
    length_m: (end - start) * spacing,
  }
}

export function boundaryType(condition: BoundaryCondition): BoundaryType {
  if (condition.kind !== 'hydraulic') return condition.kind
  const { value } = condition
  return typeof value === 'string' ? value : Object.keys(value)[0] as BoundaryType
}

function completeSegment(study: Study, edge: Edge, condition: BoundaryCondition): Segment {
  const { rows, columns } = study.domain.grid
  return { edge, start_index: 0, end_index_exclusive: edge === 'north' || edge === 'south' ? columns : rows, condition }
}

export function updateBoundary(study: Study, edge: Edge, segment: Segment | undefined, condition: BoundaryCondition): Study {
  if (study.model === 'swe_2d' &&
    study.conditions.boundaries.filter(existing => existing.edge === edge).length > 1 &&
    (!segment || !segmentedHydraulicTypes.includes(boundaryType(condition)) ||
      !segmentedHydraulicTypes.includes(boundaryType(segment.condition)))) {
    throw new Error('On a segmented hydraulic edge, this editor changes every condition except supercritical inflows and periodic ones.')
  }
  const boundaries = study.conditions.boundaries.map(existing => existing === segment ? { ...existing, condition } : existing)
  if (!segment) boundaries.push(completeSegment(study, edge, condition))
  const opposite = oppositeEdge[edge]
  let pairedCondition: BoundaryCondition | undefined
  if (condition.kind === 'hydraulic' && typeof condition.value === 'object' && 'periodic' in condition.value) {
    pairedCondition = { kind: 'hydraulic', value: { periodic: { bed_offset_m: -condition.value.periodic.bed_offset_m || 0 } } }
  } else if (segment && boundaryType(segment.condition) === 'periodic') {
    pairedCondition = { kind: 'wall' }
  }
  if (pairedCondition) {
    const pairedSegment = boundaries.find(item => item.edge === opposite)
    if (pairedSegment) boundaries[boundaries.indexOf(pairedSegment)] = { ...pairedSegment, condition: pairedCondition }
    else boundaries.push(completeSegment(study, opposite, pairedCondition))
  }
  return { ...study, conditions: { ...study.conditions, boundaries } }
}

const decimal = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/

export function readNumber(text: string, label: string) {
  const source = text.trim()
  const value = Number(source)
  if (!decimal.test(source) || !Number.isFinite(value)) throw new Error(`${label} must be a finite number.`)
  return value
}

export function formatGrid(values: number[], columns: number) {
  const rows = []
  for (let index = 0; index < values.length; index += columns) {
    rows.push(values.slice(index, index + columns).join(', '))
  }
  return rows.join('\n')
}

export function readGrid(source: string, rows: number, columns: number, label: string, valid: (value: number) => boolean, rule: string) {
  const lines = source.trim().split(/\r?\n/)
  if (lines.length !== rows) throw new Error(`${label} needs ${rows} rows. Found ${lines.length}.`)
  return lines.flatMap((line, rowIndex) => {
    const values = line.trim().split(line.includes(',') ? /\s*,\s*/ : /\s+/)
    if (values.length !== columns) throw new Error(`${label} row ${rowIndex + 1} needs ${columns} values. Found ${values.length}.`)
    return values.map((value, columnIndex) => {
      const location = `${label}, row ${rowIndex + 1}, column ${columnIndex + 1}`
      const number = readNumber(value, location)
      if (!valid(number)) throw new Error(`${location} ${rule}`)
      return number
    })
  })
}

export type SignalDraft = {
  mode: 'constant' | 'series'
  constant: string
  interpolation: Interpolation
  samples: string
}

export function signalDraft(signal?: Signal): SignalDraft {
  if (signal && 'series' in signal) {
    return {
      mode: 'series',
      constant: String(signal.series.samples[0]?.value ?? ''),
      interpolation: signal.series.interpolation,
      samples: signal.series.samples.map(({ time_s, value }) => `${time_s}, ${value}`).join('\n'),
    }
  }
  return { mode: 'constant', constant: String(signal?.constant ?? ''), interpolation: 'linear', samples: '' }
}

export function readSignal(draft: SignalDraft, label: string, greaterThan?: number, advice = ''): Signal {
  const readValue = (source: string, location: string) => {
    const value = readNumber(source, location)
    if (greaterThan !== undefined && value <= greaterThan) {
      throw new Error(`${location} must be greater than ${greaterThan}.${advice}`)
    }
    return value
  }
  if (draft.mode === 'constant') return { constant: readValue(draft.constant, label) }
  const lines = draft.samples.trim().split(/\r?\n/)
  if (lines[0]?.trim().toLowerCase().replace(/\s/g, '') === 'time_s,value') lines.shift()
  if (lines.length === 0 || !lines[0]?.trim()) throw new Error(`${label} needs at least one sample, starting at time 0 s.`)
  let previous = 0
  const samples = lines.map((line, index) => {
    const location = `${label}, sample ${index + 1}`
    const columns = line.trim().split(/\s*,\s*|\t+/)
    const [time, value] = columns
    if (columns.length !== 2 || time === undefined || value === undefined) {
      throw new Error(`${location} needs a time and a value separated by a comma or tab.`)
    }
    const time_s = readNumber(time, `${location} time`)
    if (index === 0 && time_s !== 0) throw new Error(`${label} must start at time 0 s.`)
    if (index > 0 && time_s <= previous) throw new Error(`${location} time must be greater than ${previous} s.`)
    previous = time_s
    return { time_s, value: readValue(value, `${location} value`) }
  })
  return { series: { interpolation: draft.interpolation, samples } }
}

export type BoundaryDraft = {
  type: BoundaryType
  stage?: SignalDraft
  depth?: SignalDraft
  inflow?: SignalDraft
  tangent?: SignalDraft
  offset?: string
  river?: SignalDraft
  riverStage?: SignalDraft
  /** Slopes before an inlet and after an outlet. One never stands for the other. */
  inletSlope?: string
  outletSlope?: string
}

export function boundarySignals(condition?: BoundaryCondition) {
  const value = condition?.kind === 'hydraulic' && typeof condition.value === 'object' ? condition.value : undefined
  const level = value && 'level' in value ? value.level : undefined
  const discharge = value && 'discharge' in value ? value.discharge : undefined
  const supercritical = value && 'supercritical_inflow' in value ? value.supercritical_inflow : undefined
  return {
    stage: level?.stage_m,
    depth: supercritical?.depth_m,
    inflow: discharge?.inflow_m2_s ?? supercritical?.inflow_m2_s,
    tangent: level?.tangent_m_s ?? discharge?.tangent_m_s ?? supercritical?.tangent_m_s,
    offset: value && 'periodic' in value ? value.periodic.bed_offset_m : undefined,
    river: value && 'river_inflow' in value ? value.river_inflow.discharge_m3_s : undefined,
    riverStage: value && 'river_level' in value ? value.river_level.stage_m : undefined,
    inletSlope: value && 'river_inflow' in value ? value.river_inflow.slope : undefined,
    outletSlope: value && 'normal_depth' in value ? value.normal_depth.slope : undefined,
  }
}

const reasons: Record<BoundaryType, string> = {
  wall: 'A mirror wall blocks flow across the boundary.',
  open: 'The diagnostic study marks this segment as open.',
  outflow: 'The solver copies the interior state at the boundary.',
  level: 'The study prescribes the water-surface elevation at this edge.',
  discharge: 'The study prescribes inward discharge per unit width.',
  supercritical_inflow: 'The study prescribes both inlet depth and inward discharge.',
  periodic: 'This edge connects to its opposite.',
  river_inflow: 'The study prescribes the total discharge of a river.',
  river_level: 'The study prescribes the water level outside, which may lie below part of the bed.',
  normal_depth: 'Water leaves as on a river of this slope. Its depth is the Manning normal depth only in uniform flow.',
}

/** What a condition does, where the staggered scheme differs from the others. */
export function boundaryReason(type: BoundaryType, study: Study) {
  if (isStaggered(study) && type === 'level') {
    return 'The study prescribes the water-surface elevation at this edge. The water outside stands still: use a river inflow for a river that enters.'
  }
  if (isStaggered(study) && type === 'outflow') {
    return 'Water leaves at its own speed and none comes in. Where it leaves slower than its waves, the result may depend on the initial water.'
  }
  if (isStaggered(study) && type === 'supercritical_inflow') {
    return 'The staggered scheme refuses this condition. Use a river inflow, or another scheme.'
  }
  if (isStaggered(study) && type === 'river_level') {
    return 'The staggered scheme refuses this condition. Use a water level if you know it downstream, a river inflow if you know the discharge, or a normal depth where the river leaves.'
  }
  return reasons[type]
}

export const slopeHelp = {
  inlet: 'Optional. Slope of the river before this edge. Without it the critical level shares the discharge, too much water may enter by the bed, and the run warns.',
  outlet: 'Slope of the river after this edge. The cells beside it need Manning friction.',
}

/** Only the staggered scheme reads the slope before an inlet. A study that has one can still drop it. */
export function showsInletSlope(study: Study, current?: number) {
  return isStaggered(study) || current !== undefined
}

function readSlope(text: string, label: string) {
  const slope = readNumber(text, label)
  if (slope <= 0) throw new Error(`${label} must be greater than 0.`)
  return slope
}

export function tangentHelp(study: Study) {
  return isStaggered(study) ? 'The staggered scheme accepts only zero: water enters without motion along the edge.'
    : 'Zero prescribes no motion along the edge.'
}

function isStaggered({ numerics }: Study) {
  return 'scheme' in numerics && numerics.scheme?.kind === 'staggered'
}

export function readBoundary(draft: BoundaryDraft, condition: BoundaryCondition | undefined, dryDepth: number): BoundaryCondition {
  if (draft.type === 'wall' || draft.type === 'open') return { kind: draft.type }
  if (draft.type === 'outflow') return { kind: 'hydraulic', value: 'outflow' }
  const current = boundarySignals(condition)
  if (draft.type === 'river_level') {
    const stage_m = !draft.riverStage && current.riverStage ? current.riverStage : readSignal(draft.riverStage ?? signalDraft(), 'River level')
    return { kind: 'hydraulic', value: { river_level: { stage_m } } }
  }
  if (draft.type === 'normal_depth') {
    const slope = readSlope(draft.outletSlope ?? String(current.outletSlope ?? ''), 'Outlet slope')
    return { kind: 'hydraulic', value: { normal_depth: { slope } } }
  }
  if (draft.type === 'river_inflow') {
    const discharge_m3_s = !draft.river && current.river ? current.river : readSignal(draft.river ?? signalDraft(), 'River discharge')
    const values = 'constant' in discharge_m3_s ? [discharge_m3_s.constant] : discharge_m3_s.series.samples.map(({ value }) => value)
    if (values.some(value => value < 0)) throw new Error('River discharge must be zero or greater.')
    const text = draft.inletSlope ?? String(current.inletSlope ?? '')
    const slope = text.trim() ? { slope: readSlope(text, 'River slope') } : {}
    return { kind: 'hydraulic', value: { river_inflow: { discharge_m3_s, ...slope } } }
  }
  if (draft.type === 'periodic') {
    const bed_offset_m = draft.offset === undefined ? current.offset ?? 0 : readNumber(draft.offset, 'Bed offset')
    return { kind: 'hydraulic', value: { periodic: { bed_offset_m } } }
  }
  const tangent = draft.tangent ? readSignal(draft.tangent, 'Tangential velocity') : current.tangent
  const tangentField = tangent === undefined ? {} : { tangent_m_s: tangent }
  if (draft.type === 'level') {
    const stage_m = !draft.stage && current.stage ? current.stage : readSignal(draft.stage ?? signalDraft(), 'Water level')
    return { kind: 'hydraulic', value: { level: { stage_m, ...tangentField } } }
  }
  const inflow_m2_s = !draft.inflow && current.inflow ? current.inflow : readSignal(draft.inflow ?? signalDraft(), 'Inflow', 0,
    ' It cannot stop, even for a while. Use a mirror wall where no water enters.')
  if (draft.type === 'discharge') return { kind: 'hydraulic', value: { discharge: { inflow_m2_s, ...tangentField } } }
  const depth_m = !draft.depth && current.depth ? current.depth : readSignal(draft.depth ?? signalDraft(), 'Inlet depth', dryDepth)
  return { kind: 'hydraulic', value: { supercritical_inflow: { depth_m, inflow_m2_s, ...tangentField } } }
}
