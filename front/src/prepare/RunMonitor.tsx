import { useCallback, useEffect, useState } from 'react'
import { stateLabels } from '../runs.ts'
import { Icon } from '../studio/Icon.tsx'
import { errorMessage } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { routeHref } from '../studio/screens.ts'
import { cancelRun, isActiveRun, monitorRun, progressMetric, qualityLabels } from './run-api.ts'
import type { RunProgress } from './run-api.ts'
import './run.css'

type Snapshot = { runId: string; progress?: RunProgress; error?: string }

const pollIntervalMs = 900
const count = new Intl.NumberFormat('en-GB')

const qualityNotes = {
  pending: '',
  complete: 'The calculation reached the requested stop. Review the run diagnostics before interpreting results.',
  partial: 'The calculation stopped before its requested end. The run record shows which frames are available.',
  failed: 'Review the recorded warning and run diagnostics before retrying.',
  unconverged: 'The hydraulic solver reached its step limit. Review the volume balance and time-step settings before retrying.',
} satisfies Record<RunProgress['quality'], string>

export function RunStatus({ state }: { state: RunProgress['state'] }) {
  const icon = state === 'completed' ? 'check' : state === 'failed' ? 'limits' : 'clock'
  return <span className="run-state" data-state={state}><Icon name={icon} />{stateLabels[state]}</span>
}

export function useRunMonitor(runId: string | undefined) {
  const [snapshot, setSnapshot] = useState<Snapshot>()
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    if (!runId) return
    const id = runId
    const controller = new AbortController()
    let timer: ReturnType<typeof setTimeout>

    async function poll() {
      try {
        const progress = await monitorRun(id, controller.signal)
        if (controller.signal.aborted) return
        setSnapshot({ runId: id, progress })
        if (isActiveRun(progress.state)) timer = setTimeout(() => { void poll() }, pollIntervalMs)
      } catch (error) {
        if (!controller.signal.aborted) setSnapshot(previous => ({
          runId: id,
          progress: previous?.runId === id ? previous.progress : undefined,
          error: errorMessage(error),
        }))
      }
    }

    void poll()
    return () => {
      controller.abort()
      clearTimeout(timer)
    }
  }, [runId, attempt])

  function refresh() {
    setSnapshot(previous => previous?.runId === runId && previous?.error ? { ...previous, error: undefined } : previous)
    setAttempt(previous => previous + 1)
  }

  return { snapshot: snapshot?.runId === runId ? snapshot : undefined, refresh }
}

type Monitor = ReturnType<typeof useRunMonitor>

export function RunMonitor({ runId, model, monitor, knownState }: {
  runId: string
  model: Study['model']
  monitor: Monitor
  knownState?: RunProgress['state']
}) {
  const { snapshot, refresh } = monitor
  const [cancellation, setCancellation] = useState<'idle' | 'pending' | 'accepted'>('idle')
  const [cancelError, setCancelError] = useState('')
  const focus = useCallback((panel: HTMLElement | null) => panel?.focus(), [])
  const run = snapshot?.progress
  const state = run?.state ?? knownState
  const active = !state || isActiveRun(state)
  const metric = run && progressMetric(model, run)

  async function cancel() {
    setCancellation('pending')
    setCancelError('')
    try {
      await cancelRun(runId)
      setCancellation('accepted')
    } catch (error) {
      setCancelError(errorMessage(error))
      setCancellation('idle')
    } finally {
      refresh()
    }
  }

  return <section className="run-monitor editor-group" aria-label="Run status" tabIndex={-1} ref={focus}
    data-testid="run-monitor"
    data-state={state} data-quality={run?.quality}>
    <div className="run-monitor-heading">
      <h3>Run status</h3><span aria-live="polite">{state && <RunStatus state={state} />}</span>
    </div>
    <p className="run-identifier"><span>Run ID</span> <code>{runId}</code></p>
    {snapshot?.error && <div className="run-summary" role="alert">
      <strong>Run monitor unavailable</strong>
      <p className="editor-error">{snapshot.error}</p>
      {run && <p className="editor-note">Showing the last recorded update.</p>}
      <button type="button" className="button" onClick={refresh}>Retry monitoring</button>
    </div>}
    {!snapshot?.error && !run && <p className="editor-note" role="status">Reading run status…</p>}
    {run && <div className="run-summary">
      {metric ? <div className="run-progress">
        <p data-testid="run-progress-text">{metric.label} <strong>{count.format(metric.value)}
          {metric.total !== undefined && <> / {count.format(metric.total)}</>}{metric.unit}</strong></p>
        {metric.total !== undefined && metric.total > 0 && <progress
          data-testid="run-progress" aria-label={metric.label} value={metric.value} max={metric.total} />}
      </div> : active && <p className="editor-note">Waiting for the first progress event.</p>}
      {run.warning && <p className="run-warning"><Icon name="limits" /><span><strong>Run warning.</strong> {run.warning}</span></p>}
      {run.quality !== 'pending' && <div className="run-outcome" role="status">
        <strong>{qualityLabels[run.quality]}</strong><p>{qualityNotes[run.quality]}</p>
      </div>}
    </div>}
    {active && <div className="run-actions">
      <button type="button" className="button" data-testid="run-cancel" disabled={cancellation !== 'idle'} onClick={() => { void cancel() }}>
        {cancellation === 'pending' ? 'Requesting cancellation…' : cancellation === 'accepted' ? 'Cancellation requested' : 'Cancel run'}
      </button>
    </div>}
    {active && cancellation === 'accepted' && <p className="editor-note" role="status">Waiting for the local worker to stop.</p>}
    {active && cancelError && <p className="editor-error" role="alert">{cancelError}</p>}
    {!active && <div className="run-actions">
      <a className="button primary" href={routeHref('run', runId)} data-testid="run-results">
        {run?.quality === 'failed' || run?.quality === 'unconverged' ? 'Open diagnostics' : 'Open results'} <Icon name="chevron" />
      </a>
    </div>}
  </section>
}
