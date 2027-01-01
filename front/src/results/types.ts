import type { components } from '../generated/openapi.ts'
import type { Study } from '../studio/api.ts'

export type StudyPoint = components['schemas']['InputStudyPoint']
export type Quality = components['schemas']['OutputResultQuality']
export type Applicability =
  | { status: 'excluded'; position: 'inside' | 'edge' }
  | { status: 'outside_mask' }
  | { status: 'unverified'; reason: 'missing_mask' | 'registration' | 'outside_domain' }
export type Wetness = 'wet' | 'dry' | 'thin_film' | 'missing'
export type SampleCell = { row: number; column: number }
export type Segment = { start: StudyPoint; end: StudyPoint }
export type PointTarget = { target: 'point'; point: StudyPoint } | { target: 'probe'; id: string }
export type LineTarget = { target: 'section'; id: string } | ({ target: 'segment' } & Segment)
export type SeriesTarget = PointTarget | LineTarget
export type SamplingSource = {
  run_id: string
  state: components['schemas']['OutputRunState']
  quality: Quality
  model: Study['model']
  start_time_utc: string
  stored_frames: number
  scheduled_frames: number
  period_s: number
  interval: { first_elapsed_s: number; last_elapsed_s: number } | null
}
type AtFrame = { frame_index: number; elapsed_s: number }
export type Peak = (AtFrame & { value: number }) | null
export type Quantities = {
  depth_m: number | null
  velocity_east_m_s: number | null
  velocity_north_m_s: number | null
  speed_m_s: number | null
  wetness: Wetness
}
export type PointSample = AtFrame & Quantities
export type SectionSample = AtFrame & { discharge_m3_s: number | null }
export type PointSeries = {
  kind: 'point'
  point: StudyPoint
  id?: string | null
  cell?: SampleCell | null
  applicability: Applicability
  units: { depth: string; velocity: string }
  samples: PointSample[]
  peaks: { depth: Peak; speed: Peak }
}
export type SectionSeries = Segment & {
  kind: 'section'
  id?: string | null
  unit: string
  samples: SectionSample[]
  peak: Peak
  note?: string | null
}
export type SampledSeries = { source: SamplingSource; data: PointSeries | SectionSeries }
export type ProfileSpan = Quantities & {
  cell: SampleCell
  start_distance_m: number
  end_distance_m: number
  bed_m: number
  surface_m: number | null
}
export type SampledProfile = Segment & {
  source: SamplingSource
  id?: string | null
  length_m: number
  frame_index: number
  elapsed_s: number | null
  units: { distance: string; bed: string; depth: string; surface: string; velocity: string }
  spans: ProfileSpan[]
}
