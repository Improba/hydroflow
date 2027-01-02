import { useCallback, useState } from 'react'
import { studioGeometry } from '../prepare/geometry.ts'
import type { LaunchedRun, RunEstimate } from '../prepare/run-api.ts'
import { RunMonitor, useRunMonitor } from '../prepare/RunMonitor.tsx'
import { loadPeak } from '../results/fields.ts'
import { archive, errorMessage, json } from '../studio/api.ts'
import { mapGrid, terrainValues } from '../studio/grid.ts'
import { draftHref, routeHref } from '../studio/screens.ts'
import { useResource } from '../studio/useResource.ts'
import { estimated, plain, sentence, stepNames, stepOf, summary } from './draft.ts'
import type { AnswerName, PlaceReading, StepName } from './draft.ts'
import { DraftMap } from './DraftMap.tsx'
import { useDraft } from './fields.tsx'
import { texts } from './texts.ts'

const t = texts.result
const post = <T,>(path: string, body: unknown, signal?: AbortSignal) => json<T>(`/api/v1/${path}`, signal, JSON.stringify(body))

export function RunStep({ go }: { go: (step: StepName, answer?: string) => void }) {
  const { session, view, entries } = useDraft()
  const [starting, setStarting] = useState(false)
  const [problem, setProblem] = useState('')
  const t = texts.run
  const version = view && session.settled && !view.missing.length ? view.version : null
  const load = useCallback(async (signal: AbortSignal) => {
    if (version === null) return null
    const { notes, resolved_study_sha256: study_sha256 } = await session.finish(version)
    const { runtime_s } = await post<RunEstimate>('studies/estimate', { study_sha256 }, signal)
    return { notes, time: estimated(runtime_s) }
  }, [session, version])
  const { resource } = useResource(load)
  const ready = resource.kind === 'ready' ? resource.value : null
  const refusal = problem || (resource.kind === 'error' ? resource.message : '')
  async function start() {
    setStarting(true)
    setProblem('')
    try {
      const { resolved_study_sha256: study_sha256 } = await session.finish(version!)
      const { run_id } = await post<LaunchedRun>('runs', { study_sha256 })
      window.location.hash = draftHref(view!.draft_id, 'run', run_id)
    } catch (error) {
      setProblem(errorMessage(error))
      setStarting(false)
    }
  }
  // Nothing is saved before the first answer, and then everything is missing.
  const asked = view?.missing ?? Object.keys(texts.answers).filter(answer => answer !== 'river_slope').map(answer => ({ answer, message: '' }))
  const missing = [...asked, ...session.unsaved.filter(name => !asked.some(item => item.answer === name)).map(answer => ({ answer, message: '' }))]
  return <>
    <dl className="draft-summary">{stepNames.slice(0, -1).map(step => <div key={step}>
      <dt>{texts.steps[step].title}</dt><dd>{(view && summary(view, step)) ?? t.incomplete}</dd></div>)}</dl>
    {missing.length > 0 && <div role="status"><strong>{t.missing(missing.length)}</strong><ul>{missing.map(({ answer, message }) => {
      const name = answer as AnswerName
      return <li key={answer}><button type="button" className="document-link" onClick={() => go(stepOf(answer) ?? 'run', answer)}>{texts.answers[name]}</button>
        {' '}{entries[name]?.message ?? (view?.answers[name] !== undefined && message)}</li>
    })}</ul></div>}
    {resource.kind === 'loading' && <p role="status">{t.estimating}</p>}
    {ready && <p>{t.time(ready.time)}</p>}
    {refusal && <p className="editor-error" role="alert">{plain(refusal)}</p>}
    <button type="button" className="button primary" disabled={!ready || starting} onClick={() => void start()}>{starting ? t.starting : t.run}</button>
    {!!ready?.notes.length && <details className="draft-more"><summary>{t.notes(ready.notes.length)}</summary>
      <ul>{ready.notes.map(note => <li key={note}>{note}</li>)}</ul></details>}
  </>
}

/** A run until it ends, then what happened at each place asked for. */
export function RunResult({ run }: { run: string }) {
  const { session, view } = useDraft()
  const monitor = useRunMonitor(run)
  const completed = monitor.snapshot?.progress?.state === 'completed'
  const load = useCallback(async (signal: AbortSignal) => {
    if (!completed) return null
    const { study: { name, domain }, manifest } = await archive(run, signal)
    // The result stays readable when the draft cannot be compared.
    const changed = await session.differs(manifest.resolved_study_sha256).catch(() => false)
    const [peak, places] = await Promise.all([loadPeak(run, 'depth', domain.grid, signal), Promise.all((domain.probes ?? []).map(async ({ id }) =>
      ({ id, text: sentence(await post<PlaceReading>('runs/place', { run_id: run, place: { probe: id } }, signal)) })))])
    return { name, changed, places, map: { grid: mapGrid({ domain }), terrain: terrainValues({ domain }), geometry: studioGeometry(domain),
      field: peak.values, cellStates: peak.states, fieldLabel: t.legend } }
  }, [run, completed, session])
  const { resource } = useResource(load)
  const result = resource.kind === 'ready' ? resource.value : null
  const status = <RunMonitor runId={run} model="swe_2d" monitor={monitor} />
  return <><DraftMap result={result?.map} /><aside className="inspector preparation" aria-label={t.title}><div className="editor-scroll">
    {completed && <><h2>{t.title}</h2>{result && <p>{t.study}<strong>{result.name}</strong></p>}
      {result?.changed && <p className="draft-caution" role="status">{t.stale}</p>}<p className="draft-caution">{t.caution}</p></>}
    {result ? <ul className="draft-readings">{result.places.map(({ id, text }) => <li key={id}><strong>{id}</strong><p>{text}</p></li>)}</ul>
      : completed && <p role="status">{resource.kind === 'error' ? plain(resource.message) : t.reading}</p>}
    {result && <a className="draft-link" href={routeHref('run', run)}>{t.more}</a>}
    {monitor.snapshot?.progress?.quality === 'complete' ? <details className="draft-more"><summary>{t.notes}</summary>{status}</details> : status}
    <a className="draft-link" href={draftHref(view!.draft_id, 'ground')}>{t.edit}</a>
  </div></aside></>
}
