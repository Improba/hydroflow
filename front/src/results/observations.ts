import { useCallback, useMemo, useState } from 'react'
import { message, t } from '../lang/index.ts'
import { cellCentre } from '../map/grid.ts'
import type { MapCell } from '../map/grid.ts'
import { studioGeometry } from '../prepare/geometry.ts'
import { json } from '../studio/api.ts'
import type { Archive, Study } from '../studio/api.ts'
import { mapGrid } from '../studio/grid.ts'
import { useResource } from '../studio/useResource.ts'
import type { LineTarget, PointTarget, SampledProfile, SampledSeries, SeriesTarget, StudyPoint } from './types.ts'

type Draw = { profile: boolean; start?: StudyPoint }
const point = (cell: MapCell): StudyPoint => ({ easting_m: cell.x, northing_m: cell.y })

function sample<T>(id: string, operation: string, selection: object, signal: AbortSignal) {
  return json<T>(`/api/v1/studio/runs/${encodeURIComponent(id)}/${operation}`, signal, JSON.stringify(selection))
}

export async function pointSeries(runId: string, target: PointTarget, signal: AbortSignal) {
  const { data, source } = await sample<SampledSeries>(runId, 'series', target, signal)
  if (data.kind !== 'point') throw new Error(message(texts => texts.results.notPoint))
  return { data, source }
}

export function useObservations(study: Study, archive?: Archive) {
  const id = archive?.manifest.run_id
  const enabled = !!id && study.model === 'swe_2d'
  const [picked, setPicked] = useState<MapCell | null>(null)
  const [target, setTarget] = useState<SeriesTarget | null>(null)
  const [drawing, draw] = useState<Draw | null>(null)
  const [profile, showProfile] = useState(false)
  const [problem, setProblem] = useState('')
  const { start: startLabel, drawnLine } = t().results
  const geometry = useMemo(() => {
    const current = studioGeometry(study.domain)
    if (drawing?.start) return { ...current, probes: [...current.probes, { id: startLabel, point: drawing.start }] }
    if (target?.target !== 'segment') return current
    return { ...current, sections: [...current.sections, { id: drawnLine, start: target.start, end: target.end }] }
  }, [study, target, drawing, startLabel, drawnLine])

  function select(selection: SeriesTarget | null, cell: MapCell | null = null) {
    draw(null)
    setProblem('')
    setPicked(cell)
    setTarget(selection)
    showProfile(false)
  }
  function pick(cell: MapCell) {
    if (!enabled) return setPicked(cell)
    const end = point(cell)
    if (!drawing) return select({ target: 'point', point: end }, cell)
    if (!drawing.start) {
      draw({ ...drawing, start: end })
      return setPicked(cell)
    }
    const { start } = drawing
    if (start.easting_m === end.easting_m && start.northing_m === end.northing_m) {
      return setProblem(message(texts => texts.results.otherEnd))
    }
    select({ target: 'segment', start, end }, cell)
    showProfile(drawing.profile)
  }
  function startLine(profile: boolean) {
    select(null)
    draw({ profile })
  }
  const load = useCallback(async (signal: AbortSignal) =>
    id && target ? sample<SampledSeries>(id, 'series', target, signal) : null, [id, target])
  const { resource, refresh } = useResource(load)
  const series = resource.kind === 'ready' ? resource.value : null
  const location = series?.data.kind === 'point' ? series.data.cell : null
  const { row_order, rows } = study.domain.grid
  const selected = location && target?.target === 'probe'
    ? cellCentre(mapGrid(study), row_order === 'north_to_south' ? location.row : rows - location.row - 1, location.column)
    : picked
  const line = target?.target === 'section' || target?.target === 'segment' ? target : null
  return { enabled, selected, pick, target, select, geometry, drawing, startLine, problem, profile,
    showProfile, resource, series, refresh, line }
}

export type Observations = ReturnType<typeof useObservations>

export function useProfile(id: string, target: LineTarget, index: number) {
  const load = useCallback((signal: AbortSignal) =>
    sample<SampledProfile>(id, 'profile', { ...target, frame_index: index }, signal), [id, target, index])
  return useResource(load)
}
