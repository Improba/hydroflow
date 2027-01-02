import { useCallback, useState } from 'react'
import { moment, say, t } from '../lang/index.ts'
import { RunMonitor, RunStatus, useRunMonitor } from '../prepare/RunMonitor.tsx'
import { isActiveRun } from '../prepare/run-api.ts'
import { listRuns } from '../runs.ts'
import { Icon } from './Icon.tsx'
import { comparisonHref, routeHref, screenFeatures } from './screens.ts'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

type Runs = Awaited<ReturnType<typeof listRuns>>['runs']

export { RunStatus }

function RunTable({ runs, damaged, watch }: { runs: Runs; damaged: string[]; watch: (run: Runs[number]) => void }) {
  const { runs: s, common } = t()
  return (
    <div className="table-wrap" tabIndex={0} role="region" aria-label={s.table}>
      <table aria-labelledby="archive-heading">
        <thead><tr>
          <th scope="col">{s.id}</th><th scope="col">{s.state}</th>
          <th scope="col">{s.queuedAt} <span className="utc">(UTC)</span></th><th scope="col">{s.study}</th>
        </tr></thead>
        <tbody>
          {runs.map(run => <tr key={run.run_id}>
            <th scope="row">
              <a className="run-link" href={routeHref('run', run.run_id)}><code className="run-id">{run.run_id}</code><Icon name="chevron" /></a>
              <span className="model-name">{common.models[run.model]}</span>
              {isActiveRun(run.state) && <button className="button history-monitor-action" type="button" onClick={() => watch(run)}>
                {s.monitor}
              </button>}
            </th>
            <td><span className="mobile-label" aria-hidden="true">{s.state}</span><RunStatus state={run.state} />
              {run.state === 'queued' && <span className="history-quality">{s.waitingResources}</span>}
              {run.quality !== 'pending' && <span className="history-quality">{common.quality[run.quality]}</span>}</td>
            <td><span className="mobile-label" aria-hidden="true">{s.queued}</span>
              <time dateTime={run.queued_at}>{moment(run.queued_at)}</time></td>
            <td><span className="mobile-label" aria-hidden="true">{s.study}</span>
              <code className="digest" title={run.resolved_study_sha256}>{run.resolved_study_sha256}</code></td>
          </tr>)}
          {damaged.map(id => <tr key={id}>
            <th scope="row"><a className="run-link" href={routeHref('run', id)}><code className="run-id">{id}</code><Icon name="chevron" /></a></th>
            <td colSpan={3}><span className="run-state" data-state="failed"><Icon name="limits" />{s.damaged}</span>
              <span className="history-quality">{s.damagedHint}</span></td>
          </tr>)}
        </tbody>
      </table>
    </div>
  )
}

export function RunHistory() {
  const { runs: s, common } = t()
  const load = useCallback((signal: AbortSignal) => listRuns((url, options) => fetch(url, { ...options, signal })), [])
  const { resource, refresh } = useResource(load)
  const [watched, setWatched] = useState<Runs[number]>()
  const monitor = useRunMonitor(watched?.run_id)
  const latest = monitor.snapshot?.progress
  const runs = resource.kind === 'ready' ? resource.value.runs.map(run =>
    run.run_id === latest?.run_id ? { ...run, state: latest.state, quality: latest.quality } : run) : []
  const damaged = resource.kind === 'ready' ? resource.value.damaged : []
  const many = runs.length + damaged.length
  return (
    <main id="main" className="wide-frame archive-page" data-catalogue={screenFeatures.runs}>
      <div className="section-heading page-heading">
        <div><h1>{s.title}</h1><p>{s.intro}</p></div>
        <div className="workspace-actions">
          <a className="button" href={comparisonHref()}><Icon name="layers" /> {s.compare}</a>
          <button type="button" className="button" disabled={resource.kind === 'loading'} onClick={refresh}>
            <Icon name="refresh" /> {resource.kind === 'error' ? common.retry : common.refresh}
          </button>
        </div>
      </div>
      {watched && <div className="surface history-monitor">
        <RunMonitor key={watched.run_id} runId={watched.run_id} model={watched.model} knownState={watched.state} monitor={monitor} />
      </div>}
      <section className="surface" aria-labelledby="archive-heading">
        <div className="panel-heading">
          <h2 id="archive-heading">{s.history}</h2>
          {resource.kind === 'ready' && <span className="monospace muted" role="status">
            {s.count(many)}
          </span>}
        </div>
        {resource.kind === 'loading' && <Message title={s.loading} loading />}
        {resource.kind === 'error' && <Message title={s.failed} error><p>{say(resource.message)}</p></Message>}
        {resource.kind === 'ready' && (many > 0 ? <RunTable runs={runs} damaged={damaged} watch={setWatched} /> :
          <Message title={s.none} icon="archive"><p>{s.noneHint}</p></Message>)}
      </section>
    </main>
  )
}
