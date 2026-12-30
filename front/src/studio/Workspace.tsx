import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import { mapApplicability } from '../map/exclusions.ts'
import type { DraftMap } from '../prepare/Preparation.tsx'
import { qualityLabels } from '../prepare/run-api.ts'
import { useObservations } from '../results/observations.ts'
import type { Observations } from '../results/observations.ts'
import type { Peak } from '../results/types.ts'
import { savedDepthText } from '../results/peak-depth.ts'
import { EvidenceViewer } from './Evidence.tsx'
import { Readings } from '../results/Readings.tsx'
import { depthStates, extentValues, loadPeak, peakCellStates, speedValues } from '../results/fields.ts'
import { modelLabels } from '../runs.ts'
import { CopyVariant } from './CopyVariant.tsx'
import { DetailPanel, Diagnostics, detailSections } from './Details.tsx'
import type { DetailSection } from './Details.tsx'
import { openExample } from './example-studies.ts'
import { Icon } from './Icon.tsx'
import { ApiError, archive, example, frame, manifest, savedStudy } from './api.ts'
import type { Archive, EvidenceDocument, FieldName, Manifest, Study } from './api.ts'
import { fieldLabels, mapGrid, northFirst, number, range, terrainValues } from './grid.ts'
import { RunStatus } from './RunHistory.tsx'
import { RunExports } from './RunExports.tsx'
import { comparisonHref, screenFeatures } from './screens.ts'
import { Timeline } from './Timeline.tsx'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

const StudioMap = lazy(() => import('../map/StudioMap.tsx').then(module => ({ default: module.StudioMap })))

const Preparation = lazy(() => import('../prepare/Preparation.tsx').then(module => ({ default: module.Preparation })))

type Source = { kind: 'example' | 'study' | 'run' | 'terrain'; id: string; view?: 'diagnostics' }
type WorkspaceData = { study: Study; archive?: Archive } | { manifest: Manifest }
type Quantity = FieldName | 'terrain' | 'initial' | 'extent' | 'speed' | 'peak_depth' | 'peak_speed'
const derivedLabels = { extent: 'Inundation extent', speed: 'Speed', peak_depth: 'Peak depth', peak_speed: 'Peak speed' }
type GridOutput = Study['outputs']['fields'][number]

function StudyTree({ name, section, choose }: { name: string; section: DetailSection; choose: (section: DetailSection) => void }) {
  return <aside className="study-tree" aria-labelledby="study-tree-title">
    <div className="pane-heading"><Icon name="folder" /><h2 id="study-tree-title">Study tree</h2></div>
    <div className="tree-content">
      <div className="tree-root"><Icon name="layers" /><strong>{name}</strong></div>
      <ul className="tree-branches">{detailSections.map(item => <li key={item.id}>
        <button type="button" className="tree-item" aria-current={section === item.id ? 'true' : undefined}
          onClick={() => choose(item.id)}><Icon name={item.icon} /> {item.label}</button>
      </li>)}</ul>
    </div>
    <div className="tree-footer"><a href="#/runs"><Icon name="archive" /> Local run history <Icon name="chevron" /></a></div>
  </aside>
}

function RunNotice({ archive: record }: { archive: Archive }) {
  const { manifest: run, frame_count: frames } = record
  const [active, setActive] = useState<EvidenceDocument | null>(null)
  return <div className="reading-quality" data-testid="reading-quality" data-quality={record.quality} role="status">
    <strong>{record.quality === 'complete' ? 'Run completed' : qualityLabels[record.quality]}</strong>
    <span>{frames ? `${number(frames)} saved frames · 0 to ${number((frames - 1) * record.period_s)} s` : 'No saved field frames'}</span>
    {record.quality === 'unconverged' && run.diagnostics && <span>
      The solver reached its step limit after {number(run.diagnostics.step_count)} steps.
      Do not use these results as a completed calculation.
    </span>}
    {record.quality !== 'complete' && <span>Incomplete record · Check diagnostics before interpretation.</span>}
    {record.study.model === 'swe_2d' && <span className="run-research">
      Research model · Flood prediction outside validated scope.
      <button type="button" onClick={() => setActive('limits')}>Model evidence and limits</button>
    </span>}
    {active && <EvidenceViewer active={active} close={() => setActive(null)} open={setActive} />}
    {run.warnings.length > 0 && <span>{run.warnings.length} {run.warnings.length === 1 ? 'warning' : 'warnings'} in the run diagnostics.</span>}
  </div>
}

function Breadcrumb({ kind }: { kind: Source['kind'] }) {
  return <nav className="breadcrumbs" aria-label="Breadcrumb">
    <a href={kind === 'run' ? '#/runs' : '#/'}>{kind === 'run' ? 'Run history' : 'Studies'}</a>
    <Icon name="chevron" /> <span>{kind === 'run' ? 'Recorded run' : kind === 'example' ? 'Example study' : 'Saved study'}</span>
  </nav>
}

type CellDepthPeak = { peak: NonNullable<Peak>; unit: string; allDry: boolean } | { message: string }

function savedCellDepthPeak(record: Archive, row: number, column: number,
  series: Observations['series']): CellDepthPeak {
  const { grid } = record.study.domain
  const storedRow = grid.row_order === 'north_to_south' ? row : grid.rows - row - 1
  if (!series || series.data.kind !== 'point' || series.source.run_id !== record.manifest.run_id ||
      series.data.cell?.row !== storedRow || series.data.cell.column !== column) {
    return { message: 'Unavailable for this cell' }
  }
  const { source, data } = series
  if (data.applicability.status === 'excluded') return { message: 'Withheld for excluded location' }
  if (data.applicability.status !== 'outside_mask') return { message: 'Location unverified' }
  const { frame_count: count, period_s: period } = record
  if (source.quality !== 'complete' || source.stored_frames !== count || source.scheduled_frames !== count ||
      source.period_s !== period || source.interval?.first_elapsed_s !== 0 ||
      source.interval.last_elapsed_s !== (count - 1) * period || data.samples.length !== count ||
      data.samples.some((sample, index) => sample.frame_index !== index || sample.elapsed_s !== index * period ||
        sample.depth_m === null || !Number.isFinite(sample.depth_m) || sample.depth_m < 0 || sample.wetness === 'missing')) {
    return { message: 'Incomplete saved depth coverage' }
  }
  const peak = data.peaks.depth
  const sample = peak && data.samples[peak.frame_index]
  if (!peak || !sample || sample.depth_m !== peak.value || sample.elapsed_s !== peak.elapsed_s) {
    return { message: 'Unavailable for this cell' }
  }
  return { peak, unit: data.units.depth, allDry: data.samples.every(sample => sample.wetness !== 'wet') }
}

function CellReading({ selected, quantity, field, terrain, unit, ready, state, excluded, peakLimit, recordedDepth }: {
  peakLimit: string
  recordedDepth?: { elapsed: number; peak: CellDepthPeak }
  state?: number | undefined
  excluded: boolean
  selected: MapCell | null; quantity: Quantity; field: Float64Array | null; terrain: Float64Array; unit: string; ready: boolean
}) {
  const savedPeak = recordedDepth?.peak
  const value = selected ? (quantity === 'terrain' ? terrain[selected.index] : field?.[selected.index]) : undefined
  const valid = value !== undefined && Number.isFinite(value)
  const reading = !valid ? 'Missing' : quantity === 'extent' ? value ? 'Wet' : 'Dry'
    : `${number(value)}${unit ? ` ${unit}` : ''}`
  return <section className="cell-reading" aria-label="Selected grid cell" aria-live="polite">
    <Icon name="pin" />
    {selected ? <>
      <strong>Cell {selected.column + 1}, {selected.row + 1}</strong>
      <span className="cell-coordinate">E {number(selected.x)} m · N {number(selected.y)} m</span>
      {recordedDepth && savedPeak ? <div className="cell-depth-readings">
        <div className="cell-depth-reading" data-testid="cell-frame-depth">
          <strong>Frame water depth at {number(recordedDepth.elapsed)} s</strong>
          <span className="cell-value">{ready ? reading : 'Loading frame…'}</span>
          {ready && valid && state === peakCellStates.dry && <span>{value === 0 ? 'Dry' : 'Thin film'}</span>}
        </div>
        <div className="cell-depth-reading" data-testid="cell-saved-peak-depth">
          <strong>Saved peak water depth</strong>
          {'message' in savedPeak ? <span>{savedPeak.message}</span> : <>
            <span className="cell-peak-value" data-value={savedPeak.peak.value} data-elapsed={savedPeak.peak.elapsed_s}>
              {savedDepthText(savedPeak.peak, savedPeak.unit, 'rounded')}
            </span>
            {savedPeak.allDry && <span>All saved samples dry</span>}
          </>}
        </div>
      </div> : ready && valid && peakLimit ? <span className="cell-peak-limit" data-testid="cell-peak-limit">
        <strong>Diagnostic only</strong> · <span className="cell-value">{reading}</span> · {peakLimit}. Do not compare.
      </span> : <span className="cell-value">{ready ? reading : 'Loading frame…'}</span>}
      {excluded && !(peakLimit && valid && ready) && <span className="cell-excluded">In registered exclusion</span>}
      {!recordedDepth && state === peakCellStates.dry && <span>All saved samples dry</span>}
      {state === peakCellStates.unknown && <span>Wetness unknown</span>}
    </> : <span>Select a cell in the map to inspect its value.</span>}
  </section>
}

function MapWorkspace({ study, record, selection }: { study: Study; record?: Archive; selection?: DraftMap['selection'] }) {
  const [mode, setMode] = useState<'plan' | 'relief'>('plan')
  const [effectiveMode, setEffectiveMode] = useState<'plan' | 'relief'>('plan')
  const obs = useObservations(study, record)
  const selected = selection ? selection.selected : obs.selected
  const setSelected = selection ? selection.pick : obs.pick
  const geometry = obs.geometry
  const [index, setIndex] = useState(0)
  const grid = useMemo(() => mapGrid(study), [study])
  const terrain = useMemo(() => terrainValues(study), [study])
  const elevationRange = useMemo(() => range(terrain), [terrain])
  const initial = study.conditions.initial
  const initialDepth = useMemo(() => initial ? northFirst(study, initial.depth_m) : null, [initial, study])
  const archived = record !== undefined
  const applicability = useMemo(() => archived && study.model === 'swe_2d' ? mapApplicability(study) : undefined, [archived, study])
  const count = record?.frame_count ?? (initialDepth ? 1 : 0)
  const period = record?.period_s ?? 0
  const gridOutputs = study.outputs.fields.filter(output => output.dimensions.kind === 'horizontal_grid')
  const available = archived && count > 0 ? gridOutputs : []
  const [quantity, setQuantity] = useState<Quantity>(() => available.find(output => output.name === 'depth')?.name
    ?? available[0]?.name ?? (initialDepth ? 'initial' : 'terrain'))
  const output: GridOutput | undefined = available.find(item => item.name === quantity)
  const fieldName = output?.name
  const archiveId = record?.manifest.run_id
  const storedDepth = available.some(item => item.name === 'depth')
  const derived = quantity in derivedLabels ? quantity as keyof typeof derivedLabels : undefined
  const hasSpeed = available.some(item => item.name === 'velocity_east') && available.some(item => item.name === 'velocity_north')
  const peak = quantity === 'peak_depth' ? 'depth' : quantity === 'peak_speed' ? 'speed' : null
  const timedIndex = peak ? 0 : index
  const dryDepth = 'dry_depth' in study.numerics ? study.numerics.dry_depth : 0
  const loadFrame = useCallback(async (signal: AbortSignal) => {
    if (!archiveId) return null
    if (peak) return loadPeak(archiveId, peak, study.domain.grid, signal)
    if (!fieldName && !derived) return null
    const cells = grid.columns * grid.rows
    const read = async (name: FieldName) => northFirst(study, await frame(archiveId, timedIndex, name, cells, signal))
    const [main, north, water] = await Promise.all([
      fieldName ? read(fieldName) : derived === 'speed' ? read('velocity_east') : null,
      derived === 'speed' ? read('velocity_north') : null,
      storedDepth && fieldName !== 'depth' ? read('depth') : null,
    ])
    const depth = fieldName === 'depth' ? main : water
    const values = derived === 'extent' && depth ? extentValues(depth, dryDepth)
      : main && north ? speedValues(main, north) : main
    return { values, states: depth ? depthStates(depth, dryDepth) : null, metadata: null }
  }, [archiveId, fieldName, derived, peak, dryDepth, grid.columns, grid.rows, timedIndex, storedDepth, study])
  const { resource, refresh } = useResource(loadFrame)
  const frameData = resource.kind === 'ready' ? resource.value : null
  const meta = frameData?.metadata
  const field = quantity === 'initial' ? initialDepth : frameData?.values ?? null
  const states = useMemo(() => quantity === 'initial' && initialDepth
    ? depthStates(initialDepth, dryDepth) : frameData?.states ?? null, [initialDepth, quantity, dryDepth, frameData])
  const unknownWetness = !storedDepth && (quantity === 'speed' || (quantity === 'peak_speed' && hasSpeed)
    || fieldName === 'velocity_east' || fieldName === 'velocity_north')
  const spatial = !!fieldName || !!derived
  const readingReady = !spatial || resource.kind !== 'loading'
  const unit = derived ? derived === 'extent' ? '' : derived === 'peak_depth' ? 'm' : 'm/s'
    : output?.unit === '1' ? '' : output?.unit ?? 'm'
  const fieldLabel = derived ? derivedLabels[derived] : output ? fieldLabels[output.name]
    : quantity === 'initial' ? 'Initial water depth' : 'Terrain elevation'
  const fieldKind = study.model === 'dummy' ? 'scalar' : quantity === 'extent' ? 'extent'
    : quantity === 'speed' || quantity === 'peak_speed' ? 'speed'
    : quantity === 'initial' || quantity === 'depth' || quantity === 'peak_depth' ? 'depth' : 'velocity'

  const excluded = !!(selected && applicability?.kind === 'registered' && applicability.excluded?.[selected.index])
  const peakLimit = peak && meta ? [
    excluded ? 'Excluded cell' : applicability?.kind !== 'registered' ? 'Unverified location' : '',
    record?.quality !== 'complete' || meta.quality !== 'complete' || meta.sampled_frame_count !== meta.expected_frame_count
      ? 'Incomplete record' : '',
  ].filter(Boolean).join(' · ') : ''
  const selectedRow = selected?.row
  const selectedColumn = selected?.column
  const pointTarget = obs.target?.target === 'point' || obs.target?.target === 'probe'
  const cellDepthPeak = useMemo((): CellDepthPeak | undefined => {
    if (!record || !obs.enabled || quantity !== 'depth' || selectedRow === undefined || selectedColumn === undefined) return
    if (record.quality !== 'complete') return { message: 'Unavailable for an incomplete run' }
    if (excluded) return { message: 'Withheld for excluded cell' }
    if (applicability?.kind !== 'registered') return { message: 'Exclusion mask unverified' }
    if (pointTarget && obs.resource.kind === 'loading') return { message: 'Reading saved depth…' }
    return savedCellDepthPeak(record, selectedRow, selectedColumn, obs.series)
  }, [record, obs.enabled, quantity, selectedRow, selectedColumn, excluded, applicability, pointTarget, obs.resource.kind, obs.series])

  return <div className="map-workspace">
    <div className="map-toolbar">
      <h2><Icon name="map" /> <span>Map</span></h2>
      <div className="map-tools">
        <label className="quantity-select"><span id="map-quantity-label" className="visually-hidden">Map quantity</span>
          <Icon name="layers" /><select aria-labelledby="map-quantity-label" value={quantity} onChange={event => setQuantity(event.currentTarget.value as Quantity)}>
            <option value="terrain">Terrain elevation</option>
            {initialDepth && <option value="initial">Initial water depth</option>}
            {available.map(item => <option value={item.name} key={item.name}>{fieldLabels[item.name]}</option>)}
            {obs.enabled && <>
              {hasSpeed && <option value="speed">Speed</option>}
              {storedDepth && <option value="extent">Inundation extent</option>}
              <option value="peak_depth">Peak depth</option>
              <option value="peak_speed">Peak speed</option>
            </>}
          </select>
        </label>
        <div className="view-switch" role="group" aria-label="Map view">
          <button type="button" aria-pressed={mode === 'plan'} onClick={() => setMode('plan')}><Icon name="grid" /> Plan</button>
          <button type="button" aria-pressed={mode === 'relief'} onClick={() => setMode('relief')}><Icon name="relief" /> Relief</button>
        </div>
      </div>
    </div>
    {record && <RunNotice archive={record} />}
    {meta && <div role="status" className="run-notice" data-testid="peak-interval">
      {meta.sampled_frame_count === 1 && meta.first_elapsed_s === 0
        ? `Only the initial frame was saved · 0 to 0 s. Scheduled every ${meta.period_s} s. No later maximum is available.`
        : meta.sampled_frame_count ? `Sampled every ${meta.period_s} s · ${meta.first_elapsed_s} to ${meta.last_elapsed_s} s. Maximum over saved frames. Timeline controls plots only.`
        : 'No saved samples for this quantity. All map values are missing.'}
    </div>}
    {unknownWetness && <div className="run-notice" role="status">
      <Icon name="limits" />
      <span>Depth was not saved. Wet and dry cells cannot be distinguished. The map shows terrain only.
        Select a cell to read its stored velocity.</span>
    </div>}
    <div className="map-view" role="region" aria-label={`${effectiveMode === 'plan' ? 'Plan' : 'Relief'} terrain viewport`}>
      <Suspense fallback={<Message title="Loading the map…" loading />}>
        <StudioMap grid={grid} terrain={terrain} field={unknownWetness ? null : field} cellStates={states} mode={mode}
          geometry={geometry} cropPreview={selection?.crop} applicability={applicability}
          selectedCell={selected} onSelectCell={setSelected} fieldLabel={fieldLabel} fieldUnits={unit} fieldKind={fieldKind}
          onEffectiveModeChange={setEffectiveMode} />
      </Suspense>
      {spatial && resource.kind === 'loading' && <div className="map-notice" role="status"><span className="spinner" /> Loading saved frame…</div>}
      {spatial && resource.kind === 'error' && <div className="map-notice map-error" role="alert">
        <Icon name="limits" /><span>Could not load the saved field. {resource.message}</span>
        <button type="button" className="button" onClick={refresh}>Retry</button>
      </div>}
    </div>
    <div className="map-status">
      <span>{effectiveMode === 'plan' ? 'Top-down view' : 'Terrain view'} · {study.model === 'swe_2d' ? '2D shallow water' : 'Software test'}</span>
      <span>{quantity === 'initial' ? 'Prescribed input at 0 s' : unknownWetness ? 'Raw velocity readings only' : spatial ? 'Calculated field' : 'Terrain input'}</span>
      <span title="Horizontal coordinate reference system">{grid.crs}</span>
    </div>
    <CellReading selected={selected} terrain={terrain} quantity={quantity} field={field} unit={unit} ready={readingReady}
      excluded={excluded} peakLimit={peakLimit} recordedDepth={cellDepthPeak && { elapsed: index * period, peak: cellDepthPeak }}
      state={(peak || cellDepthPeak) && selected ? states?.[selected.index] : undefined} />
    <Timeline index={index} choose={setIndex} count={count} period={period} ready={resource.kind === 'ready'} archived={archived} />
    {record && obs.enabled && <Readings obs={obs} archive={record} index={index} choose={setIndex} />}
    {elevationRange && <div className="grid-status"><Icon name="grid" /> {grid.columns} × {grid.rows} cells
      <span>Terrain elevations {number(elevationRange[0])} to {number(elevationRange[1])} m</span></div>}
  </div>
}

function FullWorkspace({ source, study, archive: record }: { source: Source; study: Study; archive?: Archive }) {
  const [section, setSection] = useState<DetailSection>(source.view ?? 'overview')
  const [preparing, setPreparing] = useState(false)
  if (source.kind === 'terrain') return <Suspense fallback={<Message title="Opening preparation…" loading />}>
    <Preparation original={study} fromTerrain close={() => { window.location.hash = '#/' }} Map={MapWorkspace} />
  </Suspense>
  if (preparing) return <Suspense fallback={<Message title="Opening preparation…" loading />}>
    <Preparation original={study} close={() => setPreparing(false)} Map={MapWorkspace} />
  </Suspense>
  return <main id="main" className="study-page" data-catalogue={record?.study.model === 'swe_2d' ? screenFeatures.results : screenFeatures.study}>
    <div className="study-heading">
      <Breadcrumb kind={source.kind} />
      <div className="study-title-row">
        <div><h1>{study.name}</h1><p>{record ? <code>Run {record.manifest.run_id}</code> : modelLabels[study.model]}</p></div>
        <div className="workspace-actions">
          {record ? <RunStatus state={record.manifest.state} /> :
            <span className="text-chip"><Icon name="file" /> {source.kind === 'example' ? 'Example inputs' : 'Local study'}</span>}
          <CopyVariant study={study} />
          {record && <>
            <a className="button" href={comparisonHref(record.manifest.run_id)}>Compare run</a>
            <RunExports record={record} />
          </>}
          {!record && study.model === 'swe_2d' && <button className="button primary"
            onClick={() => setPreparing(true)}><Icon name="sliders" /> Prepare study</button>}
        </div>
      </div>
    </div>
    <div className="instrument">
      <StudyTree name={study.name} section={section} choose={setSection} />
      <MapWorkspace study={study} record={record} />
      <DetailPanel study={study} manifest={record?.manifest} section={section} />
    </div>
  </main>
}

function ManifestOnly({ run, refresh }: { run: Manifest; refresh: () => void }) {
  return <main id="main" className="wide-frame archive-page" data-catalogue={screenFeatures.runs}>
    <Breadcrumb kind="run" />
    <div className="section-heading page-heading">
      <div><h1>Run record</h1><p><code>{run.run_id}</code></p></div>
      <button type="button" className="button" onClick={refresh}><Icon name="refresh" /> Refresh</button>
    </div>
    <section className="surface manifest-only" aria-labelledby="run-details-title">
      <div className="panel-heading"><h2 id="run-details-title">Run diagnostics</h2><RunStatus state={run.state} /></div>
      <div><p className="panel-note">The local archive has no published study and fields available for this run.</p><Diagnostics manifest={run} /></div>
    </section>
  </main>
}

export function Workspace({ source }: { source: Source }) {
  const { kind, id } = source
  const load = useCallback(async (signal: AbortSignal): Promise<WorkspaceData> => {
    if (kind === 'terrain') {
      const defaults = await example('lake-at-rest', signal)
      return { study: { ...defaults, name: 'New terrain study' } }
    }
    if (kind === 'example') return { study: await openExample(id, signal) }
    if (kind === 'study') return { study: (await savedStudy(id, signal)).study }
    try {
      const record = await archive(id, signal)
      return { study: record.study, archive: record }
    } catch (error) {
      if (!(error instanceof ApiError) || ![404, 409].includes(error.status)) throw error
      return { manifest: await manifest(id, signal) }
    }
  }, [id, kind])
  const { resource, refresh } = useResource(load)
  if (resource.kind === 'ready') {
    if ('study' in resource.value) return <FullWorkspace source={source} {...resource.value} />
    return <ManifestOnly run={resource.value.manifest} refresh={refresh} />
  }
  return <main id="main" className="wide-frame archive-page" data-catalogue={screenFeatures.study}>
    <Breadcrumb kind={kind} />
    <section className="surface" aria-label="Study loading status">
      {resource.kind === 'loading' ? <Message title={kind === 'run' ? 'Opening local run…' : 'Opening study…'} loading /> :
        <Message title={kind === 'run' ? 'Could not open run' : 'Could not open study'} error>
          <p>{resource.message}</p><button type="button" className="button" onClick={refresh}>Retry</button>
        </Message>}
    </section>
  </main>
}
