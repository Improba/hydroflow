import { t } from '../lang/index.ts'
import type { PointSample, ProfileSpan, SampledProfile, SampledSeries, SectionSample } from './types.ts'

type TimedSample = PointSample | SectionSample
export type PlotScale = 'depth' | 'velocity' | 'discharge' | 'elevation' | 'difference'
export type PlotColumn = {
  label: string
  unit: string
  scale: PlotScale
  color: string
  dash?: number[]
  values: (number | null)[]
}
export const sampleMarks = {
  dry: { color: '#667983' },
  thin_film: { color: '#93631c' },
  missing: { color: '#a43e58' },
}
export type SampleMark = keyof typeof sampleMarks
type Mark = { start: number; end: number; kind: SampleMark }
export type PlotData = {
  x: number[]
  xLabel: string
  domain: [number, number]
  columns: PlotColumn[]
  marks: Mark[]
  ends?: number[]
}

function lowerBound<T>(items: readonly T[], target: number, value: (item: T) => number) {
  let low = 0
  let high = items.length
  while (low < high) {
    const middle = Math.floor((low + high) / 2)
    if (value(items[middle]!) < target) low = middle + 1
    else high = middle
  }
  return low
}

export function frameOffset(samples: readonly TimedSample[], index: number) {
  const offset = lowerBound(samples, index, sample => sample.frame_index)
  return samples[offset]?.frame_index === index ? offset : -1
}

export function sampleAtOrBefore(samples: readonly TimedSample[], seconds: number, tolerance = 0) {
  const after = lowerBound(samples, seconds, sample => sample.elapsed_s)
  const left = samples[after - 1]
  const right = samples[after]
  if (right && right.elapsed_s - seconds <= tolerance && (!left || right.elapsed_s - seconds < seconds - left.elapsed_s)) {
    return after
  }
  return after - 1
}

export function profileSpanAt(spans: readonly ProfileSpan[], distance: number) {
  const offset = lowerBound(spans, distance, span => span.start_distance_m)
  if (spans[offset]?.start_distance_m === distance) return offset
  const previous = spans[offset - 1]
  if (!previous) return -1
  if (distance < previous.end_distance_m || (offset === spans.length && distance === previous.end_distance_m)) {
    return offset - 1
  }
  return -1
}

export function seriesMark(sample: TimedSample): SampleMark | undefined {
  if ('discharge_m3_s' in sample) return sample.discharge_m3_s === null ? 'missing' : undefined
  if (sample.wetness !== 'wet') return sample.wetness
  if ([sample.depth_m, sample.speed_m_s, sample.velocity_east_m_s, sample.velocity_north_m_s].includes(null)) {
    return 'missing'
  }
}

export function seriesPlot({ data, source }: SampledSeries, { elapsed, columns: labels } = t().results): PlotData {
  const samples = data.samples
  const x = samples.map(sample => sample.elapsed_s)
  const marks: Mark[] = []
  const start = source.interval?.first_elapsed_s ?? x[0] ?? 0
  const end = source.interval?.last_elapsed_s ?? x.at(-1) ?? start
  const domain: [number, number] = [start, end > start ? end : start + (source.period_s || 1)]
  const columns: PlotColumn[] = data.kind === 'section' ? [{
    label: labels.signed, unit: data.unit, scale: 'discharge', color: '#0a7361',
    values: data.samples.map(sample => sample.discharge_m3_s),
  }] : [
    { label: labels.depth, unit: data.units.depth, scale: 'depth', color: '#0a7361',
      values: data.samples.map(sample => sample.depth_m) },
    { label: labels.speed, unit: data.units.velocity, scale: 'velocity', color: '#265b94',
      values: data.samples.map(sample => sample.speed_m_s) },
    { label: labels.east, unit: data.units.velocity, scale: 'velocity', color: '#915519', dash: [6, 3],
      values: data.samples.map(sample => sample.velocity_east_m_s) },
    { label: labels.north, unit: data.units.velocity, scale: 'velocity', color: '#803c88', dash: [2, 3],
      values: data.samples.map(sample => sample.velocity_north_m_s) },
  ]
  for (const sample of samples) {
    const kind = seriesMark(sample)
    if (kind) marks.push({ start: sample.elapsed_s, end: sample.elapsed_s, kind })
  }
  return { x, xLabel: elapsed, domain, columns, marks }
}

export function profilePlot(profile: SampledProfile, { distance, columns: labels } = t().results): PlotData {
  const marks: Mark[] = []
  for (const span of profile.spans) {
    if (span.wetness === 'wet') continue
    marks.push({ start: span.start_distance_m, end: span.end_distance_m, kind: span.wetness })
  }
  return {
    x: profile.spans.map(span => span.start_distance_m),
    ends: profile.spans.map(span => span.end_distance_m),
    xLabel: distance(profile.units.distance),
    domain: [0, profile.length_m || 1],
    columns: [
      { label: labels.bed, unit: profile.units.bed, scale: 'elevation', color: '#805723',
        values: profile.spans.map(span => span.bed_m) },
      { label: labels.surface, unit: profile.units.surface, scale: 'elevation', color: '#15658a', dash: [7, 3],
        values: profile.spans.map(span => span.surface_m) },
    ],
    marks,
  }
}
