import { useCallback, useState } from 'react'
import { RunMonitor, RunStatus, useRunMonitor } from '../prepare/RunMonitor.tsx'
import { isActiveRun, qualityLabels } from '../prepare/run-api.ts'
import { listRuns, modelLabels } from '../runs.ts'
import { Icon } from './Icon.tsx'
import { comparisonHref, routeHref, screenFeatures } from './screens.ts'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

type Runs = Awaited<ReturnType<typeof listRuns>>

const utc = new Intl.DateTimeFormat('en-GB', {
  dateStyle: 'medium',
  timeStyle: 'medium',
  timeZone: 'UTC',
})

export { RunStatus }

function RunTable({ runs, watch }: { runs: Runs; watch: (run: Runs[number]) => void }) {
  return (
    <div className="table-wrap" tabIndex={0} role="region" aria-label="Run table">
      <table aria-labelledby="archive-heading">
        <thead><tr>
          <th scope="col">Run ID</th><th scope="col">State</th>
          <th scope="col">Queued at <span className="utc">(UTC)</span></th><th scope="col">Study SHA-256</th>
        </tr></thead>
        <tbody>
          {runs.map(run => <tr key={run.run_id}>
            <th scope="row">
              <a className="run-link" href={routeHref('run', run.run_id)}><code className="run-id">{run.run_id}</code><Icon name="chevron" /></a>
              <span className="model-name">{modelLabels[run.model]}</span>
              {isActiveRun(run.state) && <button className="button history-monitor-action" type="button" onClick={() => watch(run)}>
                Monitor run
              </button>}
            </th>
            <td><span className="mobile-label" aria-hidden="true">State</span><RunStatus state={run.state} />
              {run.state === 'queued' && <span className="history-quality">Waiting for local resources</span>}
              {run.quality !== 'pending' && <span className="history-quality">{qualityLabels[run.quality]}</span>}</td>
            <td><span className="mobile-label" aria-hidden="true">Queued (UTC)</span>
              <time dateTime={run.queued_at}>{utc.format(new Date(run.queued_at))}</time></td>
            <td><span className="mobile-label" aria-hidden="true">Study SHA-256</span>
              <code className="digest" title={run.resolved_study_sha256}>{run.resolved_study_sha256}</code></td>
          </tr>)}
        </tbody>
      </table>
    </div>
  )
}

export function RunHistory() {
  const load = useCallback((signal: AbortSignal) => listRuns((url, options) => fetch(url, { ...options, signal })), [])
  const { resource, refresh } = useResource(load)
  const [watched, setWatched] = useState<Runs[number]>()
  const monitor = useRunMonitor(watched?.run_id)
  const latest = monitor.snapshot?.progress
  const runs = resource.kind === 'ready' ? resource.value.map(run =>
    run.run_id === latest?.run_id ? { ...run, state: latest.state, quality: latest.quality } : run) : []
  return (
    <main id="main" className="wide-frame archive-page" data-catalogue={screenFeatures.runs}>
      <div className="section-heading page-heading">
        <div><h1>Local runs</h1><p>Inspect calculations and software tests saved on this computer.</p></div>
        <div className="workspace-actions">
          <a className="button" href={comparisonHref()}><Icon name="layers" /> Compare variants</a>
          <button type="button" className="button" disabled={resource.kind === 'loading'} onClick={refresh}>
            <Icon name="refresh" /> {resource.kind === 'error' ? 'Retry' : 'Refresh'}
          </button>
        </div>
      </div>
      {watched && <div className="surface history-monitor">
        <RunMonitor key={watched.run_id} runId={watched.run_id} model={watched.model} knownState={watched.state} monitor={monitor} />
      </div>}
      <section className="surface" aria-labelledby="archive-heading">
        <div className="panel-heading">
          <h2 id="archive-heading">Run history</h2>
          {resource.kind === 'ready' && <span className="monospace muted" role="status">
            {resource.value.length} {resource.value.length === 1 ? 'run' : 'runs'}
          </span>}
        </div>
        {resource.kind === 'loading' && <Message title="Loading run history…" loading />}
        {resource.kind === 'error' && <Message title="Could not load runs" error><p>{resource.message}</p></Message>}
        {resource.kind === 'ready' && (resource.value.length > 0 ? <RunTable runs={runs} watch={setWatched} /> :
          <Message title="No runs yet" icon="archive"><p>Prepare and start a local run, then refresh this list.</p></Message>)}
      </section>
    </main>
  )
}
