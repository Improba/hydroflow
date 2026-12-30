import { useCallback, useState } from 'react'
import type { ReactNode } from 'react'
import { modelLabels } from '../runs.ts'
import { Icon } from './Icon.tsx'
import { evidence } from './api.ts'
import type { EvidenceDocument, Manifest, Study } from './api.ts'
import { mapGrid, number } from './grid.ts'
import { RunStatus } from './RunHistory.tsx'
import { Dialog, Message } from './ui.tsx'
import { useResource } from './useResource.ts'

export type DetailSection = 'overview' | 'terrain' | 'conditions' | 'outputs' | 'diagnostics'

export const detailSections: { id: DetailSection; label: string; icon: 'file' | 'map' | 'sliders' | 'layers' | 'signal' }[] = [
  { id: 'overview', label: 'Overview', icon: 'file' },
  { id: 'terrain', label: 'Terrain & grid', icon: 'map' },
  { id: 'conditions', label: 'Flow conditions', icon: 'sliders' },
  { id: 'outputs', label: 'Output fields', icon: 'layers' },
  { id: 'diagnostics', label: 'Diagnostics', icon: 'signal' },
]

export function Facts({ items }: { items: [string, ReactNode][] }) {
  return <dl className="facts">{items.map(([name, value]) => <div key={name}><dt>{name}</dt><dd>{value}</dd></div>)}</dl>
}

function StudyDetails({ study, section }: { study: Study; section: Exclude<DetailSection, 'diagnostics'> }) {
  const grid = mapGrid(study)
  const datum = study.domain.vertical_datum
  const duration = `${number(study.conditions.duration_s)} s`
  switch (section) {
    case 'overview':
      return <Facts items={[
        ['Model', modelLabels[study.model]],
        ['Grid', `${number(grid.columns)} × ${number(grid.rows)} cells`],
        ['Cell size', `${number(grid.cellWidth)} × ${number(grid.cellHeight)} m`],
        ['Duration', duration],
        ['Horizontal CRS', grid.crs],
        ['Vertical datum', datum.kind === 'epsg' ? `EPSG:${datum.epsg}` : 'Unknown'],
      ]} />
    case 'terrain':
      return <Facts items={[
        ['Terrain input', study.domain.terrain.kind === 'grid' ? 'Elevation grid' : 'Synthetic flat terrain'],
        ['Grid', `${number(grid.columns)} × ${number(grid.rows)} cells`],
        ['Cell size', `${number(grid.cellWidth)} × ${number(grid.cellHeight)} m`],
        ['Grid CRS', grid.crs],
        ['West boundary', `${number(grid.west)} m`],
        ['South boundary', `${number(grid.south)} m`],
        ['Vertical datum', datum.kind === 'epsg' ? `EPSG:${datum.epsg}` : 'Unknown'],
      ]} />
    case 'conditions': {
      const roughness = 'manning' in study.numerics ? study.numerics.manning : undefined
      return <>
        <Facts items={[
          ['Start (UTC)', study.conditions.start_time_utc],
          ['Duration', duration],
          ['Boundary segments', study.conditions.boundaries.length],
          ['Initial state', study.conditions.initial ? 'Prescribed depth and discharge' : 'Unavailable'],
          ['Manning n', roughness ? `${number(roughness.default.n)} s/m⅓` : 'Unavailable'],
        ]} />
        {roughness && <p className="panel-note">{roughness.default.source}</p>}
        <ul className="boundary-list" aria-label="Boundary conditions">
          {study.conditions.boundaries.map(segment => <li key={`${segment.edge}-${segment.start_index}`}>
            <span>{segment.edge} · cells {segment.start_index + 1}–{segment.end_index_exclusive}</span>
            <strong>{segment.condition.kind === 'hydraulic' ? Object.keys(segment.condition.value)[0]?.replaceAll('_', ' ') : segment.condition.kind}</strong>
          </li>)}
        </ul>
      </>
    }
    case 'outputs':
      return <Facts items={[
        ['Storage interval', `${study.outputs.every_steps} ${study.model === 'dummy' ? 'steps' : 's'}`],
        ...study.outputs.fields.map(field => [field.name.replaceAll('_', ' '), field.unit === '1' ? 'Dimensionless' : field.unit] as [string, string]),
      ]} />
  }
}

export function Diagnostics({ manifest }: { manifest?: Manifest }) {
  if (!manifest) return <p className="panel-note">Diagnostics are available when you open a recorded run.</p>
  const data = manifest.diagnostics
  return <>
    <Facts items={[
      ['Execution', <RunStatus state={manifest.state} />],
      ['Recorded warnings', manifest.warnings.length],
      ...(data ? [
        ['Simulated time', `${number(data.elapsed_s)} s`],
        ['Time steps', number(data.step_count)],
        ['Volume residual', `${number(data.residual_m3)} m³`],
        ['Minimum depth', `${number(data.min_depth_m)} m`],
      ] as [string, string][] : []),
    ]} />
    {!data && <p className="panel-note">This manifest provides no hydraulic diagnostics.</p>}
    {manifest.warnings.length > 0 && <ul className="warning-list">{manifest.warnings.map((warning, index) =>
      <li key={`${index}-${warning}`}><Icon name="limits" /><span>{warning}</span></li>)}</ul>}
  </>
}

const documentTitles: Record<EvidenceDocument, string> = {
  sheet: '2D model sheet', limits: 'Model limits', matrix: 'Validation matrix', report: 'Validation report',
}

function EvidenceViewer({ active, close }: { active: EvidenceDocument; close: () => void }) {
  const load = useCallback((signal: AbortSignal) => evidence(active, signal), [active])
  const { resource, refresh } = useResource(load)
  return <Dialog title={documentTitles[active]} close={close}>
    <div className="dialog-body evidence-body">
      {resource.kind === 'loading' && <Message title="Loading model evidence…" loading />}
      {resource.kind === 'error' && <Message title="Could not load evidence" error><p>{resource.message}</p>
        <button type="button" className="button" onClick={refresh}>Retry</button></Message>}
      {resource.kind === 'ready' && <>
        <p className="doc-source">{resource.value.source}</p>
        {resource.value.content.split(/\r?\n\s*\r?\n/).map((block, index) => {
          const heading = /^#{1,6} (.*)$/.exec(block.trim())
          return heading ? <h3 key={index}>{heading[1]}</h3> : <pre key={index}>{block}</pre>
        })}
      </>}
    </div>
  </Dialog>
}

export function EvidenceLinks() {
  const [active, setActive] = useState<EvidenceDocument | null>(null)
  return <section className="evidence-links" aria-labelledby="evidence-heading">
    <h3 id="evidence-heading">Model evidence</h3>
    {(Object.keys(documentTitles) as EvidenceDocument[]).map(document => (
      <button type="button" key={document} onClick={() => setActive(document)}>
        <Icon name="file" /> {documentTitles[document]} <Icon name="chevron" />
      </button>
    ))}
    {active && <EvidenceViewer active={active} close={() => setActive(null)} />}
  </section>
}

export function DetailPanel({ study, manifest, section }: { study: Study; manifest?: Manifest; section: DetailSection }) {
  const title = section === 'diagnostics' ? 'Diagnostics' : 'Properties'
  return <aside className="inspector" aria-labelledby="inspector-title">
    <div className="pane-heading"><Icon name={section === 'diagnostics' ? 'signal' : 'sliders'} /><h2 id="inspector-title">{title}</h2></div>
    <div className="inspector-content">
      <section className="details-block" aria-label={detailSections.find(item => item.id === section)?.label}>
        <h3>{section === 'diagnostics' ? 'Run state' : detailSections.find(item => item.id === section)?.label}</h3>
        {section === 'diagnostics' ? <Diagnostics manifest={manifest} /> : <StudyDetails study={study} section={section} />}
      </section>
      {manifest && section !== 'diagnostics' && <section className="details-block" aria-label="Diagnostic summary">
        <h3>Run diagnostics</h3><Diagnostics manifest={manifest} />
      </section>}
      {study.model === 'swe_2d' && <EvidenceLinks />}
    </div>
  </aside>
}
