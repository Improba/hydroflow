import { lazy, Suspense } from 'react'
import { say, t } from '../lang/index.ts'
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
  if (resource.kind === 'error') return <p role="alert">{say(resource.message)} <button onClick={refresh}>{t().common.retry}</button></p>
  if (resource.kind === 'loading') return <p role="status">{t().results.readingProfile}</p>
  return <ProfileChart profile={resource.value} terrain={domain.terrain_metadata} divided={!!domain.refinement} />
}

export function ApplicabilityNote({ decision }: { decision: Applicability }) {
  const { results: s, common: { mask } } = t()
  const text = decision.status === 'outside_mask' ? s.outside
    : decision.status === 'excluded' ? decision.position === 'edge' ? s.excludedEdge : s.excludedInside
      : s.unverified(decision.reason === 'missing_mask' || decision.reason === 'registration' ? mask[decision.reason] : s.outsideGrid)
  return <span data-testid="probe-applicability" data-status={decision.status}
    data-position={decision.status === 'excluded' ? decision.position : undefined}>{text}</span>
}

function PeakButton({ name, label, unit, peak, choose }: {
  name: 'depth' | 'speed' | 'flow'; label: string; unit: string; peak: Peak; choose: Time['choose']
}) {
  const reading = name === 'depth' ? savedDepthText(peak, unit, 'rounded')
    : peak ? t().common.at(`${number(peak.value)} ${unit}`, number(peak.elapsed_s)) : t().common.unavailable
  return <button type="button" className="reading-peak" disabled={!peak} data-testid={`peak-${name}`}
    data-value={peak?.value} data-elapsed={peak?.elapsed_s}
    onClick={() => peak && choose(peak.frame_index)}>
    {label} <strong>{reading}</strong>
  </button>
}

function Samples({ series, index, choose }: Time & { series: SampledSeries }) {
  const { results: s, common } = t()
  const { source, data } = series
  const at = data.samples[index]
  return <>
    <div className="reading-source">
      <span data-testid="selected-sample" data-frame={at?.frame_index} data-elapsed={at?.elapsed_s}>
        {at ? s.savedAt(number(at.elapsed_s)) : s.noSample}
      </span>
      <span>{s.source(number(source.period_s))}</span>
    </div>
    <div className="reading-peaks" data-testid="probe-peaks">
      {data.kind === 'point' ? <>
        <ApplicabilityNote decision={data.applicability} />
        <PeakButton name="depth" label={common.derived.peak_depth} unit={data.units.depth} peak={data.peaks.depth} choose={choose} />
        {data.peaks.depth && <ExactDepth peak={data.peaks.depth} unit={data.units.depth} testId="recorded-peak-depth-exact" />}
        <PeakButton name="speed" label={common.derived.peak_speed} unit="m/s" peak={data.peaks.speed} choose={choose} />
      </> : <>
        {data.note && <p className="reading-hint" data-testid="section-means">{say(data.note)}</p>}
        <span>{s.positiveFlow}</span>
        <PeakButton name="flow" label={s.maximumDischarge} unit="m³/s" peak={data.peak} choose={choose} />
      </>}
    </div>
    <p className="reading-hint">{s.peaksNote}</p>
    {at && <SeriesChart series={series} index={index} choose={choose} />}
  </>
}

export function Readings({ obs, archive, index, choose }: Props) {
  const { results: s, common } = t()
  const { domain } = archive.study
  const note = dividedNote(archive.study)
  const { target, select, startLine, resource, series, drawing, profile, showProfile, line } = obs
  const value = !target ? '' : 'id' in target ? `${target.target}:${target.id}` : target.target
  function selectNamed(value: string) {
    if (value.startsWith('probe:')) select({ target: 'probe', id: value.slice(6) })
    else if (value.startsWith('section:')) select({ target: 'section', id: value.slice(8) })
    else select(null)
  }
  return <section aria-label={s.title} className="readings">
    <div className="reading-choices">
      <label>{s.observation}
        <select aria-label={s.observation} value={value} onChange={event => selectNamed(event.currentTarget.value)}>
          <option value="">{s.choose}</option>
          {value === 'point' && <option value="point">{s.selectedCell}</option>}
          {value === 'segment' && <option value="segment">{s.drawnLine}</option>}
          {domain.probes?.map(p => <option key={p.id} value={`probe:${p.id}`}>{s.point(p.id)}</option>)}
          {domain.sections?.map(({ id }) => <option key={id} value={`section:${id}`}>{s.section(id)}</option>)}
        </select>
      </label>
      {drawing ? <button className="button" onClick={() => select(null)}>{s.cancelDrawing}</button> : <>
        <button className="button" onClick={() => startLine(false)}>{s.drawSection}</button>
        <button className="button" onClick={() => startLine(true)}>{s.drawProfile}</button>
      </>}
    </div>
    {drawing && <p role="status">{say(obs.problem) || (drawing.start ? s.chooseEnd : s.chooseStart)}</p>}
    {target && note && (!line || profile) && <p className="reading-hint">{note}</p>}
    {target && resource.kind === 'loading' && <p role="status">{s.readingValues}</p>}
    {target && resource.kind === 'error' && <p role="alert">{say(resource.message)} <button onClick={obs.refresh}>{common.retry}</button></p>}
    {line && <div className="reading-choices">
      <button className="button" aria-pressed={!profile} onClick={() => showProfile(false)}>{s.discharge}</button>
      <button className="button" aria-pressed={profile} onClick={() => showProfile(true)}>{s.profile}</button>
    </div>}
    <Suspense fallback={<p role="status">{common.openingPlot}</p>}>
      {line && profile ? <Profile id={archive.manifest.run_id} line={line} index={index} domain={domain} />
        : series && <Samples series={series} index={index} choose={choose} />}
    </Suspense>
  </section>
}
