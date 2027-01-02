import { useEffect, useMemo, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import { message, say, t } from '../lang/index.ts'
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
  onPendingChange?: (pending: boolean) => void
}

function CurrentBed({ study, change, locked, pending }: Omit<EditorProps, 'onPendingChange'> & { pending: (value: boolean) => void }) {
  const s = t().terrain.bed
  const metadata = study.domain.terrain_metadata
  const bed = metadata?.bed
  const registeredSurface = metadata?.provenance?.some(source => source.source_url?.startsWith('https://data.geopf.fr/wms-r?'))
  const allowBathymetry = study.domain.terrain.kind === 'grid' && (!registeredSurface || bed?.kind === 'bathymetry')
  const [editing, setEditing] = useState(false)
  const [problem, setProblem] = useState('')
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
  return <section className="terrain-bed" aria-label={s.current}>
    <strong>{bedName(bed)}</strong>
    <p>{bed ? bedText(bed) : s.hint}</p>
    {!editing ? <button className="button" type="button" ref={editButton} disabled={locked}
      onClick={() => { setEditing(true); pending(true) }}>{bed ? s.edit : s.declare}</button> :
      <form onSubmit={submit}>
        <fieldset className="terrain-fields" disabled={locked} aria-label={s.edit}>
          <BedFields initial={bed} allowBathymetry={allowBathymetry} />
          {problem && <p className="editor-error" role="alert">{say(problem)}</p>}
          <div className="terrain-actions">
            <button type="submit" className="button primary">{s.save}</button>
            <button type="button" className="button" onClick={end}>{s.discard}</button>
          </div>
        </fieldset>
      </form>}
  </section>
}

function Confirmation({ candidate, study, locked, apply, back }: {
  candidate: TerrainCandidate; study: Study; locked: boolean; apply: () => void; back: () => void
}) {
  const s = t().terrain.confirm
  const heading = useRef<HTMLHeadingElement>(null)
  const manning = 'manning' in study.numerics ? study.numerics.manning : undefined
  const bed = candidate.domain.terrain_metadata?.bed
  useEffect(() => { heading.current?.focus() }, [])
  return <section className="terrain-confirm">
    <h4 tabIndex={-1} ref={heading}>{s.title}</h4>
    <TerrainFactsPanel facts={candidate.facts} />
    <p><strong>{bedName(bed)}</strong> {bedText(bed)}</p>
    <div className="terrain-caution">
      <strong>{s.resets}</strong>
      <ul>
        {study.model === 'swe_2d' && <li>{s.water}</li>}
        <li>{s.walls}</li>
        {manning && manning.zones.length > 0 && <li>{s.zones}</li>}
        {study.domain.refinement && <li>{s.fine}</li>}
        <li>{s.places}</li>
      </ul>
    </div>
    <div className="terrain-actions">
      <button type="button" className="button primary" disabled={locked} onClick={apply}>{s.apply}</button>
      <button type="button" className="button" onClick={back}>{s.back}</button>
    </div>
  </section>
}

export function TerrainEditor({ study, change, locked, onPendingChange }: EditorProps) {
  const s = t().terrain.editor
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
    return applied?.domain.terrain === study.domain.terrain ? applied.facts : studyTerrainFacts(study.domain)
  }, [applied, study.domain])
  const bedLocked = locked || pendingReplacement
  const sourcesLocked = locked || pendingBed || work !== ''
  const pending = pendingBed || pendingReplacement

  useEffect(() => {
    onPendingChange?.(pending)
    return () => onPendingChange?.(false)
  }, [onPendingChange, pending])
  useEffect(() => () => active.current?.abort(), [])

  const run = (task: string, operation: (signal: AbortSignal, progress: (task: string) => void) => Promise<void>) => {
    if (locked || pendingBed || active.current) return
    const controller = new AbortController()
    active.current = controller
    setPendingReplacement(true)
    setProblem('')
    setNotice('')
    setWork(task)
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
    setNotice(message(texts => texts.terrain.editor.replaced))
  }

  const sources = { disabled: sourcesLocked, run, prepare: setCandidate, dirty: () => setPendingReplacement(true) }
  return <div className="terrain-editor">
    <section className="editor-group terrain-current" aria-label={s.current}>
      <h3>{study.domain.terrain.kind === 'synthetic_flat' ? s.synthetic : s.current}</h3>
      <TerrainFactsPanel facts={facts} />
      <CurrentBed study={study} change={change} locked={bedLocked} pending={setPendingBed} />
    </section>
    <section className="editor-group terrain-replace" aria-label={s.replace}>
      <h3>{s.replace}</h3>
      <div key={key} className="terrain-source-options" hidden={!!candidate}>
        <TerrainImport {...sources} />
        <TerrainIgn {...sources} />
      </div>
      {candidate && <Confirmation candidate={candidate} study={study} locked={locked} apply={apply}
        back={() => setCandidate(null)} />}
      {work && <p className="terrain-progress" role="status"><span className="spinner" />{say(work)}</p>}
      {notice && <p className="editor-note" role="status">{say(notice)}</p>}
      {problem && <p className="editor-error" role="alert">{say(problem)}</p>}
      {pendingReplacement && <button className="button terrain-discard" type="button" onClick={discard}>{s.discard}</button>}
    </section>
  </div>
}
