import { lazy, Suspense, useEffect, useRef } from 'react'
import type { Archive, Study } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { ExactDepth } from './ExactDepth.tsx'
import { useProfile } from './observations.ts'
import type { Observations } from './observations.ts'
import { savedDepthText } from './peak-depth.ts'
import type { Applicability, LineTarget, Peak, PointTarget, SampledSeries } from './types.ts'
import './readings.css'

const SeriesChart = lazy(() => import('./Charts.tsx').then(module => ({ default: module.SeriesChart })))
const ProfileChart = lazy(() => import('./Charts.tsx').then(module => ({ default: module.ProfileChart })))

const visiblePointCount = 4
type SavedPoint = Extract<PointTarget, { target: 'probe' }>

type Time = { index: number; choose: (index: number) => void }
type Props = Time & { obs: Observations; archive: Archive }

function Profile({ id, line, index, terrain }: {
  id: string; line: LineTarget; index: number; terrain: Study['domain']['terrain_metadata']
}) {
  const { resource, refresh } = useProfile(id, line, index)
  if (resource.kind === 'error') return <p role="alert">{resource.message} <button onClick={refresh}>Retry</button></p>
  if (resource.kind === 'loading') return <p role="status">Reading the saved profile…</p>
  return <ProfileChart profile={resource.value} terrain={terrain} />
}

export function ApplicabilityNote({ decision }: { decision: Applicability }) {
  const text = decision.status === 'outside_mask' ? 'Outside exclusion mask · Other model limits still apply.'
    : decision.status === 'excluded'
      ? `Excluded · ${decision.position === 'edge' ? 'On the mask edge' : 'Inside the exclusion mask'}. Do not use this peak for comparison.`
      : `Unverified · ${decision.reason === 'missing_mask' ? 'No exclusion mask' : decision.reason === 'registration'
        ? 'Uncertain mask registration' : 'Outside the grid'}. Comparison withheld.`
  return <span data-testid="probe-applicability" data-status={decision.status}
    data-position={decision.status === 'excluded' ? decision.position : undefined}>{text}</span>
}

function PeakButton({ name, label, unit, peak, choose }: {
  name: 'depth' | 'speed' | 'flow'; label: string; unit: string; peak: Peak; choose: Time['choose']
}) {
  const reading = name === 'depth' ? savedDepthText(peak, unit, 'rounded')
    : peak ? `${number(peak.value)} ${unit} at ${number(peak.elapsed_s)} s` : 'Unavailable'
  return <button type="button" className="reading-peak" disabled={!peak} data-testid={`peak-${name}`}
    data-value={peak?.value} data-elapsed={peak?.elapsed_s}
    onClick={() => peak && choose(peak.frame_index)}>
    {label} <strong>{reading}</strong>
  </button>
}

function SampleSummary({ series, index, choose }: Time & { series: SampledSeries }) {
  const { source, data } = series
  const at = data.samples[index]
  const incomplete = source.quality !== 'complete' || source.stored_frames !== source.scheduled_frames
  const restricted = incomplete || (data.kind === 'point' && data.applicability.status !== 'outside_mask')
  return <>
    <div className="reading-source">
      <span data-testid="selected-sample" data-frame={at?.frame_index} data-elapsed={at?.elapsed_s}>
        {at ? `Saved at ${number(at.elapsed_s)} s` : 'No saved sample'}
      </span>
      <span>Computed from stored fields · Sampled every {number(source.period_s)} s · No interpolation</span>
    </div>
    <div className="reading-peaks" data-testid="probe-peaks" data-restricted={restricted}>
      {restricted && <span className="peak-limit" data-testid="probe-peak-limit">
        Diagnostic peaks only · {incomplete && 'Incomplete record · '}Do not compare.
      </span>}
      {data.kind === 'point' ? <>
        <ApplicabilityNote decision={data.applicability} />
        <PeakButton name="depth" label="Peak depth" unit={data.units.depth} peak={data.peaks.depth} choose={choose} />
        {data.peaks.depth && <ExactDepth peak={data.peaks.depth} unit={data.units.depth} testId="recorded-peak-depth-exact" />}
        <PeakButton name="speed" label="Peak speed" unit="m/s" peak={data.peaks.speed} choose={choose} />
      </> : <>
        <span>Positive flow crosses to the left from start to end.</span>
        <PeakButton name="flow" label="Maximum signed discharge" unit="m³/s" peak={data.peak} choose={choose} />
      </>}
    </div>
    <p className="reading-hint">Peaks cover saved samples only. An extreme between frames may be missed.</p>
  </>
}

export function Readings({ obs, archive, index, choose }: Props) {
  const { domain } = archive.study
  const { target, select, startLine, resource, series, drawing, profile, showProfile, line } = obs
  const savedPoints = domain.probes?.slice(0, visiblePointCount)
  const summary = useRef<HTMLDivElement>(null)
  const reveal = useRef<{ selection: SavedPoint; button: HTMLButtonElement } | null>(null)

  useEffect(() => {
    const pending = reveal.current
    if (!pending) return
    if (pending.selection === target && resource.kind === 'loading') return
    reveal.current = null
    if (pending.selection !== target || document.activeElement !== pending.button) return
    summary.current?.focus({ preventScroll: true })
    summary.current?.scrollIntoView({ block: 'nearest' })
  }, [target, resource.kind])

  function selectPoint(id: string, button: HTMLButtonElement) {
    const selection: SavedPoint = { target: 'probe', id }
    button.focus({ preventScroll: true })
    reveal.current = { selection, button }
    select(selection)
  }

  const value = !target ? '' : 'id' in target ? `${target.target}:${target.id}` : target.target
  function selectNamed(value: string) {
    if (value.startsWith('probe:')) select({ target: 'probe', id: value.slice(6) })
    else if (value.startsWith('section:')) select({ target: 'section', id: value.slice(8) })
    else select(null)
  }
  return <section aria-label="Results at an observation" className="readings">
    {!!savedPoints?.length && <div className="reading-choices saved-points" role="group" aria-label="Saved points">
      <span aria-hidden="true">Saved points</span>
      {savedPoints.map(point => <button type="button" className="button" key={point.id}
        aria-pressed={target?.target === 'probe' && target.id === point.id}
        onClick={event => selectPoint(point.id, event.currentTarget)}>{point.id}</button>)}
    </div>}
    <div className="reading-choices">
      <label>Observation
        <select aria-label="Observation" value={value} onChange={event => selectNamed(event.currentTarget.value)}>
          <option value="">Select a map cell or location</option>
          {value === 'point' && <option value="point">Selected cell</option>}
          {value === 'segment' && <option value="segment">Drawn line</option>}
          {domain.probes?.map(p => <option key={p.id} value={`probe:${p.id}`}>Point · {p.id}</option>)}
          {domain.sections?.map(s => <option key={s.id} value={`section:${s.id}`}>Section · {s.id}</option>)}
        </select>
      </label>
      {drawing ? <button className="button" onClick={() => select(null)}>Cancel drawing</button> : <>
        <button className="button" onClick={() => startLine(false)}>Draw section</button>
        <button className="button" onClick={() => startLine(true)}>Draw profile</button>
      </>}
    </div>
    {drawing && <p role="status">{obs.problem || (drawing.start ? 'Choose the end cell.' :
      'Choose the start cell. Draw across the flow for a section or along the channel for a longitudinal profile.')}</p>}
    {line && <div className="reading-choices">
      <button className="button" aria-pressed={!profile} onClick={() => showProfile(false)}>Discharge</button>
      <button className="button" aria-pressed={profile} onClick={() => showProfile(true)}>Profile</button>
    </div>}
    {target && (resource.kind !== 'ready' || (series && !(line && profile))) &&
      <div className="reading-summary" ref={summary} role="region" tabIndex={-1}
        aria-label={target.target === 'probe' ? `Readings for ${target.id}` : 'Observation readings'}>
        {resource.kind === 'loading' && <p role="status">Reading saved values…</p>}
        {resource.kind === 'error' && <p role="alert">{resource.message} <button onClick={obs.refresh}>Retry</button></p>}
        {series && <SampleSummary series={series} index={index} choose={choose} />}
      </div>}
    <Suspense fallback={<p role="status">Opening plot…</p>}>
      {line && profile ? <Profile id={archive.manifest.run_id} line={line} index={index} terrain={domain.terrain_metadata} />
        : series?.data.samples[index] && <SeriesChart series={series} index={index} choose={choose} />}
    </Suspense>
  </section>
}
