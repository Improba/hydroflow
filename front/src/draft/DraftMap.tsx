import { lazy, Suspense, useCallback, useMemo } from 'react'
import { exact, plain, t as texts } from '../lang/index.ts'
import type { MapCell, StudioMapProps } from '../map/StudioMap.tsx'
import type { MapGeometry } from '../map/geometry-overlay.ts'
import { importedDomain } from '../prepare/terrain-api.ts'
import { mapGrid, terrainValues } from '../studio/grid.ts'
import { Message } from '../studio/ui.tsx'
import { useResource } from '../studio/useResource.ts'
import { reachBetween, tooLarge } from './draft.ts'
import { useDraft } from './fields.tsx'

const StudioMap = lazy(() => import('../map/StudioMap.tsx').then(module => ({ default: module.StudioMap })))

type Shown = Pick<StudioMapProps, 'grid' | 'terrain'> & Partial<StudioMapProps>

/** The chosen ground, with what is already placed on it, or the map of a finished run. */
export function DraftMap({ result }: { result?: Shown }) {
  const { session, view, aim, setAim, entries } = useDraft()
  const t = texts().draft.map
  const ground = view?.ground
  const large = !!view && tooLarge(view)
  const terrain = large ? undefined : JSON.stringify(view?.answers.terrain)
  const load = useCallback(async (signal: AbortSignal) => {
    // The bed is asked apart. This domain only draws the map.
    const choice = { block_size: 1, ...JSON.parse(terrain ?? '{}'), bed: { kind: 'assumption', description: 'Map of the ground' } }
    if (!terrain) return null
    const { domain } = await importedDomain(choice, signal)
    return { grid: mapGrid({ domain }), terrain: terrainValues({ domain }) }
  }, [terrain])
  const { resource } = useResource(load)
  const geometry = useMemo<MapGeometry | undefined>(() => {
    if (!view?.ground) return
    const { min_easting_m: west, max_easting_m: east, min_northing_m: south, max_northing_m: north } = view.ground.extent
    const at = (edge: string, along: number) => edge === 'north' || edge === 'south'
      ? { easting_m: along, northing_m: edge === 'north' ? north : south } : { easting_m: edge === 'west' ? west : east, northing_m: along }
    return {
      domain: { west, east, south, north },
      sections: view.openings.map(({ answer, edge, from_m, to_m }) =>
        ({ id: t[answer as 'river' | 'outlet'], start: at(edge, from_m), end: at(edge, to_m) })),
      probes: [...(view.answers.places ?? []).map(({ name, ...point }) => ({ id: name, point })),
        ...aim?.first ? [{ id: { terrain: t.cornerHere, river: t.start, outlet: t.start, places: t.here }[aim.answer], point: { easting_m: aim.first.x, northing_m: aim.first.y } }] : []],
    }
  }, [view, aim, t])
  function pick(cell: MapCell, byKey?: boolean) {
    if (!aim || !ground || byKey) return
    const { answer, first } = aim
    if (answer === 'places') session.enter(answer, { typed: { ...entries.places?.typed, easting: exact(cell.x), northing: exact(cell.y) } })
    if (answer === 'places' || !first) return setAim({ answer, first: cell })
    if (answer === 'terrain') {
      const half = ground.cell_size_m / 2
      setAim(null)
      return void session.choose({ ...view.answers.terrain!, requested_extent: {
        min_easting_m: Math.min(first.x, cell.x) - half, max_easting_m: Math.max(first.x, cell.x) + half,
        min_northing_m: Math.min(first.y, cell.y) - half, max_northing_m: Math.max(first.y, cell.y) + half,
      } })
    }
    const reach = reachBetween(ground, first, cell)
    setAim(reach ? null : { answer, far: true })
    if (!reach) return
    session.enter(answer, { kind: reach.edge, typed: { from_m: exact(reach.from_m), to_m: exact(reach.to_m) }, value: reach })
    void session.commit(answer)
  }
  const drawn: Shown | null = result ?? (resource.kind === 'ready' ? resource.value : null)
  return <div className="map-workspace">
    <div className="draft-map-note" data-active={!!aim} role="status">
      <span>{!aim ? drawn ? t.move : '' : aim.answer === 'places' ? t.place : aim.answer === 'terrain' ? aim.first ? t.opposite : t.corner : aim.far ? t.far : (aim.first ? t.second : t.first)}</span>
      {aim && <button type="button" className="button" onClick={() => { if (aim.answer === 'places') session.discard('places'); setAim(null) }}>{t.cancel}</button>}
    </div>
    <div className="map-view" role="region" aria-label={t.label}>
      {drawn ? <Suspense fallback={<Message title={t.loading} loading />}>
        <StudioMap field={null} fieldLabel={t.label} mode="plan" geometry={geometry} {...drawn} selectedCell={aim?.first ?? null} onSelectCell={pick} /></Suspense>
        : resource.kind === 'error' ? <Message title={t.problem} error><p>{plain(resource.message)}</p></Message>
          : terrain ? <Message title={t.loading} loading /> : <Message title={t.empty} icon="map"><p>{large ? t.sizeNote : t.emptyNote}</p></Message>}
    </div>
  </div>
}
