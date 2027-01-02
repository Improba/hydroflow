import { useCallback, useEffect, useState } from 'react'
import { format, say, t } from '../lang/index.ts'
import { Icon } from '../studio/Icon.tsx'
import { errorMessage } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { routeHref } from '../studio/screens.ts'
import { cancelRun, isActiveRun, monitorRun, progressMetric } from './run-api.ts'
import type { RunProgress } from './run-api.ts'
import './run.css'

type Snapshot = { runId: string; progress?: RunProgress; error?: string }

const pollIntervalMs = 900

export function RunStatus({ state }: { state: RunProgress['state'] }) {
  const icon = state === 'completed' ? 'check' : state === 'failed' ? 'limits' : 'clock'
  return <span className="run-state" data-state={state}><Icon name={icon} />{t().common.states[state]}</span>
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
  const { runs: s, common } = t()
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

  return <section className="run-monitor editor-group" aria-label={s.status} tabIndex={-1} ref={focus}
    data-testid="run-monitor"
    data-state={state} data-quality={run?.quality}>
    <div className="run-monitor-heading">
      <h3>{s.status}</h3><span aria-live="polite">{state && <RunStatus state={state} />}</span>
    </div>
    <p className="run-identifier"><span>{s.id}</span> <code>{runId}</code></p>
    {snapshot?.error && <div className="run-summary" role="alert">
      <strong>{s.monitorFailed}</strong>
      <p className="editor-error">{say(snapshot.error)}</p>
      {run && <p className="editor-note">{s.lastUpdate}</p>}
      <button type="button" className="button" onClick={refresh}>{s.retryMonitor}</button>
    </div>}
    {!snapshot?.error && !run && <p className="editor-note" role="status">{s.reading}</p>}
    {run && <div className="run-summary">
      {metric ? <div className="run-progress">
        <p data-testid="run-progress-text">{metric.label} <strong>{format(metric.value)}
          {metric.total !== undefined && <> / {format(metric.total)}</>}{metric.unit}</strong></p>
        {metric.total !== undefined && metric.total > 0 && <progress
          data-testid="run-progress" aria-label={metric.label} value={metric.value} max={metric.total} />}
      </div> : active && <p className="editor-note">{s.waitingFirst}</p>}
      {run.warning && <p className="run-warning"><Icon name="limits" /><span><strong>{s.warning}</strong> {say(run.warning)}</span></p>}
      {run.quality !== 'pending' && <div className="run-outcome" role="status">
        <strong>{common.quality[run.quality]}</strong><p>{s.notes[run.quality]}</p>
      </div>}
    </div>}
    {active && <div className="run-actions">
      <button type="button" className="button" data-testid="run-cancel" disabled={cancellation !== 'idle'} onClick={() => { void cancel() }}>
        {cancellation === 'pending' ? s.requesting : cancellation === 'accepted' ? s.requested : s.cancel}
      </button>
    </div>}
    {active && cancellation === 'accepted' && <p className="editor-note" role="status">{s.stopping}</p>}
    {active && cancelError && <p className="editor-error" role="alert">{say(cancelError)}</p>}
    {!active && <div className="run-actions">
      <a className="button primary" href={routeHref('run', runId)} data-testid="run-results">
        {run?.quality === 'failed' || run?.quality === 'unconverged' ? s.openDiagnostics : s.openResults} <Icon name="chevron" />
      </a>
    </div>}
  </section>
}
