import { lazy, Suspense } from 'react'
import type { Archive, Study } from '../studio/api.ts'
import { dividedNote, number } from '../studio/grid.ts'
import { ExactDepth } from './ExactDepth.tsx'
import { useProfile } from './observations.ts'
import type { Observations } from './observations.ts'
import { savedDepthText } from './peak-depth.ts'
import type { Applicability, LineTarget, Peak, SampledSeries } from './types.ts'
import './readings.css'

const SeriesChart = lazy(() => import('./Charts.tsx').then(module => ({ default: module.SeriesChart })))
const ProfileChart = lazy(() => import('./Charts.tsx').then(module => ({ default: module.ProfileChart })))

type Time = { index: number; choose: (index: number) => void }
type Props = Time & { obs: Observations; archive: Archive }

function Profile({ id, line, index, domain }: {
  id: string; line: LineTarget; index: number; domain: Study['domain']
}) {
  const { resource, refresh } = useProfile(id, line, index)
  if (resource.kind === 'error') return <p role="alert">{resource.message} <button onClick={refresh}>Retry</button></p>
  if (resource.kind === 'loading') return <p role="status">Reading the saved profile…</p>
  return <ProfileChart profile={resource.value} terrain={domain.terrain_metadata} divided={!!domain.refinement} />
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

function Samples({ series, index, choose }: Time & { series: SampledSeries }) {
  const { source, data } = series
  const at = data.samples[index]
  return <>
    <div className="reading-source">
      <span data-testid="selected-sample" data-frame={at?.frame_index} data-elapsed={at?.elapsed_s}>
        {at ? `Saved at ${number(at.elapsed_s)} s` : 'No saved sample'}
      </span>
      <span>Computed from stored fields · Sampled every {number(source.period_s)} s · No interpolation</span>
    </div>
    <div className="reading-peaks" data-testid="probe-peaks">
      {data.kind === 'point' ? <>
        <ApplicabilityNote decision={data.applicability} />
        <PeakButton name="depth" label="Peak depth" unit={data.units.depth} peak={data.peaks.depth} choose={choose} />
        {data.peaks.depth && <ExactDepth peak={data.peaks.depth} unit={data.units.depth} testId="recorded-peak-depth-exact" />}
        <PeakButton name="speed" label="Peak speed" unit="m/s" peak={data.peaks.speed} choose={choose} />
      </> : <>
        {data.note && <p className="reading-hint" data-testid="section-means">{data.note}</p>}
        <span>Positive flow crosses to the left from start to end.</span>
        <PeakButton name="flow" label="Maximum signed discharge" unit="m³/s" peak={data.peak} choose={choose} />
      </>}
    </div>
    <p className="reading-hint">Peaks cover saved samples only. An extreme between frames may be missed.</p>
    {at && <SeriesChart series={series} index={index} choose={choose} />}
  </>
}

export function Readings({ obs, archive, index, choose }: Props) {
  const { domain } = archive.study
  const note = dividedNote(archive.study)
  const { target, select, startLine, resource, series, drawing, profile, showProfile, line } = obs
  const value = !target ? '' : 'id' in target ? `${target.target}:${target.id}` : target.target
  function selectNamed(value: string) {
    if (value.startsWith('probe:')) select({ target: 'probe', id: value.slice(6) })
    else if (value.startsWith('section:')) select({ target: 'section', id: value.slice(8) })
    else select(null)
  }
  return <section aria-label="Results at an observation" className="readings">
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
    {target && note && (!line || profile) && <p className="reading-hint">{note}</p>}
    {target && resource.kind === 'loading' && <p role="status">Reading saved values…</p>}
    {target && resource.kind === 'error' && <p role="alert">{resource.message} <button onClick={obs.refresh}>Retry</button></p>}
    {line && <div className="reading-choices">
      <button className="button" aria-pressed={!profile} onClick={() => showProfile(false)}>Discharge</button>
      <button className="button" aria-pressed={profile} onClick={() => showProfile(true)}>Profile</button>
    </div>}
    <Suspense fallback={<p role="status">Opening plot…</p>}>
      {line && profile ? <Profile id={archive.manifest.run_id} line={line} index={index} domain={domain} />
        : series && <Samples series={series} index={index} choose={choose} />}
    </Suspense>
  </section>
}
