import { useEffect, useState } from 'react'
import { listRuns, modelLabels, stateLabels } from './runs.ts'

type Runs = Awaited<ReturnType<typeof listRuns>>
type Page =
  | { kind: 'loading' }
  | { kind: 'ready'; runs: Runs }
  | { kind: 'error'; message: string }

const utc = new Intl.DateTimeFormat('en-GB', {
  dateStyle: 'medium',
  timeStyle: 'medium',
  timeZone: 'UTC',
})

export default function App() {
  const [page, setPage] = useState<Page>({ kind: 'loading' })
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    const request = new AbortController()

    async function loadRuns() {
      try {
        const runs = await listRuns((url, options) => fetch(url, { ...options, signal: request.signal }))
        if (!request.signal.aborted) setPage({ kind: 'ready', runs })
      } catch (error) {
        if (request.signal.aborted) return
        const message = error instanceof Error ? error.message : 'Try again.'
        setPage({ kind: 'error', message })
      }
    }

    void loadRuns()
    return () => request.abort()
  }, [attempt])

  function refresh() {
    setPage({ kind: 'loading' })
    setAttempt(previous => previous + 1)
  }

  return (
    <>
      <header className="masthead">
        <div className="frame masthead-content">
          <div className="wordmark">
            <span className="brand-mark" aria-hidden="true"><i /><i /><i /></span>
            HydroFlow
          </div>
          <span className="masthead-label">Local archive</span>
        </div>
      </header>

      <main className="frame workspace">
        <div className="page-heading">
          <div>
            <h1>Local runs</h1>
            <p>Review hydraulic studies and synthetic tests saved on this computer.</p>
          </div>
          <button type="button" disabled={page.kind === 'loading'} onClick={refresh}>
            <span aria-hidden="true">↻</span>
            {page.kind === 'error' ? 'Retry' : 'Refresh'}
          </button>
        </div>

        <section className="archive" aria-labelledby="archive-heading">
          <div className="archive-heading">
            <h2 id="archive-heading">Run history</h2>
            {page.kind === 'ready' && (
              <span className="count" role="status">
                {page.runs.length} {page.runs.length === 1 ? 'run' : 'runs'}
              </span>
            )}
          </div>

          <RunHistory page={page} />
        </section>
      </main>
    </>
  )
}

function RunHistory({ page }: { page: Page }) {
  switch (page.kind) {
    case 'loading':
      return (
        <div className="message" role="status">
          <span className="spinner" aria-hidden="true" />
          <p>Loading run history…</p>
        </div>
      )
    case 'error':
      return (
        <div className="message message-error" role="alert">
          <span className="state-icon" aria-hidden="true">!</span>
          <p><strong>Could not load runs</strong></p>
          <p>{page.message}</p>
        </div>
      )
    case 'ready':
      if (page.runs.length > 0) return <RunTable runs={page.runs} />
      return (
        <div className="message">
          <span className="state-icon empty-icon" aria-hidden="true" />
          <p><strong>No runs yet</strong></p>
          <p>Run a study from the command line or local API, then refresh this list.</p>
        </div>
      )
  }
}

function RunTable({ runs }: { runs: Runs }) {
  return (
    <div className="table-wrap" tabIndex={0} role="region" aria-label="Run table">
      <table aria-labelledby="archive-heading">
        <thead>
          <tr>
            <th scope="col">Run ID</th>
            <th scope="col">State</th>
            <th scope="col">Queued at <span className="utc">(UTC)</span></th>
            <th scope="col">Study SHA-256</th>
          </tr>
        </thead>
        <tbody>
          {runs.map(run => (
            <tr key={run.run_id}>
              <th scope="row">
                <code className="run-id">{run.run_id}</code>
                <span className="model-name">{modelLabels[run.model]}</span>
              </th>
              <td>
                <span className="mobile-label" aria-hidden="true">State</span>
                <span className="run-state" data-state={run.state}>{stateLabels[run.state]}</span>
              </td>
              <td>
                <span className="mobile-label" aria-hidden="true">Queued (UTC)</span>
                <time dateTime={run.queued_at}>{utc.format(new Date(run.queued_at))}</time>
              </td>
              <td>
                <span className="mobile-label" aria-hidden="true">Study SHA-256</span>
                <code className="digest" title={run.resolved_study_sha256}>{run.resolved_study_sha256}</code>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
