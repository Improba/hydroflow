import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import { exact, say, t } from '../lang/index.ts'
import type { MapCell, MapMode } from '../map/StudioMap.tsx'
import type { MapApplicability } from '../map/exclusions.ts'
import { studioGeometry } from '../prepare/geometry.ts'
import type { FieldName } from '../studio/api.ts'
import { dividedNote, mapGrid, number, terrainValues } from '../studio/grid.ts'
import { Icon } from '../studio/Icon.tsx'
import { Timeline } from '../studio/Timeline.tsx'
import { Message } from '../studio/ui.tsx'
import { useResource } from '../studio/useResource.ts'
import { commonOutputs, dryThreshold, fieldDifference, isVelocity, mask, maskReason, savedFrame, unionMask } from './model.ts'
import type { ArchivePair, Pair } from './model.ts'

const StudioMap = lazy(() => import('../map/StudioMap.tsx').then(module => ({ default: module.StudioMap })))

type Props = {
  runs: ArchivePair
  index: number
  choose: (index: number) => void
  time: { count: number; period: number }
  blocked: string
  ready: boolean
  sameGrid: boolean
  selected: MapCell | null
  select: (cell: MapCell) => void
}

export function ComparisonMaps({ runs, index, choose, time, blocked, ready, sameGrid, selected, select }: Props) {
  const { comparison: { maps: s, withheld, otherGrids, noGridQuantities, noTimes }, common, workspace } = t()
  const [a, b] = runs
  const [mode, setMode] = useState<MapMode>('plan')
  const outputs = useMemo(() => commonOutputs(runs).filter(output => output.dimensions.kind === 'horizontal_grid'), [runs])
  const [name, setName] = useState<FieldName | undefined>(() => outputs.find(output => output.name === 'depth')?.name ?? outputs[0]?.name)
  const field = outputs.find(output => output.name === name)
  const velocity = !!field && isVelocity(field.name)
  const differentDry = dryThreshold(a.study) !== dryThreshold(b.study)
  const masks = useMemo<Pair<MapApplicability>>(() => [mask(a.study), mask(b.study)], [a.study, b.study])
  const bothMasks = useMemo(() => unionMask(masks), [masks])
  const grid = useMemo(() => mapGrid(a.study), [a.study])
  const terrainA = useMemo(() => terrainValues(a.study), [a.study])
  const terrainB = useMemo(() => terrainValues(b.study), [b.study])
  const geometryA = useMemo(() => studioGeometry(a.study.domain), [a.study])
  const geometryB = useMemo(() => studioGeometry(b.study.domain), [b.study])
  const elapsed = index * time.period
  const load = useCallback(async (signal: AbortSignal) => {
    if (!field || time.count === 0 || !sameGrid) return null
    return Promise.all([savedFrame(a, elapsed, field, signal), savedFrame(b, elapsed, field, signal)])
  }, [a, b, field, elapsed, sameGrid, time.count])
  const { resource, refresh } = useResource(load)
  const frames = resource.kind === 'ready' ? resource.value : null
  const commonReason = blocked || maskReason(masks) || (velocity && differentDry ? s.dryDiffers : '')
  const delta = useMemo(() => ready && !commonReason && bothMasks.kind === 'registered' && frames
    ? fieldDifference(frames, bothMasks.excluded, velocity) : null, [ready, commonReason, bothMasks, frames, velocity])
  const label = field ? common.fields[field.name] : ''
  const unit = field?.unit === '1' ? '' : field?.unit ?? ''
  const status = !sameGrid ? otherGrids
    : !field ? noGridQuantities
    : time.count === 0 ? noTimes : ''
  const divided = dividedNote(a.study) ?? dividedNote(b.study)
  const attrs = { grid, selectedCell: selected, onSelectCell: select, mode, fieldLabel: label, fieldUnits: unit }
  const picked = selected?.index
  const cellDifference = picked === undefined ? undefined : delta?.[picked]

  return <section className="surface comparison-maps" aria-labelledby="comparison-maps-title">
    <div className="map-toolbar">
      <h2 id="comparison-maps-title"><Icon name="map" /> {s.title}</h2>
      {!status && <div className="map-tools">
        <label className="comparison-field">{common.mapQuantity}
          <select aria-label={common.mapQuantity} value={name} onChange={event => setName(event.currentTarget.value as FieldName)}>
            {outputs.map(output => <option key={output.name} value={output.name}>{common.fields[output.name]}</option>)}
          </select>
        </label>
        <div className="view-switch" role="group" aria-label={common.mapView}>
          <button type="button" aria-pressed={mode === 'plan'} onClick={() => setMode('plan')}><Icon name="grid" /> {common.plan}</button>
          <button type="button" aria-pressed={mode === 'relief'} onClick={() => setMode('relief')}><Icon name="relief" /> {common.relief}</button>
        </div>
      </div>}
    </div>
    {status ? <p className="comparison-note">{status}</p> : <>
      <div className="map-status comparison-map-status">
        <span>{s.calculated(a.study.model === 'swe_2d' ? workspace.shallowWater : workspace.softwareTest)}</span>
        <span>{grid.crs} · {common.cells(`${grid.columns} × ${grid.rows}`)}</span>
      </div>
      {divided && <p className="comparison-note">{divided} {s.divided}</p>}
      {resource.kind === 'loading' && <p className="comparison-note" role="status">{s.loading}</p>}
      {resource.kind === 'error' && <div className="comparison-note" role="alert">
        {say(resource.message)} <button type="button" className="button" onClick={refresh}>{s.retry}</button>
      </div>}
      <div className="comparison-map-grid">
        <Suspense fallback={<Message title={s.opening} loading />}>
          <div className="comparison-map-pane" data-testid="comparison-map-a" data-frame={frames ? index : undefined}>
            <h3>A · {a.study.name}<small>{common.quality[a.quality]}</small></h3>
            <div className="map-view"><StudioMap {...attrs} terrain={terrainA} field={frames?.[0].values ?? null}
              fieldKind={frames?.[0].fieldKind} cellStates={frames?.[0].cellStates} geometry={geometryA} applicability={masks[0]} /></div>
          </div>
          <div className="comparison-map-pane" data-testid="comparison-map-b" data-frame={frames ? index : undefined}>
            <h3>B · {b.study.name}<small>{common.quality[b.quality]}</small></h3>
            <div className="map-view"><StudioMap {...attrs} terrain={terrainB} field={frames?.[1].values ?? null}
              fieldKind={frames?.[1].fieldKind} cellStates={frames?.[1].cellStates} geometry={geometryB} applicability={masks[1]} /></div>
          </div>
          <div className="comparison-map-pane" data-testid="comparison-difference-map" data-frame={delta ? index : undefined}>
            <h3>{s.difference}</h3>
            {commonReason ? <div className="comparison-map-refusal"><Icon name="limits" />
              <strong>{withheld}</strong><p>{say(commonReason)}</p>
            </div> : <div className="map-view"><StudioMap {...attrs} terrain={terrainA} field={delta}
              fieldLabel={s.field(label)} fieldKind="scalar" applicability={bothMasks} /></div>}
          </div>
        </Suspense>
      </div>
      <div className="cell-reading comparison-cell" aria-live="polite">
        <Icon name="pin" />
        {selected ? <>
          <strong>{common.cell(selected.column + 1, selected.row + 1)}</strong>
          <span className="cell-coordinate">{common.position(number(selected.x), number(selected.y))}</span>
          <span>A <output data-testid="comparison-cell-a">{reading(frames?.[0].values[selected.index], unit)}</output></span>
          <span>B <output data-testid="comparison-cell-b">{reading(frames?.[1].values[selected.index], unit)}</output></span>
          <span>B − A <output data-testid="comparison-cell-difference">
            {Number.isFinite(cellDifference) ? reading(cellDifference, unit) : frames ? s.withheld : common.unavailable}
          </output></span>
          {frames && !commonReason && !Number.isFinite(cellDifference) && <span className="muted">
            {bothMasks.kind === 'registered' && bothMasks.excluded?.[selected.index] ? s.excluded
              : velocity ? s.needsWet : s.cannot}
          </span>}
        </> : <span>{s.pick}</span>}
      </div>
      {velocity && !commonReason && <p className="comparison-note">{s.wetOnly}</p>}
    </>}
    {time.count > 0 && <div className="comparison-timeline">
      <p className="comparison-time-label">{s.timeline(a.study.conditions.start_time_utc)}</p>
      <Timeline index={index} choose={choose} count={time.count} period={time.period}
        ready={!field || !sameGrid || resource.kind === 'ready'} archived />
    </div>}
  </section>
}

function reading(value: number | undefined, unit: string) {
  return value === undefined || !Number.isFinite(value) ? t().common.unavailable : `${exact(value)}${unit ? ` ${unit}` : ''}`
}
