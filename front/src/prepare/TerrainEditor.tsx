import { useEffect, useId, useMemo, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import { errorMessage } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { BedFields, bedName, readBedForm, TerrainFactsPanel } from './TerrainFacts.tsx'
import { TerrainIgn, TerrainImport } from './TerrainSources.tsx'
import { bedText, replaceTerrain, studyTerrainFacts } from './terrain.ts'
import type { TerrainCandidate } from './terrain.ts'
import './terrain.css'

type EditorProps = {
  study: Study
  change: (next: Study) => void
  locked: boolean
  empty?: boolean
  onPendingChange?: (pending: boolean) => void
}

function CurrentBed({ study, change, locked, pending }: Omit<EditorProps, 'onPendingChange'> & { pending: (value: boolean) => void }) {
  const metadata = study.domain.terrain_metadata
  const bed = metadata?.bed
  const registeredSurface = metadata?.provenance?.some(source => source.source_url?.startsWith('https://data.geopf.fr/wms-r?'))
  const allowBathymetry = study.domain.terrain.kind === 'grid' && (!registeredSurface || bed?.kind === 'bathymetry')
  const [editing, setEditing] = useState(false)
  const [problem, setProblem] = useState('')
  const effectId = useId()
  const editButton = useRef<HTMLButtonElement>(null)
  const end = () => {
    setEditing(false)
    setProblem('')
    pending(false)
    requestAnimationFrame(() => editButton.current?.focus())
  }
  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    if (locked) return
    try {
      const bed = readBedForm(new FormData(event.currentTarget))
      change({ ...study, domain: { ...study.domain, terrain_metadata: { ...metadata, bed } } })
      end()
    } catch (error) {
      setProblem(errorMessage(error))
    }
  }
  return <section className="terrain-bed" aria-label="Current bed declaration">
    <strong>{bedName(bed)}</strong>
    {bed && <p>{bedText(bed)}</p>}
    <p className="bed-effect" id={effectId}>
      A declaration keeps the current elevations. To load a new grid, use Replace terrain.
    </p>
    {!editing ? <button className="button" type="button" ref={editButton} disabled={locked} aria-describedby={effectId}
      onClick={() => { setEditing(true); pending(true) }}>{bed ? 'Edit bed declaration' : 'Declare bed'}</button> :
      <form onSubmit={submit}>
        <fieldset className="terrain-fields" disabled={locked} aria-label="Edit bed declaration">
          <BedFields initial={bed} allowBathymetry={allowBathymetry} />
          {problem && <p className="editor-error" role="alert">{problem}</p>}
          <div className="terrain-actions">
            <button type="submit" className="button primary">Save bed declaration</button>
            <button type="button" className="button" onClick={end}>Discard bed edits</button>
          </div>
        </fieldset>
      </form>}
  </section>
}

function Confirmation({ candidate, study, locked, empty, apply, back }: {
  candidate: TerrainCandidate; study: Study; locked: boolean; empty: boolean; apply: () => void; back: () => void
}) {
  const heading = useRef<HTMLHeadingElement>(null)
  const manning = 'manning' in study.numerics ? study.numerics.manning : undefined
  const bed = candidate.domain.terrain_metadata?.bed
  useEffect(() => { heading.current?.focus() }, [])
  return <section className="terrain-confirm">
    <h4 tabIndex={-1} ref={heading}>{empty ? 'Confirm terrain grid' : 'Confirm replacement grid'}</h4>
    <TerrainFactsPanel facts={candidate.facts} />
    <p><strong>{bedName(bed)}</strong> {bedText(bed)}</p>
    <div className="terrain-caution">
      <strong>{empty ? 'Initial settings for this grid' : 'Applying this grid resets spatial inputs'}</strong>
      <ul>
        {study.model === 'swe_2d' && <li>Initial water and discharge start at zero everywhere. Edit the dry, still start in Flow conditions.</li>}
        <li>{empty ? 'All four edges start as walls until you set site-specific boundaries in Flow conditions.'
          : 'All four edges start as walls because the new site’s boundary conditions must be defined again.'}</li>
        {!empty && manning && manning.zones.length > 0 && <li>Grid-specific Manning zones are cleared. The study’s default roughness applies uniformly.</li>}
        {empty ? <li>Add observations in Domain &amp; probes once the grid is ready.</li>
          : <li>Previous probes and sections are cleared. Place observations on the replacement grid.</li>}
      </ul>
    </div>
    <div className="terrain-actions">
      <button type="button" className="button primary" disabled={locked} onClick={apply}>{empty ? 'Use terrain grid' : 'Replace study terrain'}</button>
      <button type="button" className="button" onClick={back}>Back to source</button>
    </div>
  </section>
}

export function TerrainEditor({ study, change, locked, empty = false, onPendingChange }: EditorProps) {
  const [pendingBed, setPendingBed] = useState(false)
  const [pendingReplacement, setPendingReplacement] = useState(false)
  const [key, setKey] = useState(0)
  const [candidate, setCandidate] = useState<TerrainCandidate | null>(null)
  const [applied, setApplied] = useState<TerrainCandidate | null>(null)
  const [work, setWork] = useState('')
  const [problem, setProblem] = useState('')
  const [notice, setNotice] = useState('')
  const active = useRef<AbortController | null>(null)
  const facts = useMemo(() => {
    if (empty) return null
    return applied?.domain.terrain === study.domain.terrain ? applied.facts : studyTerrainFacts(study.domain)
  }, [applied, empty, study.domain])
  const bedLocked = locked || pendingReplacement
  const sourcesLocked = locked || pendingBed || work !== ''
  const pending = pendingBed || pendingReplacement

  useEffect(() => {
    onPendingChange?.(pending)
    return () => onPendingChange?.(false)
  }, [onPendingChange, pending])
  useEffect(() => () => active.current?.abort(), [])

  const run = (message: string, operation: (signal: AbortSignal, progress: (message: string) => void) => Promise<void>) => {
    if (locked || pendingBed || active.current) return
    const controller = new AbortController()
    active.current = controller
    setPendingReplacement(true)
    setProblem('')
    setNotice('')
    setWork(message)
    void operation(controller.signal, progress => { if (!controller.signal.aborted) setWork(progress) })
      .catch(error => { if (!controller.signal.aborted) setProblem(errorMessage(error)) })
      .finally(() => {
        if (active.current === controller) {
          active.current = null
          setWork('')
        }
      })
  }

  const discard = () => {
    active.current?.abort()
    active.current = null
    setWork('')
    setProblem('')
    setNotice('')
    setCandidate(null)
    setPendingReplacement(false)
    setKey(value => value + 1)
  }

  const apply = () => {
    if (locked || !candidate) return
    change(replaceTerrain(study, candidate.domain))
    setApplied(candidate)
    discard()
    setNotice(empty ? 'Terrain added. Review the domain and flow conditions before running.'
      : 'Study terrain replaced. Review domain and flow conditions before running.')
  }

  const sources = { disabled: sourcesLocked, run, prepare: setCandidate, dirty: () => setPendingReplacement(true) }
  const sourceHeading = empty ? 'Add terrain' : 'Replace terrain'
  return <div className="terrain-editor">
    {facts && <section className="editor-group terrain-current" aria-label="Current study terrain">
      <h3>{study.domain.terrain.kind === 'synthetic_flat' ? 'Synthetic terrain' : 'Current study terrain'}</h3>
      <TerrainFactsPanel facts={facts} />
      <CurrentBed study={study} change={change} locked={bedLocked} pending={setPendingBed} />
    </section>}
    <section className="editor-group terrain-replace" aria-label={sourceHeading}>
      <h3>{sourceHeading}</h3>
      {pendingBed && <p className="editor-note terrain-start" role="status">
        Save or discard the bed edits before importing terrain.
      </p>}
      {empty && !candidate && <p className="editor-note terrain-start">Import a local GeoTIFF or ZIP, or choose a registered IGN area using Lambert-93 bounds. The map appears after you add the terrain grid.</p>}
      <div key={key} className="terrain-source-options" hidden={!!candidate}>
        <TerrainImport {...sources} empty={empty} />
        <TerrainIgn {...sources} />
      </div>
      {candidate && <Confirmation candidate={candidate} study={study} locked={locked} empty={empty} apply={apply}
        back={() => setCandidate(null)} />}
      {work && <p className="terrain-progress" role="status"><span className="spinner" />{work}</p>}
      {notice && <p className="editor-note" role="status">{notice}</p>}
      {problem && <p className="editor-error" role="alert">{problem}</p>}
      {pendingReplacement && <button className="button terrain-discard" type="button" onClick={discard}>{empty ? 'Discard terrain selection' : 'Discard replacement'}</button>}
    </section>
  </div>
}
