import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import { exact, say, t } from '../lang/index.ts'
import type { MapCell } from '../map/StudioMap.tsx'
import { mapApplicability } from '../map/exclusions.ts'
import type { DraftMap } from '../prepare/Preparation.tsx'
import { useObservations } from '../results/observations.ts'
import { Readings } from '../results/Readings.tsx'
import { depthStates, extentValues, loadPeak, peakCellStates, speedValues } from '../results/fields.ts'
import { CopyVariant } from './CopyVariant.tsx'
import { DetailPanel, Diagnostics, detailSections } from './Details.tsx'
import type { DetailSection } from './Details.tsx'
import { openExample } from './example-studies.ts'
import { Icon } from './Icon.tsx'
import { ApiError, archive, frame, manifest, savedStudy } from './api.ts'
import type { Archive, FieldName, Manifest, Study } from './api.ts'
import { dividedNote, mapGrid, northFirst, number, range, terrainValues } from './grid.ts'
import { RunStatus } from './RunHistory.tsx'
import { RunExports } from './RunExports.tsx'
import { comparisonHref, screenFeatures } from './screens.ts'
import { Timeline } from './Timeline.tsx'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

const StudioMap = lazy(() => import('../map/StudioMap.tsx').then(module => ({ default: module.StudioMap })))

const Preparation = lazy(() => import('../prepare/Preparation.tsx').then(module => ({ default: module.Preparation })))

type Source = { kind: 'example' | 'study' | 'run'; id: string; view?: 'diagnostics' }
type WorkspaceData = { study: Study; archive?: Archive } | { manifest: Manifest }
type Quantity = FieldName | 'terrain' | 'initial' | 'extent' | 'speed' | 'peak_depth' | 'peak_speed'
type Derived = 'extent' | 'speed' | 'peak_depth' | 'peak_speed'
type GridOutput = Study['outputs']['fields'][number]

function StudyTree({ name, section, choose }: { name: string; section: DetailSection; choose: (section: DetailSection) => void }) {
  const s = t().workspace
  return <aside className="study-tree" aria-labelledby="study-tree-title">
    <div className="pane-heading"><Icon name="folder" /><h2 id="study-tree-title">{s.tree}</h2></div>
    <div className="tree-content">
      <div className="tree-root"><Icon name="layers" /><strong>{name}</strong></div>
      <ul className="tree-branches">{detailSections.map(item => <li key={item.id}>
        <button type="button" className="tree-item" aria-current={section === item.id ? 'true' : undefined}
          onClick={() => choose(item.id)}><Icon name={item.icon} /> {s.sections[item.id]}</button>
      </li>)}</ul>
    </div>
    <div className="tree-footer"><a href="#/runs"><Icon name="archive" /> {s.localHistory} <Icon name="chevron" /></a></div>
  </aside>
}

function RunNotice({ archive: record }: { archive: Archive }) {
  const { manifest: run, frame_count: frames } = record
  const s = t().workspace
  return <div className="reading-quality" data-testid="reading-quality" data-quality={record.quality} role="status">
    <strong>{t().common.quality[record.quality]}</strong>
    <span>{frames ? s.frames(frames, number(frames), number((frames - 1) * record.period_s)) : s.noFrames}</span>
    {record.quality !== 'complete' && <span>{s.incomplete}</span>}
    {run.warnings.length > 0 && <span>{s.warnings(run.warnings.length)}</span>}
  </div>
}

function Breadcrumb({ kind }: { kind: Source['kind'] }) {
  const s = t().workspace
  return <nav className="breadcrumbs" aria-label={s.breadcrumb}>
    <a href={kind === 'run' ? '#/runs' : '#/'}>{kind === 'run' ? s.runHistory : s.studies}</a>
    <Icon name="chevron" /> <span>{s.kinds[kind]}</span>
  </nav>
}

function CellReading({ selected, quantity, field, terrain, unit, ready, state, excluded }: {
  state?: number | undefined
  excluded: boolean
  selected: MapCell | null; quantity: Quantity; field: Float64Array | null; terrain: Float64Array; unit: string; ready: boolean
}) {
  const { workspace: s, common } = t()
  const value = selected ? (quantity === 'terrain' ? terrain[selected.index] : field?.[selected.index]) : undefined
  const valid = value !== undefined && Number.isFinite(value)
  const reading = !valid ? s.missing : quantity === 'extent' ? value ? s.wet : s.dry
    : `${number(value)}${unit ? ` ${unit}` : ''}`
  return <section className="cell-reading" aria-label={s.selectedCell} aria-live="polite">
    <Icon name="pin" />
    {selected ? <>
      <strong>{common.cell(selected.column + 1, selected.row + 1)}</strong>
      <span className="cell-coordinate">{common.position(number(selected.x), number(selected.y))}</span>
      <span className="cell-value">{ready ? reading : s.loadingFrame}</span>
      {excluded && <span className="cell-excluded">{s.excluded}</span>}
      {state === peakCellStates.dry && <span>{s.allDry}</span>}
      {state === peakCellStates.unknown && <span>{s.unknownWetness}</span>}
    </> : <span>{s.selectCell}</span>}
  </section>
}

function MapWorkspace({ study, record, selection }: { study: Study; record?: Archive; selection?: DraftMap['selection'] }) {
  const { workspace: s, common } = t()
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
  const [quantity, setQuantity] = useState<Quantity>(() => record && study.outputs.hazard ? 'peak_depth' : available.find(output => output.name === 'depth')?.name
    ?? available[0]?.name ?? (initialDepth ? 'initial' : 'terrain'))
  const output: GridOutput | undefined = available.find(item => item.name === quantity)
  const fieldName = output?.name
  const archiveId = record?.manifest.run_id
  const storedDepth = available.some(item => item.name === 'depth')
  const derived = quantity in common.derived ? quantity as Derived : undefined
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
  const fieldLabel = derived ? common.derived[derived] : output ? common.fields[output.name]
    : quantity === 'initial' ? s.initialDepth : s.terrain
  const fieldKind = study.model === 'dummy' ? 'scalar' : quantity === 'extent' ? 'extent'
    : quantity === 'speed' || quantity === 'peak_speed' ? 'speed'
    : quantity === 'initial' || quantity === 'depth' || quantity === 'peak_depth' ? 'depth' : 'velocity'

  const divided = dividedNote(study)

  return <div className="map-workspace">
    <div className="map-toolbar">
      <h2><Icon name="map" /> <span>{common.map}</span></h2>
      <div className="map-tools">
        <label className="quantity-select"><span id="map-quantity-label" className="visually-hidden">{common.mapQuantity}</span>
          <Icon name="layers" /><select aria-labelledby="map-quantity-label" value={quantity} onChange={event => setQuantity(event.currentTarget.value as Quantity)}>
            <option value="terrain">{s.terrain}</option>
            {initialDepth && <option value="initial">{s.initialDepth}</option>}
            {available.map(item => <option value={item.name} key={item.name}>{common.fields[item.name]}</option>)}
            {obs.enabled && <>
              {hasSpeed && <option value="speed">{common.derived.speed}</option>}
              {storedDepth && <option value="extent">{common.derived.extent}</option>}
              <option value="peak_depth">{common.derived.peak_depth}</option>
              <option value="peak_speed">{common.derived.peak_speed}</option>
            </>}
          </select>
        </label>
        <div className="view-switch" role="group" aria-label={common.mapView}>
          <button type="button" aria-pressed={mode === 'plan'} onClick={() => setMode('plan')}><Icon name="grid" /> {common.plan}</button>
          <button type="button" aria-pressed={mode === 'relief'} onClick={() => setMode('relief')}><Icon name="relief" /> {common.relief}</button>
        </div>
      </div>
    </div>
    {record && <RunNotice archive={record} />}
    {meta && <div role="status" className="run-notice" data-testid="peak-interval">
      {meta.sampled_frame_count ? s.sampled(exact(meta.period_s), exact(meta.first_elapsed_s ?? 0), exact(meta.last_elapsed_s ?? 0))
        : s.noSamples}
    </div>}
    {unknownWetness && <div className="run-notice" role="status">
      <Icon name="limits" />
      <span>{s.depthNotSaved}</span>
    </div>}
    <div className="map-view" role="region" aria-label={s.viewport[effectiveMode]}>
      <Suspense fallback={<Message title={s.loadingMap} loading />}>
        <StudioMap grid={grid} terrain={terrain} field={unknownWetness ? null : field} cellStates={states} mode={mode}
          geometry={geometry} cropPreview={selection?.crop} applicability={applicability}
          selectedCell={selected} onSelectCell={setSelected} fieldLabel={fieldLabel} fieldUnits={unit} fieldKind={fieldKind}
          onEffectiveModeChange={setEffectiveMode} />
      </Suspense>
      {spatial && resource.kind === 'loading' && <div className="map-notice" role="status"><span className="spinner" /> {s.loadingSaved}</div>}
      {spatial && resource.kind === 'error' && <div className="map-notice map-error" role="alert">
        <Icon name="limits" /><span>{s.fieldFailed} {say(resource.message)}</span>
        <button type="button" className="button" onClick={refresh}>{t().common.retry}</button>
      </div>}
    </div>
    {divided && spatial && <div className="run-notice" role="status" data-testid="divided-note">{divided}</div>}
    <div className="map-status">
      <span>{effectiveMode === 'plan' ? s.topDown : s.terrainView} · {study.model === 'swe_2d' ? s.shallowWater : s.softwareTest}</span>
      <span>{quantity === 'initial' ? s.prescribed : unknownWetness ? s.rawVelocity : spatial ? s.calculated : s.terrainInput}</span>
      <span title={s.crs}>{grid.crs}</span>
    </div>
    <CellReading selected={selected} terrain={terrain} quantity={quantity} field={field} unit={unit} ready={readingReady}
      excluded={!!(selected && applicability?.kind === 'registered' && applicability.excluded?.[selected.index])}
      state={peak && selected ? states?.[selected.index] : undefined} />
    <Timeline index={index} choose={setIndex} count={count} period={period} ready={resource.kind === 'ready'} archived={archived} />
    {record && obs.enabled && <Readings obs={obs} archive={record} index={index} choose={setIndex} />}
    {elevationRange && <div className="grid-status"><Icon name="grid" /> {common.cells(`${grid.columns} × ${grid.rows}`)}
      <span>{s.elevations(number(elevationRange[0]), number(elevationRange[1]))}</span></div>}
  </div>
}

function FullWorkspace({ source, study, archive: record }: { source: Source; study: Study; archive?: Archive }) {
  const s = t().workspace
  const [section, setSection] = useState<DetailSection>(source.view ?? 'overview')
  const [preparing, setPreparing] = useState(false)
  if (preparing) return <Suspense fallback={<Message title={s.openingPreparation} loading />}>
    <Preparation original={study} close={() => setPreparing(false)} Map={MapWorkspace} />
  </Suspense>
  return <main id="main" className="study-page" data-catalogue={record?.study.model === 'swe_2d' ? screenFeatures.results : screenFeatures.study}>
    <div className="study-heading">
      <Breadcrumb kind={source.kind} />
      <div className="study-title-row">
        <div><h1>{study.name}</h1><p>{record ? <code>{s.run} {record.manifest.run_id}</code> : t().common.models[study.model]}</p></div>
        <div className="workspace-actions">
          {record ? <RunStatus state={record.manifest.state} /> :
            <span className="text-chip"><Icon name="file" /> {source.kind === 'example' ? s.exampleInputs : s.localStudy}</span>}
          <CopyVariant study={study} />
          {record && <>
            <a className="button" href={comparisonHref(record.manifest.run_id)}>{s.compareRun}</a>
            <RunExports record={record} />
          </>}
          {!record && study.model === 'swe_2d' && <button className="button primary"
            onClick={() => setPreparing(true)}><Icon name="sliders" /> {s.prepare}</button>}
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
  const s = t().workspace
  return <main id="main" className="wide-frame archive-page" data-catalogue={screenFeatures.runs}>
    <Breadcrumb kind="run" />
    <div className="section-heading page-heading">
      <div><h1>{s.record}</h1><p><code>{run.run_id}</code></p></div>
      <button type="button" className="button" onClick={refresh}><Icon name="refresh" /> {t().common.refresh}</button>
    </div>
    <section className="surface manifest-only" aria-labelledby="run-details-title">
      <div className="panel-heading"><h2 id="run-details-title">{s.runDiagnostics}</h2><RunStatus state={run.state} /></div>
      <div><p className="panel-note">{s.notPublished}</p><Diagnostics manifest={run} /></div>
    </section>
  </main>
}

export function Workspace({ source }: { source: Source }) {
  const s = t().workspace
  const { kind, id } = source
  const load = useCallback(async (signal: AbortSignal): Promise<WorkspaceData> => {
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
    <section className="surface" aria-label={s.loadingStatus}>
      {resource.kind === 'loading' ? <Message title={kind === 'run' ? s.openingRun : s.openingStudy} loading /> :
        <Message title={kind === 'run' ? s.runFailed : s.studyFailed} error>
          <p>{say(resource.message)}</p><button type="button" className="button" onClick={refresh}>{t().common.retry}</button>
        </Message>}
    </section>
  </main>
}
