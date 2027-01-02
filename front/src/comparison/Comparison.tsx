import { useCallback, useMemo, useState } from 'react'
import { exact, message, moment, say, t } from '../lang/index.ts'
import type { MapCell } from '../map/grid.ts'
import { isActiveRun } from '../prepare/run-api.ts'
import { listRuns } from '../runs.ts'
import { archive, archiveStudyName, errorMessage } from '../studio/api.ts'
import type { Archive, EvidenceDocument } from '../studio/api.ts'
import { EvidenceViewer } from '../studio/Evidence.tsx'
import { ReyranAssumptions } from '../studio/ExampleInputs.tsx'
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
import { commonOutputs, commonTimes, maskUnverified, readSummary, sameGrid } from './model.ts'
import type { ArchivePair, Pair, Summary } from './model.ts'
import './comparison.css'

type Run = Awaited<ReturnType<typeof listRuns>>['runs'][number]
type Selection = Pair<string>

function RunPicker({ side, runs, value, other, choose, names }: {
  side: 'A' | 'B'; runs: Run[]; value: string; other: string; choose: (value: string) => void
  names: ReadonlyMap<string, string>
}) {
  const { comparison: s, common } = t()
  return <label className="comparison-run-picker"><span>{s.run(side)}</span>
    <select aria-label={s.run(side)} value={value} onChange={event => choose(event.currentTarget.value)}>
      <option value="">{s.choose}</option>
      {value && !runs.some(run => run.run_id === value) && <option value={value}>{value} · {common.unavailable}</option>}
      {runs.map(run => {
        const time = `${moment(run.queued_at)} UTC`
        const name = names.get(run.run_id) ?? archiveStudyName(run.run_id)
        const title = name ? `${name} · ${time}` : `${time} · ${common.models[run.model]}`
        return <option value={run.run_id} disabled={run.run_id === other} key={run.run_id}>
          {title} · {common.states[run.state]} · {run.run_id}
        </option>
      })}
    </select>
  </label>
}

function HydraulicEvidence() {
  const s = t().comparison
  const [active, setActive] = useState<EvidenceDocument | null>(null)
  return <section className="surface comparison-evidence" aria-label={s.evidenceLabel} data-testid="comparison-evidence">
    <div><Icon name="limits" />
      <p><strong>{s.research}</strong> {s.limits}</p>
    </div>
    <button className="button" type="button" onClick={() => setActive('limits')}>{s.evidence}</button>
    {active && <EvidenceViewer active={active} close={() => setActive(null)} open={setActive} />}
  </section>
}

function RunCard({ record, id, summary, side, error }: {
  record?: Archive; id: string; summary?: Run; side: 'A' | 'B'; error?: string
}) {
  const s = t().comparison
  const state = record?.manifest.state ?? summary?.state
  const quality = record?.quality ?? summary?.quality
  const warnings = record?.manifest.warnings
  return <section className="surface comparison-run" aria-labelledby={`comparison-run-${side}`}>
    <div className="comparison-run-header">
      <div>
        <h2 id={`comparison-run-${side}`}>{side} · {record?.study.name ?? s.record}</h2>
        <a className="run-link" href={routeHref('run', id)}><code>{id}</code><Icon name="chevron" /></a>
      </div>
      {state && <RunStatus state={state} />}
    </div>
    <div className="comparison-run-quality" data-testid={`comparison-quality-${side.toLowerCase()}`} data-quality={quality}>
      {quality && <strong>{t().common.quality[quality]}</strong>}
      {record && <span>{s.frames(record.frame_count, exact(record.period_s))}</span>}
    </div>
    {error && <p className="comparison-warning" role="alert">{say(error)}</p>}
    {warnings && <section className="comparison-run-warnings" aria-label={s.warnings(side)}>
      <div>
        <strong>{s.warningCount(warnings.length)}</strong>
        {warnings.length > 0 && <a href={runDiagnosticsHref(id)}>{s.diagnostics(side)}</a>}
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
  const s = t().comparison
  return <section className="surface" aria-labelledby="comparison-summary-title">
    <div className="panel-heading"><h2 id="comparison-summary-title">{s.summary}</h2></div>
    {blocked ? <div className="comparison-note comparison-warning" role="status">
      <strong>{s.withheld}</strong> {say(blocked)} {retry && <button className="button" onClick={retry}>{s.retry}</button>}
    </div> : loading ? <p className="comparison-note" role="status">{s.checking}</p> : summary && <>
      <p className="comparison-note">{s.raw(summary.frame_count)}</p>
      {summary.note && <p className="comparison-note" data-testid="comparison-means">{say(summary.note)}</p>}
      {unverified ? <p className="comparison-warning">{s.unverified}</p>
        : <p className="comparison-note">{s.consult}</p>}
      <div className="comparison-table comparison-summary" role="region" aria-label={s.statistics} tabIndex={0}>
        <table data-testid="comparison-summary" aria-labelledby="comparison-summary-title">
          <thead><tr><th scope="col">{s.quantity}</th><th scope="col">{s.paired}</th><th scope="col">{s.maximum}</th>
            <th scope="col">{s.mean}</th><th scope="col">{s.bias}</th></tr></thead>
          <tbody>{summary.variables.map(variable => <tr key={variable.name} data-field={variable.name}>
            <th scope="row">{t().common.fields[variable.name]} ({variable.unit})</th><td>{variable.sample_count}</td>
            <td>{exact(variable.max_absolute_difference)}</td><td>{exact(variable.mean_absolute_difference)}</td><td>{exact(variable.signed_bias)}</td>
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
  const invalid = left.quality !== 'complete' || right.quality !== 'complete' ? message(of => of.comparison.notComplete)
    : left.study.model !== right.study.model ? message(of => of.comparison.otherModels)
      : !grid ? message(of => of.comparison.otherGrids)
        : !time.count ? message(of => of.comparison.noTimes)
          : commonOutputs(runs).length === 0 ? message(of => of.comparison.noQuantities)
            : ''
  const load = useCallback(async (signal: AbortSignal) => invalid ? null : readSummary(runs, signal), [invalid, runs])
  const { resource, refresh } = useResource(load)
  const summary = resource.kind === 'ready' ? resource.value?.comparison ?? null : null
  const blocked = invalid || (resource.kind === 'error' ? resource.message : '') ||
    (summary && (summary.left_quality !== 'complete' || summary.right_quality !== 'complete') ? message(of => of.comparison.notComplete) : '')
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
  const s = t().comparison
  const { resource, refresh } = useResource(load)
  const pair = useMemo<ArchivePair | null>(() => {
    if (resource.kind !== 'ready') return null
    const [a, b] = resource.value
    return a.status === 'fulfilled' && b.status === 'fulfilled' ? [a.value, b.value] : null
  }, [resource])

  if (resource.kind === 'loading') return <div className="surface"><Message title={s.reading} loading /></div>
  if (resource.kind === 'error') return <div className="surface"><Message title={s.readFailed} error>
    <p>{say(resource.message)}</p><button className="button" onClick={refresh}>{s.retryArchives}</button>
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
      <div className="surface"><Message title={s.twoReadable} error>
        <button className="button" onClick={refresh}>{s.retryArchives}</button>
      </Message></div>}
  </>
}

export function Comparison({ initialLeft }: { initialLeft: string }) {
  const load = useCallback((signal: AbortSignal) => listRuns((url, options) => fetch(url, { ...options, signal })), [])
  const s = t().comparison
  const { resource, refresh } = useResource(load)
  const runs = resource.kind === 'ready' ? resource.value.runs.filter(run => !isActiveRun(run.state)) : []
  const [left, setLeft] = useState(initialLeft)
  const [right, setRight] = useState('')
  const [selected, setSelected] = useState<Selection | null>(null)
  const [names, setNames] = useState<ReadonlyMap<string, string>>(() => new Map())
  const rememberNames = useCallback((entries: [string, string][]) => setNames(previous => new Map([...previous, ...entries])), [])
  const valid = left !== right && [left, right].every(id => runs.some(run => run.run_id === id))
  return <main id="main" className="study-page comparison-page" data-catalogue={screenFeatures.compare}>
    <div className="study-heading">
      <nav className="breadcrumbs" aria-label={t().workspace.breadcrumb}><a href="#/runs">{t().runs.history}</a><Icon name="chevron" /><span>{s.here}</span></nav>
      <div className="study-title-row">
        <div><h1>{s.title}</h1><p>{s.intro}</p></div>
        <button className="button" type="button" onClick={refresh} disabled={resource.kind === 'loading'}>
          <Icon name="refresh" /> {resource.kind === 'error' ? s.retryList : s.refreshList}
        </button>
      </div>
    </div>
    <section className="surface" aria-labelledby="choose-runs-title">
      <div className="panel-heading"><h2 id="choose-runs-title">{s.select}</h2></div>
      {resource.kind === 'loading' && <Message title={s.loadingRuns} loading />}
      {resource.kind === 'error' && <Message title={s.runsFailed} error><p>{say(resource.message)}</p></Message>}
      {resource.kind === 'ready' && runs.length < 2 && <Message title={s.twoNeeded}>
        <p>{s.twoHint}</p>
        <a className="button" href="#/">{s.openStudies}</a>
      </Message>}
      {resource.kind === 'ready' && runs.length >= 2 && <form className="comparison-picker" onSubmit={event => {
        event.preventDefault()
        if (valid) setSelected([left, right])
      }}>
        <RunPicker side="A" runs={runs} value={left} other={right} choose={setLeft} names={names} />
        <RunPicker side="B" runs={runs} value={right} other={left} choose={setRight} names={names} />
        <button className="button primary" disabled={!valid} type="submit"><Icon name="layers" /> {s.compare}</button>
      </form>}
    </section>
    {selected && <RunPair key={JSON.stringify(selected)} ids={selected} runs={runs} rememberNames={rememberNames} />}
  </main>
}
