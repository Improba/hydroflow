import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import type { MapCell, MapMode } from '../map/StudioMap.tsx'
import type { MapApplicability } from '../map/exclusions.ts'
import { studioGeometry } from '../prepare/geometry.ts'
import { qualityLabels } from '../prepare/run-api.ts'
import type { FieldName } from '../studio/api.ts'
import { dividedNote, fieldLabels, mapGrid, number, terrainValues } from '../studio/grid.ts'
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
  const commonReason = blocked || maskReason(masks) || (velocity && differentDry ? 'Dry depth thresholds differ.' : '')
  const delta = useMemo(() => ready && !commonReason && bothMasks.kind === 'registered' && frames
    ? fieldDifference(frames, bothMasks.excluded, velocity) : null, [ready, commonReason, bothMasks, frames, velocity])
  const label = field ? fieldLabels[field.name] : ''
  const unit = field?.unit === '1' ? '' : field?.unit ?? ''
  const status = !sameGrid ? 'The runs use different grids or reference systems.'
    : !field ? 'The runs have no matching saved grid quantities.'
    : time.count === 0 ? 'The runs have no shared saved times.' : ''
  const divided = dividedNote(a.study) ?? dividedNote(b.study)
  const attrs = { grid, selectedCell: selected, onSelectCell: select, mode, fieldLabel: label, fieldUnits: unit }
  const picked = selected?.index
  const cellDifference = picked === undefined ? undefined : delta?.[picked]

  return <section className="surface comparison-maps" aria-labelledby="comparison-maps-title">
    <div className="map-toolbar">
      <h2 id="comparison-maps-title"><Icon name="map" /> Comparison maps</h2>
      {!status && <div className="map-tools">
        <label className="comparison-field">Map quantity
          <select aria-label="Map quantity" value={name} onChange={event => setName(event.currentTarget.value as FieldName)}>
            {outputs.map(output => <option key={output.name} value={output.name}>{fieldLabels[output.name]}</option>)}
          </select>
        </label>
        <div className="view-switch" role="group" aria-label="Map view">
          <button type="button" aria-pressed={mode === 'plan'} onClick={() => setMode('plan')}><Icon name="grid" /> Plan</button>
          <button type="button" aria-pressed={mode === 'relief'} onClick={() => setMode('relief')}><Icon name="relief" /> Relief</button>
        </div>
      </div>}
    </div>
    {status ? <p className="comparison-note">{status}</p> : <>
      <div className="map-status comparison-map-status">
        <span>{a.study.model === 'swe_2d' ? '2D shallow water · Calculated fields' : 'Software test · Calculated fields'}</span>
        <span>{grid.crs} · {grid.columns} × {grid.rows} cells</span>
      </div>
      {divided && <p className="comparison-note">{divided} A difference between fine cells is not seen.</p>}
      {resource.kind === 'loading' && <p className="comparison-note" role="status">Loading shared frame…</p>}
      {resource.kind === 'error' && <div className="comparison-note" role="alert">
        {resource.message} <button type="button" className="button" onClick={refresh}>Retry frame</button>
      </div>}
      <div className="comparison-map-grid">
        <Suspense fallback={<Message title="Opening maps…" loading />}>
          <div className="comparison-map-pane" data-testid="comparison-map-a" data-frame={frames ? index : undefined}>
            <h3>A · {a.study.name}<small>{qualityLabels[a.quality]}</small></h3>
            <div className="map-view"><StudioMap {...attrs} terrain={terrainA} field={frames?.[0].values ?? null}
              fieldKind={frames?.[0].fieldKind} cellStates={frames?.[0].cellStates} geometry={geometryA} applicability={masks[0]} /></div>
          </div>
          <div className="comparison-map-pane" data-testid="comparison-map-b" data-frame={frames ? index : undefined}>
            <h3>B · {b.study.name}<small>{qualityLabels[b.quality]}</small></h3>
            <div className="map-view"><StudioMap {...attrs} terrain={terrainB} field={frames?.[1].values ?? null}
              fieldKind={frames?.[1].fieldKind} cellStates={frames?.[1].cellStates} geometry={geometryB} applicability={masks[1]} /></div>
          </div>
          <div className="comparison-map-pane" data-testid="comparison-difference-map" data-frame={delta ? index : undefined}>
            <h3>Difference · B − A</h3>
            {commonReason ? <div className="comparison-map-refusal"><Icon name="limits" />
              <strong>Differences withheld.</strong><p>{commonReason}</p>
            </div> : <div className="map-view"><StudioMap {...attrs} terrain={terrainA} field={delta}
              fieldLabel={`${label} difference · B − A`} fieldKind="scalar" applicability={bothMasks} /></div>}
          </div>
        </Suspense>
      </div>
      <div className="cell-reading comparison-cell" aria-live="polite">
        <Icon name="pin" />
        {selected ? <>
          <strong>Cell {selected.column + 1}, {selected.row + 1}</strong>
          <span className="cell-coordinate">E {number(selected.x)} m · N {number(selected.y)} m</span>
          <span>A <output data-testid="comparison-cell-a">{reading(frames?.[0].values[selected.index], unit)}</output></span>
          <span>B <output data-testid="comparison-cell-b">{reading(frames?.[1].values[selected.index], unit)}</output></span>
          <span>B − A <output data-testid="comparison-cell-difference">
            {Number.isFinite(cellDifference) ? reading(cellDifference, unit) : frames ? 'Withheld' : 'Unavailable'}
          </output></span>
          {frames && !commonReason && !Number.isFinite(cellDifference) && <span className="muted">
            {bothMasks.kind === 'registered' && bothMasks.excluded?.[selected.index] ? 'Cell excluded in A or B.'
              : velocity ? 'Velocity requires verified wet cells in both runs.' : 'The saved values cannot be differenced.'}
          </span>}
        </> : <span>Pick a cell on any map or use the arrow keys to inspect both runs.</span>}
      </div>
      {velocity && !commonReason && <p className="comparison-note">Velocity differences require wet cells in both runs.</p>}
    </>}
    {time.count > 0 && <div className="comparison-timeline">
      <p className="comparison-time-label">Shared timeline · {a.study.conditions.start_time_utc} · Exact saved times</p>
      <Timeline index={index} choose={choose} count={time.count} period={time.period}
        ready={!field || !sameGrid || resource.kind === 'ready'} archived />
    </div>}
  </section>
}

function reading(value: number | undefined, unit: string) {
  return value === undefined || !Number.isFinite(value) ? 'Unavailable' : `${value}${unit ? ` ${unit}` : ''}`
}
