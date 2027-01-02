import type { components } from '../generated/openapi.ts'
import { message, t } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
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
  depth_m: { id: 'depth', unit: 'm' },
  qx_m2_s: { id: 'east-discharge', unit: 'm²/s' },
  qy_m2_s: { id: 'north-discharge', unit: 'm²/s' },
} as const
const waterFields: WaterField[] = ['depth_m', 'qx_m2_s', 'qy_m2_s']

/** The name of a field and the rule it breaks, in the language of the reader. */
type Said = (texts: Texts) => string
type Errors = Texts['conditions']['errors']
const failure = (pick: (errors: Errors, texts: Texts) => string) => new Error(message(texts => pick(texts.conditions.errors, texts)))

export function updateInitialWater(study: Study, draft: WaterDraft): Study {
  const { rows, columns } = study.domain.grid
  const initial = {} as InitialWater
  for (const field of waterFields) {
    const previous = study.conditions.initial?.[field]
    const edited = draft[field]
    const label: Said = texts => texts.conditions.water.labels[field]
    const valid = (value: number) => field !== 'depth_m' || value >= 0
    if (!edited) {
      initial[field] = previous ?? Array<number>(rows * columns).fill(0)
    } else if (edited.mode === 'uniform') {
      const value = readNumber(edited.text, label)
      if (!valid(value)) throw failure((errors, texts) => errors.nonnegative(label(texts)))
      initial[field] = Array<number>(rows * columns).fill(value)
    } else {
      initial[field] = readGrid(edited.text, rows, columns, label, valid, (errors, place) => errors.nonnegative(place))
    }
  }
  return { ...study, conditions: { ...study.conditions, initial } }
}

export function roughnessDraft(roughness?: Roughness): RoughnessDraft {
  return { n: String(roughness?.n ?? ''), source: roughness?.source ?? '' }
}

function readRoughness(draft: RoughnessDraft, label: Said): Roughness {
  const manning: Said = texts => texts.conditions.errors.manning(label(texts))
  const n = readNumber(draft.n, manning)
  if (n < 0) throw failure((errors, texts) => errors.nonnegative(manning(texts)))
  if (!draft.source.trim()) throw failure((errors, texts) => errors.source(label(texts)))
  return { n, source: draft.source }
}

export function updateManning(study: Study, draft: ManningDraft): Study {
  if (!('dry_depth' in study.numerics)) throw failure(errors => errors.hydraulic)
  const { manning: previous, ...numerics } = study.numerics
  if (draft.mode === 'off') return { ...study, numerics }
  const baseName: Said = texts => texts.conditions.errors.base
  const base = draft.base ? readRoughness(draft.base, baseName) : previous?.default ?? readRoughness(roughnessDraft(), baseName)
  let zones: Roughness[] = []
  let zone_ids: number[] = []
  if (draft.mode === 'zoned') {
    zones = draft.zones?.map((zone, index) => {
      const old = previous?.zones[index]
      return old && zone.n === String(old.n) && zone.source === old.source ? old : readRoughness(zone, texts => texts.conditions.roughness.zone(index + 1))
    }) ?? previous?.zones ?? []
    const { rows, columns } = study.domain.grid
    const valid = (value: number) => Number.isInteger(value) && value >= 0 && value <= zones.length
    zone_ids = draft.grid === undefined ? previous?.zone_ids ?? []
      : readGrid(draft.grid, rows, columns, texts => texts.conditions.errors.zoneGrid, valid, (errors, place) => errors.whole(place, zones.length))
    if (zone_ids.length !== rows * columns || zone_ids.some(id => !valid(id))) {
      throw failure(errors => errors.zoneIds(zones.length))
    }
  }
  return { ...study, numerics: { ...numerics, manning: { default: base, zones, zone_ids } } }
}

export const edges: Edge[] = ['north', 'east', 'south', 'west']
export const oppositeEdge = { north: 'south', east: 'west', south: 'north', west: 'east' } as const
export type BoundaryType = keyof Texts['common']['boundaries']
export const segmentedHydraulicTypes: readonly BoundaryType[] = ['wall', 'outflow', 'level', 'discharge', 'river_inflow', 'river_level', 'normal_depth']

export function hydraulicSegmentSpan(study: Study, segment: Segment) {
  const { west, south, rows, cellWidth, cellHeight } = mapGrid(study)
  const { edge, start_index: start, end_index_exclusive: end } = segment
  const vertical = edge === 'east' || edge === 'west'
  const spacing = vertical ? cellHeight : cellWidth
  const origin = vertical ? south + rows * cellHeight : west
  const direction = vertical ? -1 : 1
  const s = t().conditions.boundaries
  const axis = vertical ? s.northing : s.easting
  const indices = vertical ? s.rowsGrow : s.columnsGrow
  const cells = (vertical ? s.rows : s.columns)(start + 1, end)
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
    throw failure(errors => errors.segmented)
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

/** One number, with a decimal point or comma. A list keeps its commas as separators. */
export function readNumber(text: string, label: Said) {
  const source = text.trim().replace(',', '.')
  const value = Number(source)
  if (!decimal.test(source) || !Number.isFinite(value)) throw failure((errors, texts) => errors.finite(label(texts)))
  return value
}

export function formatGrid(values: number[], columns: number) {
  const rows = []
  for (let index = 0; index < values.length; index += columns) {
    rows.push(values.slice(index, index + columns).join(', '))
  }
  return rows.join('\n')
}

export function readGrid(source: string, rows: number, columns: number, label: Said, valid: (value: number) => boolean,
  rule: (errors: Errors, place: string) => string) {
  const lines = source.trim().split(/\r?\n/)
  if (lines.length !== rows) throw failure((errors, texts) => errors.rows(label(texts), rows, lines.length))
  return lines.flatMap((line, rowIndex) => {
    const values = line.trim().split(line.includes(',') ? /\s*,\s*/ : /\s+/)
    if (values.length !== columns) throw failure((errors, texts) => errors.columns(label(texts), rowIndex + 1, columns, values.length))
    return values.map((value, columnIndex) => {
      const location: Said = texts => texts.conditions.errors.place(label(texts), rowIndex + 1, columnIndex + 1)
      const number = readNumber(value, location)
      if (!valid(number)) throw failure((errors, texts) => rule(errors, location(texts)))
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

export function readSignal(draft: SignalDraft, label: Said, greaterThan?: number, advice: Said = () => ''): Signal {
  const readValue = (source: string, location: Said) => {
    const value = readNumber(source, location)
    if (greaterThan !== undefined && value <= greaterThan) {
      throw failure((errors, texts) => errors.greater(location(texts), greaterThan) + advice(texts))
    }
    return value
  }
  if (draft.mode === 'constant') return { constant: readValue(draft.constant, label) }
  const lines = draft.samples.trim().split(/\r?\n/)
  if (lines[0]?.trim().toLowerCase().replace(/\s/g, '') === 'time_s,value') lines.shift()
  if (lines.length === 0 || !lines[0]?.trim()) throw failure((errors, texts) => errors.noSample(label(texts)))
  let previous = 0
  const samples = lines.map((line, index) => {
    const location: Said = texts => texts.conditions.errors.sample(label(texts), index + 1)
    const columns = line.trim().split(/\s*,\s*|\t+/)
    const [time, value] = columns
    if (columns.length !== 2 || time === undefined || value === undefined) {
      throw failure((errors, texts) => errors.pair(location(texts)))
    }
    const time_s = readNumber(time, texts => texts.conditions.errors.time(location(texts)))
    if (index === 0 && time_s !== 0) throw failure((errors, texts) => errors.start(label(texts)))
    if (index > 0 && time_s <= previous) {
      const before = previous
      throw failure((errors, texts) => errors.later(location(texts), before))
    }
    previous = time_s
    return { time_s, value: readValue(value, texts => texts.conditions.errors.value(location(texts))) }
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

/** What a condition does, where the staggered scheme differs from the others. */
export function boundaryReason(type: BoundaryType, study: Study) {
  const { reasons, staggered } = t().conditions.boundaries
  return isStaggered(study) && type in staggered ? staggered[type as keyof typeof staggered] : reasons[type]
}

/** Only the staggered scheme reads the slope before an inlet. A study that has one can still drop it. */
export function showsInletSlope(study: Study, current?: number) {
  return isStaggered(study) || current !== undefined
}

function readSlope(text: string, label: Said) {
  const slope = readNumber(text, label)
  if (slope <= 0) throw failure((errors, texts) => errors.greater(label(texts), 0))
  return slope
}

export function tangentHelp(study: Study) {
  const s = t().conditions.boundaries
  return isStaggered(study) ? s.tangentStaggered : s.tangentZero
}

function isStaggered({ numerics }: Study) {
  return 'scheme' in numerics && numerics.scheme?.kind === 'staggered'
}

export function readBoundary(draft: BoundaryDraft, condition: BoundaryCondition | undefined, dryDepth: number): BoundaryCondition {
  if (draft.type === 'wall' || draft.type === 'open') return { kind: draft.type }
  if (draft.type === 'outflow') return { kind: 'hydraulic', value: 'outflow' }
  const current = boundarySignals(condition)
  const named = (signal: keyof Texts['conditions']['boundaries']['signals']): Said => texts => texts.conditions.boundaries.signals[signal].label
  if (draft.type === 'river_level') {
    const stage_m = !draft.riverStage && current.riverStage ? current.riverStage : readSignal(draft.riverStage ?? signalDraft(), named('riverStage'))
    return { kind: 'hydraulic', value: { river_level: { stage_m } } }
  }
  if (draft.type === 'normal_depth') {
    const slope = readSlope(draft.outletSlope ?? String(current.outletSlope ?? ''), texts => texts.conditions.errors.outletSlope)
    return { kind: 'hydraulic', value: { normal_depth: { slope } } }
  }
  if (draft.type === 'river_inflow') {
    const discharge_m3_s = !draft.river && current.river ? current.river : readSignal(draft.river ?? signalDraft(), named('river'))
    const values = 'constant' in discharge_m3_s ? [discharge_m3_s.constant] : discharge_m3_s.series.samples.map(({ value }) => value)
    if (values.some(value => value < 0)) throw failure(errors => errors.dischargeSign)
    const text = draft.inletSlope ?? String(current.inletSlope ?? '')
    const slope = text.trim() ? { slope: readSlope(text, texts => texts.conditions.errors.riverSlope) } : {}
    return { kind: 'hydraulic', value: { river_inflow: { discharge_m3_s, ...slope } } }
  }
  if (draft.type === 'periodic') {
    const bed_offset_m = draft.offset === undefined ? current.offset ?? 0 : readNumber(draft.offset, texts => texts.conditions.errors.offset)
    return { kind: 'hydraulic', value: { periodic: { bed_offset_m } } }
  }
  const tangent = draft.tangent ? readSignal(draft.tangent, named('tangent')) : current.tangent
  const tangentField = tangent === undefined ? {} : { tangent_m_s: tangent }
  if (draft.type === 'level') {
    const stage_m = !draft.stage && current.stage ? current.stage : readSignal(draft.stage ?? signalDraft(), named('stage'))
    return { kind: 'hydraulic', value: { level: { stage_m, ...tangentField } } }
  }
  const inflow_m2_s = !draft.inflow && current.inflow ? current.inflow : readSignal(draft.inflow ?? signalDraft(), named('inflow'), 0,
    texts => texts.conditions.errors.advice)
  if (draft.type === 'discharge') return { kind: 'hydraulic', value: { discharge: { inflow_m2_s, ...tangentField } } }
  const depth_m = !draft.depth && current.depth ? current.depth : readSignal(draft.depth ?? signalDraft(), named('depth'), dryDepth)
  return { kind: 'hydraulic', value: { supercritical_inflow: { depth_m, inflow_m2_s, ...tangentField } } }
}
