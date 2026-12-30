import type { components } from '../generated/openapi.ts'
import { mapApplicability } from '../map/exclusions.ts'
import type { MapApplicability } from '../map/exclusions.ts'
import { fieldCellStates } from '../map/grid.ts'
import type { FieldKind } from '../map/grid.ts'
import { depthStates } from '../results/fields.ts'
import type { Peak, PointSeries, SamplingSource } from '../results/types.ts'
import { frame, json } from '../studio/api.ts'
import type { Archive, FieldName, Study } from '../studio/api.ts'
import { northFirst } from '../studio/grid.ts'

export type Pair<T> = readonly [T, T]
export type ArchivePair = Pair<Archive>
export type Summary = components['schemas']['OutputComparison']
type Output = Study['outputs']['fields'][number]

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

export function sameValue(left: unknown, right: unknown): boolean {
  if (left === right) return true
  if (Array.isArray(left) && Array.isArray(right)) {
    return left.length === right.length && left.every((value, i) => sameValue(value, right[i]))
  }
  if (!record(left) || !record(right)) return false
  const keys = Object.keys(left)
  return keys.length === Object.keys(right).length && keys.every(key => sameValue(left[key], right[key]))
}

export function sameGrid([left, right]: ArchivePair) {
  const a = left.study.domain
  const b = right.study.domain
  return sameValue(a.grid, b.grid) && sameValue(a.projected_crs, b.projected_crs) && sameValue(a.vertical_datum, b.vertical_datum)
}

function gcd(a: number, b: number): number {
  while (b !== 0) [a, b] = [b, a % b]
  return a
}

export function commonTimes([left, right]: ArchivePair) {
  const period = (left.period_s / gcd(left.period_s, right.period_s)) * right.period_s
  const sameStart = left.study.conditions.start_time_utc === right.study.conditions.start_time_utc
  if (!sameStart || !left.frame_count || !right.frame_count || !Number.isSafeInteger(period) || period <= 0) {
    return { count: 0, period: 0 }
  }
  const last = Math.min((left.frame_count - 1) * left.period_s, (right.frame_count - 1) * right.period_s)
  return { count: Math.floor(last / period) + 1, period }
}

export function commonOutputs([left, right]: ArchivePair) {
  return left.study.outputs.fields.filter(output => right.study.outputs.fields.some(other =>
    output.name === other.name && output.unit === other.unit && sameValue(output.dimensions, other.dimensions)))
}

export function readSummary([left, right]: ArchivePair, signal: AbortSignal) {
  const pair: components['schemas']['InputCompareInput'] = {
    left_run_id: left.manifest.run_id, right_run_id: right.manifest.run_id,
  }
  return json<components['schemas']['OutputComparedRuns']>('/api/v1/compare', signal, JSON.stringify(pair))
}

export function maskUnverified(study: Study) {
  const record = study.domain.exclusion_mask
  if (!record) return 'missing_mask'
  const { registration } = record
  if (registration.kind !== 'registered' || (
    !sameValue(registration.grid, study.domain.grid) ||
    !sameValue(registration.projected_crs, study.domain.projected_crs) ||
    record.excluded.length !== study.domain.grid.rows * study.domain.grid.columns
  )) return 'registration'
  return null
}

export function mask(study: Study): MapApplicability {
  const reason = maskUnverified(study)
  return reason ? { kind: 'unverified', reason } : mapApplicability(study)
}

export function unionMask([left, right]: Pair<MapApplicability>): MapApplicability {
  if (left.kind === 'unverified') return left
  if (right.kind === 'unverified') return right
  const a = left.excluded
  const b = right.excluded
  return { kind: 'registered', excluded: a && b ? a.map((value, i) => value | b[i]!) : a ?? b }
}

export function maskReason([left, right]: Pair<MapApplicability>) {
  const reasons = []
  if (left.kind === 'unverified') reasons.push(`A · ${maskLabel(left.reason)}`)
  if (right.kind === 'unverified') reasons.push(`B · ${maskLabel(right.reason)}`)
  return reasons.join(' · ')
}

function maskLabel(reason: 'missing_mask' | 'registration') {
  return reason === 'missing_mask' ? 'No exclusion mask' : 'Uncertain mask registration'
}

export function isVelocity(name: FieldName) {
  return name === 'velocity_east' || name === 'velocity_north'
}

export function dryThreshold(study: Study) {
  return 'dry_depth' in study.numerics ? study.numerics.dry_depth : 0
}

export type SavedFrame = { values: Float64Array; cellStates: Uint8Array | null; fieldKind: FieldKind }

export async function savedFrame(run: Archive, elapsed: number, output: Output, signal: AbortSignal): Promise<SavedFrame> {
  const { rows, columns } = run.study.domain.grid
  const index = elapsed / run.period_s
  const read = async (name: FieldName) =>
    northFirst(run.study, await frame(run.manifest.run_id, index, name, rows * columns, signal))
  const fieldKind = run.study.model === 'dummy' ? 'scalar' : isVelocity(output.name) ? 'velocity' : 'depth'
  const needsDepth = fieldKind === 'velocity' && run.study.outputs.fields.some(field => field.name === 'depth')
  const [values, water] = await Promise.all([read(output.name), needsDepth ? read('depth') : null])
  const depth = fieldKind === 'depth' ? values : water
  return { values, fieldKind, cellStates: depth ? depthStates(depth, dryThreshold(run.study)) : null }
}

export function difference(left: number | null | undefined, right: number | null | undefined) {
  if (left == null || right == null) return null
  const value = right - left
  return Number.isFinite(value) ? value : null
}

export function peakDifference(left: Peak, right: Peak) {
  const value = difference(left?.value, right?.value)
  if (value === null) return null
  if (value === 0) return { value: 0, direction: 'Same in both runs' }
  return { value, direction: value > 0 ? 'Higher in B' : 'Lower in B' }
}

type SavedPointSeries = { source: SamplingSource; data: PointSeries }
export type DepthOrder = { kind: 'equal' } | { kind: 'greater'; side: 'A' | 'B'; studyName: string }

export function compareProbe(runs: ArchivePair, a: SavedPointSeries | null, b: SavedPointSeries | null) {
  const outputs = commonOutputs(runs)
  const has = (name: string) => outputs.some(output => output.name === name)
  const depth = !!a && !!b && has('depth') && a.data.units.depth === b.data.units.depth
  const speed = depth && has('velocity_east') && has('velocity_north')
    && a.data.units.velocity === b.data.units.velocity
    && dryThreshold(runs[0].study) === dryThreshold(runs[1].study)
  const sameSchedule = !!a && !!b &&
    a.source.start_time_utc === b.source.start_time_utc && a.source.period_s === b.source.period_s &&
    a.source.stored_frames === b.source.stored_frames && a.source.scheduled_frames === b.source.scheduled_frames
  const reason = !a || !b ? 'Both runs must contain a reading at this probe.' :
    a.source.quality !== 'complete' || b.source.quality !== 'complete' ? 'Both probe series must come from complete results.' :
    !sameValue(a.data.point, b.data.point) ? 'The recorded probe coordinates differ.' :
    a.data.applicability.status !== 'outside_mask' || b.data.applicability.status !== 'outside_mask'
      ? 'Both locations must be verified outside their exclusion masks.'
      : !depth && !speed ? 'The runs share no supported saved probe quantities.' : ''
  const delta = !reason && sameSchedule && depth ? peakDifference(a.data.peaks.depth, b.data.peaks.depth) : null
  let order: DepthOrder | null = null
  if (delta) {
    order = delta.value === 0 ? { kind: 'equal' }
      : delta.value > 0 ? { kind: 'greater', side: 'B', studyName: runs[1].study.name }
        : { kind: 'greater', side: 'A', studyName: runs[0].study.name }
  }
  return { depth, speed, sameSchedule, reason, order }
}

export function fieldDifference([a, b]: Pair<SavedFrame>, excluded: Uint8Array | null, wetOnly: boolean) {
  return a.values.map((value, i) => {
    if (excluded?.[i]) return NaN
    if (wetOnly && (a.cellStates?.[i] !== fieldCellStates.wet || b.cellStates?.[i] !== fieldCellStates.wet)) return NaN
    return difference(value, b.values[i]) ?? NaN
  })
}
