import { useCallback } from 'react'
import { listRuns, modelLabels, stateLabels } from '../runs.ts'
import { Icon } from './Icon.tsx'
import { routeHref, screenFeatures } from './screens.ts'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

type Runs = Awaited<ReturnType<typeof listRuns>>

const utc = new Intl.DateTimeFormat('en-GB', {
  dateStyle: 'medium',
  timeStyle: 'medium',
  timeZone: 'UTC',
})

export function RunStatus({ state }: { state: Runs[number]['state'] }) {
  const icon = state === 'completed' ? 'check' : state === 'failed' ? 'limits' : 'clock'
  return <span className="run-state" data-state={state}><Icon name={icon} />{stateLabels[state]}</span>
}

function RunTable({ runs }: { runs: Runs }) {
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
            </th>
            <td><span className="mobile-label" aria-hidden="true">State</span><RunStatus state={run.state} /></td>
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
  return (
    <main id="main" className="wide-frame archive-page" data-catalogue={screenFeatures.runs}>
      <div className="section-heading page-heading">
        <div><h1>Local runs</h1><p>Inspect calculations and software tests saved on this computer.</p></div>
        <button type="button" className="button" disabled={resource.kind === 'loading'} onClick={refresh}>
          <Icon name="refresh" /> {resource.kind === 'error' ? 'Retry' : 'Refresh'}
        </button>
      </div>
      <section className="surface" aria-labelledby="archive-heading">
        <div className="panel-heading">
          <h2 id="archive-heading">Run history</h2>
          {resource.kind === 'ready' && <span className="monospace muted" role="status">
            {resource.value.length} {resource.value.length === 1 ? 'run' : 'runs'}
          </span>}
        </div>
        {resource.kind === 'loading' && <Message title="Loading run history…" loading />}
        {resource.kind === 'error' && <Message title="Could not load runs" error><p>{resource.message}</p></Message>}
        {resource.kind === 'ready' && (resource.value.length > 0 ? <RunTable runs={resource.value} /> :
          <Message title="No runs yet" icon="archive"><p>Run a study from the command line or local API, then refresh this list.</p></Message>)}
      </section>
    </main>
  )
}
