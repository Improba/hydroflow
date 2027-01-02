import type { ReactNode } from 'react'
import { isCode, t } from '../lang/index.ts'
import { boundaryType } from '../prepare/conditions-model.ts'
import { bedName, Provenance } from '../prepare/TerrainFacts.tsx'
import { bedText } from '../prepare/terrain.ts'
import '../prepare/terrain.css'
import { Icon } from './Icon.tsx'
import { EvidenceLinks } from './Evidence.tsx'
import { BridgeInput, ReyranAssumptions } from './ExampleInputs.tsx'
import type { Manifest, Study } from './api.ts'
import { reyranBed } from './example-studies.ts'
import { mapGrid, number } from './grid.ts'
import { RunStatus } from './RunHistory.tsx'
import { RunWarnings } from './RunWarnings.tsx'

export type DetailSection = 'overview' | 'terrain' | 'conditions' | 'outputs' | 'diagnostics'

export const detailSections: { id: DetailSection; icon: 'file' | 'map' | 'sliders' | 'layers' | 'signal' }[] = [
  { id: 'overview', icon: 'file' },
  { id: 'terrain', icon: 'map' },
  { id: 'conditions', icon: 'sliders' },
  { id: 'outputs', icon: 'layers' },
  { id: 'diagnostics', icon: 'signal' },
]

export function Facts({ items }: { items: [string, ReactNode][] }) {
  return <dl className="facts">{items.map(([name, value]) => <div key={name}><dt>{name}</dt><dd>{value}</dd></div>)}</dl>
}

function ReferenceNote() {
  return <p className="panel-note">{t().workspace.details.reference}</p>
}

function StudyDetails({ study, section }: { study: Study; section: Exclude<DetailSection, 'diagnostics'> }) {
  const { workspace: { details: s }, common } = t()
  const grid = mapGrid(study)
  const size = common.cells(`${number(grid.columns)} × ${number(grid.rows)}`)
  const datum = study.domain.vertical_datum
  const duration = `${number(study.conditions.duration_s)} s`
  switch (section) {
    case 'overview':
      return <><Facts items={[
        [s.model, common.models[study.model]],
        [s.grid, size],
        [s.cellSize, `${number(grid.cellWidth)} × ${number(grid.cellHeight)} m`],
        [s.duration, duration],
        [s.horizontalCrs, grid.crs],
        [s.datum, datum.kind === 'epsg' ? `EPSG:${datum.epsg}` : s.unknown],
      ]} /><ReferenceNote /></>
    case 'terrain':
      return <><Facts items={[
        [s.terrainInput, study.domain.terrain.kind === 'grid' ? s.elevationGrid : s.flat],
        [s.grid, size],
        [s.cellSize, `${number(grid.cellWidth)} × ${number(grid.cellHeight)} m`],
        [s.gridCrs, grid.crs],
        [s.west, `${number(grid.west)} m`],
        [s.south, `${number(grid.south)} m`],
        [s.datum, datum.kind === 'epsg' ? `EPSG:${datum.epsg}` : s.unknown],
      ]} /><ReferenceNote /></>
    case 'conditions': {
      const roughness = 'manning' in study.numerics ? study.numerics.manning : undefined
      return <>
        <Facts items={[
          [s.start, study.conditions.start_time_utc],
          [s.duration, duration],
          [s.segments, study.conditions.boundaries.length],
          [s.initial, study.conditions.initial ? s.prescribed : common.unavailable],
          [s.manning, roughness ? <>{number(roughness.default.n)} s/m<sup>1/3</sup></> : s.unspecified],
        ]} />
        {study.model === 'swe_2d' && <p className="panel-note">{s.manningNote}
          {roughness && <> <span className="roughness-source">{roughness.default.source}</span></>}</p>}
        <ul className="boundary-list" aria-label={s.conditions}>
          {study.conditions.boundaries.map(segment => <li key={`${segment.edge}-${segment.start_index}`}>
            <span>{common.segment(common.edges[segment.edge], segment.start_index + 1, segment.end_index_exclusive)}</span>
            <strong>{common.boundaries[boundaryType(segment.condition)]}</strong>
          </li>)}
        </ul>
      </>
    }
    case 'outputs':
      return <Facts items={[
        [s.interval, `${study.outputs.every_steps} ${study.model === 'dummy' ? s.steps : 's'}`],
        ...study.outputs.fields.map(field => [common.fields[field.name], field.unit === '1' ? s.dimensionless : field.unit] as [string, string]),
      ]} />
  }
}

export function Diagnostics({ manifest }: { manifest?: Manifest }) {
  const s = t().workspace.details
  if (!manifest) return <p className="panel-note">{s.noRun}</p>
  const data = manifest.diagnostics
  const outletWarnings = manifest.warnings.filter(warning => isCode(warning, 'outflow_backflow') || isCode(warning, 'outflow_approximate'))
  return <>
    <Facts items={[
      [s.execution, <RunStatus state={manifest.state} />],
      [s.warnings, manifest.warnings.length],
      ...(data ? [
        [s.simulated, `${number(data.elapsed_s)} s`],
        [s.timeSteps, number(data.step_count)],
        [s.residual, `${number(data.residual_m3)} m³`],
        [s.backflow, `${number(data.backflow_m3)} m³`],
        [s.minimum, `${number(data.min_depth_m)} m`],
      ] as [string, string][] : []),
    ]} />
    {data ? <p className="panel-note">{s.residualNote}</p>
      : <p className="panel-note">{s.noDiagnostics}</p>}
    <RunWarnings warnings={manifest.warnings} />
    {outletWarnings.length > 0 && <>
      <p className="panel-note">{s.backflowNote}</p>
      <details className="raw-run-warnings">
        <summary>{s.raw}</summary>
        <ul>{outletWarnings.map((warning, index) => <li key={`${index}-${warning}`}>{warning}</li>)}</ul>
      </details>
    </>}
  </>
}

export function DetailPanel({ study, manifest, section }: { study: Study; manifest?: Manifest; section: DetailSection }) {
  const { details: s, sections, runDiagnostics } = t().workspace
  const metadata = study.domain.terrain_metadata
  const reyran = reyranBed(study)
  const title = section === 'diagnostics' ? sections.diagnostics : s.properties
  return <aside className="inspector" aria-labelledby="inspector-title">
    <div className="pane-heading"><Icon name={section === 'diagnostics' ? 'signal' : 'sliders'} /><h2 id="inspector-title">{title}</h2></div>
    <div className="inspector-content">
      <ReyranAssumptions study={study} />
      {metadata && (!reyran || section === 'terrain') && <section className="details-block terrain-editor"
        aria-label={reyran ? s.provenance : s.bed}>
        {!reyran && <><h3>{bedName(metadata.bed)}</h3><p className="panel-note">{bedText(metadata.bed)}</p></>}
        {section === 'terrain' && <Provenance entries={metadata.provenance ?? []} artefact={metadata.artefact_sha256} />}
      </section>}
      <section className="details-block" aria-label={sections[section]}>
        <h3>{section === 'diagnostics' ? s.runState : sections[section]}</h3>
        {section === 'diagnostics' ? <Diagnostics manifest={manifest} /> : <StudyDetails study={study} section={section} />}
      </section>
      {(section === 'overview' || section === 'conditions') && <BridgeInput study={study} />}
      {manifest && section !== 'diagnostics' && <section className="details-block" aria-label={s.summary}>
        <h3>{runDiagnostics}</h3><Diagnostics manifest={manifest} />
      </section>}
      {study.model === 'swe_2d' && <EvidenceLinks />}
    </div>
  </aside>
}
