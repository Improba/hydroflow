import { useCallback, useMemo, useState } from 'react'
import type { MapCell } from '../map/grid.ts'
import { isActiveRun, qualityLabels } from '../prepare/run-api.ts'
import { listRuns, modelLabels, stateLabels } from '../runs.ts'
import { archive, archiveStudyName, errorMessage } from '../studio/api.ts'
import type { Archive, EvidenceDocument } from '../studio/api.ts'
import { EvidenceViewer } from '../studio/Evidence.tsx'
import { ReyranAssumptions } from '../studio/ExampleInputs.tsx'
import { fieldLabels } from '../studio/grid.ts'
import { Icon } from '../studio/Icon.tsx'
import { RunStatus } from '../studio/RunHistory.tsx'
import { RunExports } from '../studio/RunExports.tsx'
import { RunWarnings } from '../studio/RunWarnings.tsx'
import { routeHref, runDiagnosticsHref, screenFeatures } from '../studio/screens.ts'
import { Message } from '../studio/ui.tsx'
import { useResource } from '../studio/useResource.ts'
import { Assumptions } from './Assumptions.tsx'
import { ComparisonMaps } from './Maps.tsx'
import { Probes } from './Probes.tsx'
import { RecentRuns } from './RecentRuns.tsx'
import { commonOutputs, commonTimes, maskUnverified, readSummary, sameGrid } from './model.ts'
import type { ArchivePair, Pair, Summary } from './model.ts'
import './comparison.css'

type Run = Awaited<ReturnType<typeof listRuns>>[number]
type Selection = Pair<string>

const runDate = new Intl.DateTimeFormat('en-GB', { dateStyle: 'medium', timeStyle: 'medium', timeZone: 'UTC' })

function RunPicker({ side, runs, value, other, choose, names }: {
  side: 'A' | 'B'; runs: Run[]; value: string; other: string; choose: (value: string) => void
  names: ReadonlyMap<string, string>
}) {
  return <label className="comparison-run-picker"><span>Run {side}</span>
    <select aria-label={`Run ${side}`} value={value} onChange={event => choose(event.currentTarget.value)}>
      <option value="">Select a saved run</option>
      {value && !runs.some(run => run.run_id === value) && <option value={value}>{value} · Unavailable</option>}
      {runs.map(run => {
        const time = `${runDate.format(new Date(run.queued_at))} UTC`
        const name = names.get(run.run_id) ?? archiveStudyName(run.run_id)
        const title = name ? `${name} · ${time}` : `${time} · ${modelLabels[run.model]}`
        return <option value={run.run_id} disabled={run.run_id === other} key={run.run_id}>
          {title} · {stateLabels[run.state]} · {run.run_id}
        </option>
      })}
    </select>
  </label>
}

function HydraulicEvidence() {
  const [active, setActive] = useState<EvidenceDocument | null>(null)
  return <section className="surface comparison-evidence" aria-label="Hydraulic model limitations" data-testid="comparison-evidence">
    <div><Icon name="limits" />
      <p><strong>2D hydraulics research.</strong> Qualified transient validation is still pending.
        Flood prediction is outside the demonstrated scope.</p>
    </div>
    <button className="button" type="button" onClick={() => setActive('limits')}>Model evidence and limits</button>
    {active && <EvidenceViewer active={active} close={() => setActive(null)} open={setActive} />}
  </section>
}

function RunCard({ record, id, summary, side, error }: {
  record?: Archive; id: string; summary?: Run; side: 'A' | 'B'; error?: string
}) {
  const state = record?.manifest.state ?? summary?.state
  const quality = record?.quality ?? summary?.quality
  const warnings = record?.manifest.warnings
  return <section className="surface comparison-run" aria-labelledby={`comparison-run-${side}`}>
    <div className="comparison-run-header">
      <div>
        <h2 id={`comparison-run-${side}`}>{side} · {record?.study.name ?? 'Run record'}</h2>
        <a className="run-link" href={routeHref('run', id)}><code>{id}</code><Icon name="chevron" /></a>
      </div>
      {state && <RunStatus state={state} />}
    </div>
    <div className="comparison-run-quality" data-testid={`comparison-quality-${side.toLowerCase()}`} data-quality={quality}>
      {quality && <strong>{qualityLabels[quality]}</strong>}
      {record && <span>{record.frame_count} saved {record.frame_count === 1 ? 'frame' : 'frames'} · {record.period_s} s interval</span>}
    </div>
    {error && <p className="comparison-warning" role="alert">{error}</p>}
    {warnings && <section className="comparison-run-warnings" aria-label={`Run ${side} warnings`}>
      <div>
        <strong>{warnings.length} recorded {warnings.length === 1 ? 'warning' : 'warnings'}</strong>
        {warnings.length > 0 && <a href={runDiagnosticsHref(id)}>Open run {side} diagnostics</a>}
      </div>
      <RunWarnings warnings={warnings} />
    </section>}
    {record && <ReyranAssumptions study={record.study} />}
    {record && <RunExports key={id} record={record} />}
  </section>
}

function ComparisonSummary({ summary, blocked, loading, unverified, retry }: {
  summary: Summary | null; blocked: string; loading: boolean; unverified: boolean; retry?: () => void
}) {
  return <section className="surface" aria-labelledby="comparison-summary-title">
    <div className="panel-heading"><h2 id="comparison-summary-title">Numerical summary</h2></div>
    {blocked ? <div className="comparison-note comparison-warning" role="status">
      <strong>Differences withheld.</strong> {blocked} {retry && <button className="button" onClick={retry}>Retry comparison</button>}
    </div> : loading ? <p className="comparison-note" role="status">Checking comparison compatibility…</p> : summary && <>
      <p className="comparison-note">Raw CLI statistics over all saved samples in {summary.frame_count} frames, including any excluded cells.</p>
      {unverified ? <p className="comparison-warning">Exclusion applicability is unverified. Local differences are withheld.</p>
        : <p className="comparison-note">Consult the map and probe applicability before using a local difference.</p>}
      <div className="comparison-table comparison-summary" role="region" aria-label="CLI comparison statistics" tabIndex={0}>
        <table data-testid="comparison-summary" aria-labelledby="comparison-summary-title">
          <thead><tr><th scope="col">Quantity</th><th scope="col">Paired samples</th><th scope="col">Maximum absolute difference</th>
            <th scope="col">Mean absolute difference</th><th scope="col">Mean B − A</th></tr></thead>
          <tbody>{summary.variables.map(variable => <tr key={variable.name} data-field={variable.name}>
            <th scope="row"><span>{fieldLabels[variable.name]} ({variable.unit})</span></th><td>{variable.sample_count}</td>
            <td>{variable.max_absolute_difference}</td><td>{variable.mean_absolute_difference}</td><td>{variable.signed_bias}</td>
          </tr>)}</tbody>
        </table>
      </div>
    </>}
  </section>
}

function ArchivedComparison({ runs }: { runs: ArchivePair }) {
  const [left, right] = runs
  const [index, choose] = useState(0)
  const [selected, select] = useState<MapCell | null>(null)
  const time = useMemo(() => commonTimes(runs), [runs])
  const grid = sameGrid(runs)
  const invalid = left.quality !== 'complete' || right.quality !== 'complete' ? 'Both runs must have complete results.'
    : left.study.model !== right.study.model ? 'The runs use different physical models.'
      : !grid ? 'The runs use different grids or reference systems.'
        : !time.count ? 'The runs have no shared saved times.'
          : commonOutputs(runs).length === 0 ? 'The runs have no matching saved quantities.'
            : ''
  const load = useCallback(async (signal: AbortSignal) => invalid ? null : readSummary(runs, signal), [invalid, runs])
  const { resource, refresh } = useResource(load)
  const summary = resource.kind === 'ready' ? resource.value?.comparison ?? null : null
  const blocked = invalid || (resource.kind === 'error' ? resource.message : '') ||
    (summary && (summary.left_quality !== 'complete' || summary.right_quality !== 'complete') ? 'Both runs must have complete results.' : '')
  const ready = !!summary && !blocked

  return <>
    {runs.some(run => run.study.model === 'swe_2d') && <HydraulicEvidence />}
    <Assumptions left={left.study} right={right.study} />
    <ComparisonMaps runs={runs} sameGrid={grid} index={index} choose={choose} time={time} blocked={blocked} ready={ready}
      selected={selected} select={select} />
    {left.study.model === 'swe_2d' && right.study.model === 'swe_2d' &&
      <Probes runs={runs} index={index} choose={choose} time={time} blocked={blocked} ready={ready} cell={selected} />}
    <ComparisonSummary summary={summary} loading={resource.kind === 'loading'} blocked={blocked}
      unverified={runs.some(run => run.study.model === 'swe_2d' && maskUnverified(run.study) !== null)}
      retry={resource.kind === 'error' ? refresh : undefined} />
  </>
}

function RunPair({ ids, runs, rememberNames }: {
  ids: Selection; runs: Run[]; rememberNames: (entries: [string, string][]) => void
}) {
  const load = useCallback(async (signal: AbortSignal) => {
    const records = await Promise.allSettled([archive(ids[0], signal), archive(ids[1], signal)])
    if (!signal.aborted) {
      rememberNames(records.flatMap(result => result.status === 'fulfilled'
        ? [[result.value.manifest.run_id, result.value.study.name]] : []))
    }
    return records
  }, [ids, rememberNames])
  const { resource, refresh } = useResource(load)
  const pair = useMemo<ArchivePair | null>(() => {
    if (resource.kind !== 'ready') return null
    const [a, b] = resource.value
    return a.status === 'fulfilled' && b.status === 'fulfilled' ? [a.value, b.value] : null
  }, [resource])

  if (resource.kind === 'loading') return <div className="surface"><Message title="Reading both run archives…" loading /></div>
  if (resource.kind === 'error') return <div className="surface"><Message title="Could not read the run archives" error>
    <p>{resource.message}</p><button className="button" onClick={refresh}>Retry archives</button>
  </Message></div>
  return <>
    <div className="comparison-pair">
      {ids.map((id, i) => {
        const result = resource.value[i]!
        return <RunCard key={id} id={id} side={i === 0 ? 'A' : 'B'} summary={runs.find(run => run.run_id === id)}
          record={result.status === 'fulfilled' ? result.value : undefined}
          error={result.status === 'rejected' ? errorMessage(result.reason) : undefined} />
      })}
    </div>
    {pair ? <ArchivedComparison runs={pair} /> :
      <div className="surface"><Message title="Comparison requires two readable archives" error>
        <button className="button" onClick={refresh}>Retry archives</button>
      </Message></div>}
  </>
}

export function Comparison({ initialLeft }: { initialLeft: string }) {
  const load = useCallback((signal: AbortSignal) => listRuns((url, options) => fetch(url, { ...options, signal })), [])
  const { resource, refresh } = useResource(load)
  const runs = resource.kind === 'ready' ? resource.value.filter(run => !isActiveRun(run.state)) : []
  const [left, setLeft] = useState(initialLeft)
  const [right, setRight] = useState('')
  const [selected, setSelected] = useState<Selection | null>(null)
  const [names, setNames] = useState<ReadonlyMap<string, string>>(() => new Map())
  const rememberNames = useCallback((entries: [string, string][]) => setNames(previous => new Map([...previous, ...entries])), [])
  const valid = left !== right && [left, right].every(id => runs.some(run => run.run_id === id))
  return <main id="main" className="study-page comparison-page" data-catalogue={screenFeatures.compare}>
    <div className="study-heading">
      <nav className="breadcrumbs" aria-label="Breadcrumb"><a href="#/runs">Run history</a><Icon name="chevron" /><span>Compare</span></nav>
      <div className="study-title-row">
        <div><h1>Compare variants</h1><p>Select two saved runs. Differences are shown as B minus A.</p></div>
        <button className="button" type="button" onClick={refresh} disabled={resource.kind === 'loading'}>
          <Icon name="refresh" /> {resource.kind === 'error' ? 'Retry run list' : 'Refresh run list'}
        </button>
      </div>
    </div>
    <section className="surface" aria-labelledby="choose-runs-title">
      <div className="panel-heading"><h2 id="choose-runs-title">Select runs</h2></div>
      {resource.kind === 'loading' && <Message title="Loading local runs…" loading />}
      {resource.kind === 'error' && <Message title="Could not load local runs" error><p>{resource.message}</p></Message>}
      {runs.length > 0 && <RecentRuns runs={runs} values={[left, right]} compared={selected !== null}
        choose={(index, id) => (index === 0 ? setLeft : setRight)(id)} />}
      {resource.kind === 'ready' && runs.length < 2 && <Message title="Two saved runs are needed">
        <p>Open a study, duplicate it as a variant and run the copy.</p>
        <a className="button" href="#/">Open studies</a>
      </Message>}
      {resource.kind === 'ready' && runs.length >= 2 && <form className="comparison-picker" onSubmit={event => {
        event.preventDefault()
        if (valid) setSelected([left, right])
      }}>
        <RunPicker side="A" runs={runs} value={left} other={right} choose={setLeft} names={names} />
        <RunPicker side="B" runs={runs} value={right} other={left} choose={setRight} names={names} />
        <button className="button primary" disabled={!valid} type="submit"><Icon name="layers" /> Compare runs</button>
      </form>}
    </section>
    {selected && <RunPair key={JSON.stringify(selected)} ids={selected} runs={runs} rememberNames={rememberNames} />}
  </main>
}
