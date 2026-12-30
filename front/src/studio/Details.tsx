import type { ReactNode } from 'react'
import { boundaryType, boundaryTypes, edgeNames } from '../prepare/conditions-model.ts'
import { bedName, Provenance } from '../prepare/TerrainFacts.tsx'
import { bedText } from '../prepare/terrain.ts'
import '../prepare/terrain.css'
import { modelLabels } from '../runs.ts'
import { Icon } from './Icon.tsx'
import { EvidenceLinks } from './Evidence.tsx'
import { BridgeInput, ReyranAssumptions } from './ExampleInputs.tsx'
import type { Manifest, Study } from './api.ts'
import { reyranBed } from './example-studies.ts'
import { fieldLabels, mapGrid, number } from './grid.ts'
import { RunStatus } from './RunHistory.tsx'
import { RunWarnings } from './RunWarnings.tsx'
import { describeOutletWarning } from './run-warnings.ts'

export type DetailSection = 'overview' | 'terrain' | 'conditions' | 'outputs' | 'diagnostics'

export const detailSections: { id: DetailSection; label: string; icon: 'file' | 'map' | 'sliders' | 'layers' | 'signal' }[] = [
  { id: 'overview', label: 'Overview', icon: 'file' },
  { id: 'terrain', label: 'Terrain & bed', icon: 'map' },
  { id: 'conditions', label: 'Flow conditions', icon: 'sliders' },
  { id: 'outputs', label: 'Output fields', icon: 'layers' },
  { id: 'diagnostics', label: 'Diagnostics', icon: 'signal' },
]

export function Facts({ items }: { items: [string, ReactNode][] }) {
  return <dl className="facts">{items.map(([name, value]) => <div key={name}><dt>{name}</dt><dd>{value}</dd></div>)}</dl>
}

function ReferenceNote() {
  return <p className="panel-note">The coordinate reference system (CRS) places the grid on the map. An EPSG code identifies the system. The vertical datum sets the reference for elevations.</p>
}

function StudyDetails({ study, section }: { study: Study; section: Exclude<DetailSection, 'diagnostics'> }) {
  const grid = mapGrid(study)
  const datum = study.domain.vertical_datum
  const duration = `${number(study.conditions.duration_s)} s`
  switch (section) {
    case 'overview':
      return <><Facts items={[
        ['Model', modelLabels[study.model]],
        ['Grid', `${number(grid.columns)} × ${number(grid.rows)} cells`],
        ['Cell size', `${number(grid.cellWidth)} × ${number(grid.cellHeight)} m`],
        ['Duration', duration],
        ['Horizontal CRS', grid.crs],
        ['Vertical datum', datum.kind === 'epsg' ? `EPSG:${datum.epsg}` : 'Unknown'],
      ]} /><ReferenceNote /></>
    case 'terrain':
      return <><Facts items={[
        ['Terrain input', study.domain.terrain.kind === 'grid' ? 'Elevation grid' : 'Synthetic flat terrain'],
        ['Grid', `${number(grid.columns)} × ${number(grid.rows)} cells`],
        ['Cell size', `${number(grid.cellWidth)} × ${number(grid.cellHeight)} m`],
        ['Grid CRS', grid.crs],
        ['West boundary', `${number(grid.west)} m`],
        ['South boundary', `${number(grid.south)} m`],
        ['Vertical datum', datum.kind === 'epsg' ? `EPSG:${datum.epsg}` : 'Unknown'],
      ]} /><ReferenceNote /></>
    case 'conditions': {
      const roughness = 'manning' in study.numerics ? study.numerics.manning : undefined
      return <>
        <Facts items={[
          ['Start (UTC)', study.conditions.start_time_utc],
          ['Duration', duration],
          ['Boundary segments', study.conditions.boundaries.length],
          ['Initial state', study.conditions.initial ? 'Prescribed depth and discharge' : 'Unavailable'],
          ['Manning n', roughness ? <>{number(roughness.default.n)} s/m<sup>1/3</sup></> : 'Unspecified'],
        ]} />
        {study.model === 'swe_2d' && <p className="panel-note">Manning n describes how much the bed resists flow.
          {roughness && <> <span className="roughness-source">{roughness.default.source}</span></>}</p>}
        <ul className="boundary-list" aria-label="Boundary conditions">
          {study.conditions.boundaries.map(segment => <li key={`${segment.edge}-${segment.start_index}`}>
            <span>{edgeNames[segment.edge]} · cells {segment.start_index + 1}–{segment.end_index_exclusive}</span>
            <strong>{boundaryTypes[boundaryType(segment.condition)]}</strong>
          </li>)}
        </ul>
      </>
    }
    case 'outputs':
      return <Facts items={[
        ['Storage interval', `${study.outputs.every_steps} ${study.model === 'dummy' ? 'steps' : 's'}`],
        ...study.outputs.fields.map(field => [fieldLabels[field.name], field.unit === '1' ? 'Dimensionless' : field.unit] as [string, string]),
      ]} />
  }
}

export function Diagnostics({ manifest }: { manifest?: Manifest }) {
  if (!manifest) return <p className="panel-note">Diagnostics are available when you open a recorded run.</p>
  const data = manifest.diagnostics
  const outletWarnings = manifest.warnings.filter(warning => describeOutletWarning(warning) !== null)
  return <>
    <Facts items={[
      ['Execution', <RunStatus state={manifest.state} />],
      ['Recorded warnings', manifest.warnings.length],
      ...(data ? [
        ['Simulated time', `${number(data.elapsed_s)} s`],
        ['Time steps', number(data.step_count)],
        ['Volume residual', `${number(data.residual_m3)} m³`],
        ['Backflow through free outlets', `${number(data.backflow_m3)} m³`],
        ['Minimum depth', `${number(data.min_depth_m)} m`],
      ] as [string, string][] : []),
    ]} />
    {data ? <p className="panel-note">Volume residual measures the change in stored water minus net inflow. It checks the overall water balance.</p>
      : <p className="panel-note">This manifest provides no hydraulic diagnostics.</p>}
    <RunWarnings warnings={manifest.warnings} />
    {outletWarnings.length > 0 && <>
      <p className="panel-note">Backflow is the volume that entered through free outlets. It is included in total inflow.
        Review the free-outflow segments under Flow conditions and test how a different downstream condition affects the result.</p>
      <details className="raw-run-warnings">
        <summary>Raw warning messages</summary>
        <ul>{outletWarnings.map((warning, index) => <li key={`${index}-${warning}`}>{warning}</li>)}</ul>
      </details>
    </>}
  </>
}

export function DetailPanel({ study, manifest, section }: { study: Study; manifest?: Manifest; section: DetailSection }) {
  const metadata = study.domain.terrain_metadata
  const reyran = reyranBed(study)
  const title = section === 'diagnostics' ? 'Diagnostics' : 'Properties'
  return <aside className="inspector" aria-labelledby="inspector-title">
    <div className="pane-heading"><Icon name={section === 'diagnostics' ? 'signal' : 'sliders'} /><h2 id="inspector-title">{title}</h2></div>
    <div className="inspector-content">
      <ReyranAssumptions study={study} />
      {metadata && (!reyran || section === 'terrain') && <section className="details-block terrain-editor"
        aria-label={reyran ? 'Terrain provenance' : 'Riverbed declaration'}>
        {!reyran && <>
          <h3>Bed elevation source</h3>
          <div className="panel-note">
            <strong>{bedName(metadata.bed)}</strong>
            <p>{bedText(metadata.bed)}</p>
          </div>
        </>}
        {section === 'terrain' && <Provenance entries={metadata.provenance ?? []} artefact={metadata.artefact_sha256} />}
      </section>}
      <section className="details-block" aria-label={detailSections.find(item => item.id === section)?.label}>
        <h3>{section === 'diagnostics' ? 'Run state' : detailSections.find(item => item.id === section)?.label}</h3>
        {section === 'diagnostics' ? <Diagnostics manifest={manifest} /> : <StudyDetails study={study} section={section} />}
      </section>
      {(section === 'overview' || section === 'conditions') && <BridgeInput study={study} />}
      {manifest && section !== 'diagnostics' && <section className="details-block" aria-label="Diagnostic summary">
        <h3>Run diagnostics</h3><Diagnostics manifest={manifest} />
      </section>}
      {study.model === 'swe_2d' && <EvidenceLinks />}
    </div>
  </aside>
}
