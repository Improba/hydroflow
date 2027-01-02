import { useEffect, useRef, useState } from 'react'
import { format, isCode, say, t } from '../lang/index.ts'
import { Icon } from '../studio/Icon.tsx'
import { BridgeInput, ReyranAssumptions } from '../studio/ExampleInputs.tsx'
import { ApiError, errorMessage } from '../studio/api.ts'
import type { Study } from '../studio/api.ts'
import { reyranBed } from '../studio/example-studies.ts'
import { RunMonitor, useRunMonitor } from './RunMonitor.tsx'
import { checkRun, isActiveRun, launchRun } from './run-api.ts'
import type { CheckedRun, LaunchedRun, RunEstimate } from './run-api.ts'

type Check = { study: Study } & (
  | { kind: 'validating' }
  | { kind: 'estimating'; digest: string }
  | { kind: 'ready'; checked: CheckedRun }
  | { kind: 'error'; digest?: string; reason: string; status?: number }
)
type EditorProps = { study: Study; change: (next: Study) => void; locked: boolean; setLocked: (locked: boolean) => void }
type SubmittedRun = LaunchedRun & { model: Study['model'] }

const measure = (value: number) => format(value, { maximumSignificantDigits: 4 })

function interval(low: string, high: string) {
  return low === high ? low : `${low}–${high}`
}

function bytes(value: number) {
  if (value >= 1e9) return `${measure(value / 1e9)} GB`
  if (value >= 1e6) return `${measure(value / 1e6)} MB`
  if (value >= 1e3) return `${measure(value / 1e3)} kB`
  return `${format(value)} B`
}

function runtime({ low, high }: RunEstimate['runtime_s']) {
  const scale = high >= 3600 ? { seconds: 3600, unit: 'h' } :
    high >= 60 ? { seconds: 60, unit: 'min' } : { seconds: 1, unit: 's' }
  return `${interval(measure(low / scale.seconds), measure(high / scale.seconds))} ${scale.unit}`
}

function Estimate({ estimate }: { estimate: RunEstimate }) {
  const s = t().prepare.run
  // The bounds that the server gives then are far too wide to help.
  const unknown = estimate.assumptions.some(text => isCode(text, 'estimate_unknown')) && s.unknown
  const tooMany = estimate.assumptions.find(text => isCode(text, 'estimate_too_many_steps'))
  const items = [
    [s.cells, format(estimate.cells)],
    [s.steps, unknown || interval(format(estimate.steps.low), format(estimate.steps.high))],
    [s.runtime, unknown || runtime(estimate.runtime_s)],
    [s.memory, interval(bytes(estimate.peak_memory_bytes.low), bytes(estimate.peak_memory_bytes.high))],
    [s.storage, interval(bytes(estimate.output_bytes.low), bytes(estimate.output_bytes.high))],
    [s.frames, format(estimate.frames)],
    [s.threads, format(estimate.requested_threads)],
    [s.deadline, estimate.runtime_limit_ms === null ? s.noDeadline : `${format(estimate.runtime_limit_ms / 1000)} s`],
  ]
  return <section className="run-estimate" aria-label={s.estimate} data-testid="run-estimate">
    <h3>{s.estimate}</h3>
    <dl>{items.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}</dl>
    <p className="editor-note">{s.scenarios}</p>
    {tooMany &&
      <p className="run-warning" role="status"><Icon name="limits" /><span>{say(tooMany)}</span></p>}
    <details className="run-assumptions">
      <summary>{s.assumptions}</summary>
      <ul>{estimate.assumptions.map(assumption => <li key={assumption}>{say(assumption)}</li>)}</ul>
    </details>
  </section>
}

function ModelScope({ study }: { study: Study }) {
  const s = t().prepare.run
  const bed = study.domain.terrain_metadata?.bed
  return <section className="editor-group run-scope" aria-label={s.scope}>
    <h3>{s.scope}</h3>
    {study.model === 'swe_2d' ? <>
      <p className="editor-note">{s.model}</p>
      {!reyranBed(study) && <p className="editor-note">{bed?.kind === 'assumption' ? <><strong>{s.assumedBed}</strong> {bed.description}</> :
        bed?.kind === 'bathymetry' ? <><strong>{s.bathymetry}</strong> {bed.source}</> :
          s.noBed}</p>}
    </> : <p className="editor-note">{s.synthetic}</p>}
  </section>
}

function Checks({ check }: { check: Check | undefined }) {
  const s = t().prepare.run
  const digest = check?.kind === 'ready' ? check.checked.digest : check && 'digest' in check ? check.digest : undefined
  return <>
    {check?.kind === 'validating' && <p className="editor-note" role="status">{s.validating}</p>}
    {digest && <div className="run-validation">
      <p className="run-validation-status" role="status"><Icon name="check" /> {s.passed}</p>
      <p className="run-identifier"><span>{s.digest}</span> <code>{digest}</code></p>
    </div>}
    {check?.kind === 'estimating' && <p className="editor-note" role="status">{s.estimating}</p>}
    {check?.kind === 'error' && <div className="run-summary" role="alert">
      <strong>{digest ? s.noEstimate : s.notValidated}</strong>
      <p className="editor-error">{say(check.reason)}{check.status === 400 && ` ${s.reviewField}`}{check.status === 413 && ` ${s.reduceGrid}`}</p>
    </div>}
    {check?.kind === 'ready' && <Estimate estimate={check.checked.estimate} />}
  </>
}

export function RunEditor({ study, locked, setLocked }: EditorProps) {
  const s = t().prepare.run
  const [check, setCheck] = useState<Check>()
  const [run, setRun] = useState<SubmittedRun>()
  const [starting, setStarting] = useState(false)
  const [launchError, setLaunchError] = useState<{ text: keyof typeof s.launch; reason: string } | null>(null)
  const checkRequest = useRef<AbortController>(undefined)
  const launchPending = useRef(false)
  const current = check?.study === study ? check : undefined
  const checking = current?.kind === 'validating' || current?.kind === 'estimating'
  const monitor = useRunMonitor(run?.run_id)
  const runState = monitor.snapshot?.progress?.state
  const active = run !== undefined && (!runState || isActiveRun(runState))

  useEffect(() => () => checkRequest.current?.abort(), [])

  async function validate() {
    checkRequest.current?.abort()
    const controller = new AbortController()
    checkRequest.current = controller
    setCheck({ study, kind: 'validating' })
    setLaunchError(null)
    let digest: string | undefined
    try {
      const checked = await checkRun(JSON.stringify(study), controller.signal, hash => {
        digest = hash
        if (!controller.signal.aborted) setCheck({ study, kind: 'estimating', digest: hash })
      })
      if (!controller.signal.aborted) setCheck({ study, kind: 'ready', checked })
    } catch (error) {
      if (!controller.signal.aborted) setCheck({ study, kind: 'error', digest, reason: errorMessage(error),
        status: error instanceof ApiError ? error.status : undefined })
    }
  }

  async function start() {
    if (current?.kind !== 'ready' || locked || active || launchPending.current) return
    launchPending.current = true
    setStarting(true)
    setLocked(true)
    setLaunchError(null)
    try {
      const submitted = await launchRun(current.checked)
      setRun({ ...submitted, model: study.model })
      if (submitted.resolved_study_sha256 !== current.checked.digest) {
        setLaunchError({ text: 'differs', reason: '' })
        setCheck(undefined)
      }
    } catch (error) {
      const reason = errorMessage(error)
      if (error instanceof ApiError && error.status === 409) {
        setCheck(undefined)
        setLaunchError({ text: 'refused', reason })
      } else {
        setLaunchError({ text: 'unconfirmed', reason })
      }
    } finally {
      launchPending.current = false
      setStarting(false)
      setLocked(false)
    }
  }

  return <div className="run-editor">
    <BridgeInput study={study} />
    <ReyranAssumptions study={study} />
    <ModelScope study={study} />
    {run && <RunMonitor key={run.run_id} runId={run.run_id} model={run.model} monitor={monitor} />}
    <section className="editor-group run-checks" aria-label={s.checks}>
      {!current && <p className="editor-note">{check
        ? s.changed
        : s.first}</p>}
      <Checks check={current} />
      <div className="run-actions">
        <button type="button" className={current?.kind === 'ready' ? 'button' : 'button primary'}
          data-testid="run-validate" disabled={locked || starting || checking} onClick={() => { void validate() }}>
          <Icon name="check" /> {s.validate}
        </button>
        <button type="button" className={current?.kind === 'ready' ? 'button primary' : 'button'}
          data-testid="run-start" disabled={locked || starting || active || current?.kind !== 'ready'} onClick={() => { void start() }}>
          {starting ? s.starting : s.start}
        </button>
      </div>
      {launchError && <p className="editor-error" role="alert">
        {launchError.text === 'differs' ? s.launch.differs : s.launch[launchError.text](say(launchError.reason))}</p>}
    </section>
    <a className="run-history-link" href="#/runs" data-testid="run-history"><Icon name="archive" /> {t().runs.history} <Icon name="chevron" /></a>
  </div>
}
