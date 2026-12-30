import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import type { DraftMap } from '../prepare/Preparation.tsx'
import { studioGeometry } from '../prepare/geometry.ts'
import { modelLabels } from '../runs.ts'
import { DetailPanel, Diagnostics, detailSections } from './Details.tsx'
import type { DetailSection } from './Details.tsx'
import { Icon } from './Icon.tsx'
import { ApiError, archive, example, frame, manifest, savedStudy } from './api.ts'
import type { Archive, FieldName, Manifest, Study } from './api.ts'
import { fieldLabels, mapGrid, northFirst, number, range, terrainValues } from './grid.ts'
import { RunStatus } from './RunHistory.tsx'
import { screenFeatures } from './screens.ts'
import { Timeline } from './Timeline.tsx'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

const StudioMap = lazy(() => import('../map/StudioMap.tsx').then(module => ({ default: module.StudioMap })))

const Preparation = lazy(() => import('../prepare/Preparation.tsx').then(module => ({ default: module.Preparation })))

type Source = { kind: 'example' | 'study' | 'run' | 'terrain'; id: string }
type WorkspaceData = { study: Study; archive?: Archive } | { manifest: Manifest }
type Quantity = FieldName | 'terrain' | 'initial'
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
  if (run.state === 'completed' && run.warnings.length === 0) return null
  return <div className="run-notice" role="status">
    <Icon name="limits" />
    <span>{run.state !== 'completed'
      ? frames > 0 ? 'Partial results. The timeline ends at the last saved frame.' : 'This run has no saved field frames.'
      : `${run.warnings.length} ${run.warnings.length === 1 ? 'warning' : 'warnings'} in the run diagnostics.`}</span>
  </div>
}

function Breadcrumb({ kind }: { kind: Source['kind'] }) {
  return <nav className="breadcrumbs" aria-label="Breadcrumb">
    <a href={kind === 'run' ? '#/runs' : '#/'}>{kind === 'run' ? 'Run history' : 'Studies'}</a>
    <Icon name="chevron" /> <span>{kind === 'run' ? 'Recorded run' : kind === 'example' ? 'Example study' : 'Saved study'}</span>
  </nav>
}

function CellReading({ selected, quantity, field, terrain, unit, ready }: {
  selected: MapCell | null; quantity: Quantity; field: Float64Array | null; terrain: Float64Array; unit: string; ready: boolean
}) {
  const value = selected ? (quantity === 'terrain' ? terrain[selected.index] : field?.[selected.index]) : undefined
  const valid = value !== undefined && Number.isFinite(value)
  return <section className="cell-reading" aria-label="Selected grid cell" aria-live="polite">
    <Icon name="pin" />
    {selected ? <>
      <strong>Cell {selected.column + 1}, {selected.row + 1}</strong>
      <span className="cell-coordinate">E {number(selected.x)} m · N {number(selected.y)} m</span>
      <span className="cell-value">{ready ? valid ? `${number(value)}${unit ? ` ${unit}` : ''}` : 'Unavailable' : 'Loading frame…'}</span>
    </> : <span>Select a cell in the map to inspect its value.</span>}
  </section>
}

function MapWorkspace({ study, record, selection }: { study: Study; record?: Archive; selection?: DraftMap['selection'] }) {
  const [mode, setMode] = useState<'plan' | 'relief'>('plan')
  const [effectiveMode, setEffectiveMode] = useState<'plan' | 'relief'>('plan')
  const [localSelection, setLocal] = useState<MapCell | null>(null)
  const selected = selection ? selection.selected : localSelection
  const setSelected = selection ? selection.pick : setLocal
  const geometry = useMemo(() => studioGeometry(study.domain), [study.domain])
  const [index, setIndex] = useState(0)
  const grid = useMemo(() => mapGrid(study), [study])
  const terrain = useMemo(() => terrainValues(study), [study])
  const elevationRange = useMemo(() => range(terrain), [terrain])
  const initial = study.conditions.initial
  const initialDepth = useMemo(() => initial ? northFirst(study, initial.depth_m) : null, [initial, study])
  const archived = record !== undefined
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
  const unknownWetness = (fieldName === 'velocity_east' || fieldName === 'velocity_north') && !storedDepth
  const dryDepth = 'dry_depth' in study.numerics ? study.numerics.dry_depth : 0
  const loadFrame = useCallback(async (signal: AbortSignal) => {
    if (!fieldName || !archiveId) return null
    const cells = grid.columns * grid.rows
    const loadField = async (name: FieldName) => northFirst(study, await frame(archiveId, index, name, cells, signal))
    const [values, depth] = await Promise.all([
      loadField(fieldName),
      storedDepth && fieldName !== 'depth' ? loadField('depth') : null,
    ])
    return { values, depth: depth ?? (fieldName === 'depth' ? values : null) }
  }, [archiveId, fieldName, grid.columns, grid.rows, index, storedDepth, study])
  const { resource, refresh } = useResource(loadFrame)
  const frameData = resource.kind === 'ready' ? resource.value : null
  const field = quantity === 'initial' ? initialDepth : frameData?.values ?? null
  const depths = quantity === 'initial' ? initialDepth : frameData?.depth ?? null
  const mask = useMemo(() => depths && Uint8Array.from(depths, value => Number.isFinite(value) && value > dryDepth ? 1 : 0), [depths, dryDepth])
  const readingReady = !fieldName || resource.kind !== 'loading'
  const unit = output?.unit === '1' ? '' : output?.unit ?? 'm'
  const fieldLabel = output ? fieldLabels[output.name] : quantity === 'initial' ? 'Initial water depth' : 'Terrain elevation'
  const fieldKind = study.model === 'dummy' ? 'scalar' : quantity === 'initial' || quantity === 'depth' ? 'depth' : 'velocity'

  return <div className="map-workspace">
    <div className="map-toolbar">
      <h2><Icon name="map" /> <span>Map</span></h2>
      <div className="map-tools">
        <label className="quantity-select"><span id="map-quantity-label" className="visually-hidden">Map quantity</span>
          <Icon name="layers" /><select aria-labelledby="map-quantity-label" value={quantity} onChange={event => setQuantity(event.currentTarget.value as Quantity)}>
            <option value="terrain">Terrain elevation</option>
            {initialDepth && <option value="initial">Initial water depth</option>}
            {available.map(item => <option value={item.name} key={item.name}>{fieldLabels[item.name]}</option>)}
          </select>
        </label>
        <div className="view-switch" role="group" aria-label="Map view">
          <button type="button" aria-pressed={mode === 'plan'} onClick={() => setMode('plan')}><Icon name="grid" /> Plan</button>
          <button type="button" aria-pressed={mode === 'relief'} onClick={() => setMode('relief')}><Icon name="relief" /> Relief</button>
        </div>
      </div>
    </div>
    {record && <RunNotice archive={record} />}
    {unknownWetness && <div className="run-notice" role="status">
      <Icon name="limits" />
      <span>Depth was not saved. Wet and dry cells cannot be distinguished. The map shows terrain only.
        Select a cell to read its stored velocity.</span>
    </div>}
    <div className="map-view" role="region" aria-label={`${effectiveMode === 'plan' ? 'Plan' : 'Relief'} terrain viewport`}>
      <Suspense fallback={<Message title="Loading the map…" loading />}>
        <StudioMap grid={grid} terrain={terrain} field={unknownWetness ? null : field} wetMask={mask} mode={mode}
          geometry={geometry} cropPreview={selection?.crop}
          selectedCell={selected} onSelectCell={setSelected} fieldLabel={fieldLabel} fieldUnits={unit} fieldKind={fieldKind}
          onEffectiveModeChange={setEffectiveMode} />
      </Suspense>
      {fieldName && resource.kind === 'loading' && <div className="map-notice" role="status"><span className="spinner" /> Loading saved frame…</div>}
      {fieldName && resource.kind === 'error' && <div className="map-notice map-error" role="alert">
        <Icon name="limits" /><span>Could not load the saved field. {resource.message}</span>
        <button type="button" className="button" onClick={refresh}>Retry</button>
      </div>}
    </div>
    <div className="map-status">
      <span>{effectiveMode === 'plan' ? 'Top-down view' : 'Terrain view'} · {study.model === 'swe_2d' ? '2D shallow water' : 'Software test'}</span>
      <span>{quantity === 'initial' ? 'Prescribed input at 0 s' : unknownWetness ? 'Raw velocity readings only' : output ? 'Calculated field' : 'Terrain input'}</span>
      <span title="Horizontal coordinate reference system">{grid.crs}</span>
    </div>
    <CellReading selected={selected} terrain={terrain} quantity={quantity} field={field} unit={unit} ready={readingReady} />
    <Timeline index={index} choose={setIndex} count={count} period={period} ready={resource.kind === 'ready'} archived={archived} />
    {elevationRange && <div className="grid-status"><Icon name="grid" /> {grid.columns} × {grid.rows} cells
      <span>Terrain elevations {number(elevationRange[0])} to {number(elevationRange[1])} m</span></div>}
  </div>
}

function FullWorkspace({ source, study, archive: record }: { source: Source; study: Study; archive?: Archive }) {
  const [section, setSection] = useState<DetailSection>('overview')
  const [preparing, setPreparing] = useState(false)
  if (source.kind === 'terrain') return <Suspense fallback={<Message title="Opening preparation…" loading />}>
    <Preparation original={study} fromTerrain close={() => { window.location.hash = '#/' }} Map={MapWorkspace} />
  </Suspense>
  if (preparing) return <Suspense fallback={<Message title="Opening preparation…" loading />}>
    <Preparation original={study} close={() => setPreparing(false)} Map={MapWorkspace} />
  </Suspense>
  return <main id="main" className="study-page" data-catalogue={screenFeatures.study}>
    <div className="study-heading">
      <Breadcrumb kind={source.kind} />
      <div className="study-title-row">
        <div><h1>{study.name}</h1><p>{record ? <code>Run {record.manifest.run_id}</code> : modelLabels[study.model]}</p></div>
        <div className="workspace-actions">
          {record ? <RunStatus state={record.manifest.state} /> :
            <span className="text-chip"><Icon name="file" /> {source.kind === 'example' ? 'Example inputs' : 'Local study'}</span>}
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
    if (kind === 'example') return { study: await example(id, signal) }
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
