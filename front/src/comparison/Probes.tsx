import { lazy, Suspense, useCallback, useMemo, useState } from 'react'
import { exact, say, t } from '../lang/index.ts'
import type { Texts } from '../lang/index.ts'
import type { MapCell } from '../map/grid.ts'
import { ExactDepth } from '../results/ExactDepth.tsx'
import { pointSeries } from '../results/observations.ts'
import { savedDepthText } from '../results/peak-depth.ts'
import { ApplicabilityNote } from '../results/Readings.tsx'
import type { PlotData } from '../results/chart-data.ts'
import type { Peak, PointSample, PointTarget } from '../results/types.ts'
import { errorMessage } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { useResource } from '../studio/useResource.ts'
import { compareProbe, difference, peakDifference } from './model.ts'
import type { ArchivePair, DepthOrder, Pair } from './model.ts'

const DifferenceChart = lazy(() => import('../results/Charts.tsx').then(module => ({ default: module.DifferenceChart })))

type PointResult = Awaited<ReturnType<typeof pointSeries>>
type ProbeResult = PromiseSettledResult<PointResult> | null
type Time = { count: number; period: number }

async function readPoint(runId: string, target: PointTarget | null, signal: AbortSignal): Promise<ProbeResult> {
  if (!target) return null
  try {
    return { status: 'fulfilled', value: await pointSeries(runId, target, signal) }
  } catch (reason) {
    return { status: 'rejected', reason: errorMessage(reason) }
  }
}

function ProbeReading({ side, result }: { side: string; result: ProbeResult }) {
  const { comparison: { probes: s }, common } = t()
  if (result === null) return <p><strong>{side}</strong> · {s.none}</p>
  if (result.status === 'rejected') return <p role="alert"><strong>{side}</strong> · {say(String(result.reason))}</p>
  const { data, source } = result.value
  const depth = data.peaks.depth
  return <div className="comparison-probe-reading" data-side={side.toLowerCase()}>
    <strong>{side} · {common.quality[source.quality]}</strong>
    <ApplicabilityNote decision={data.applicability} />
    <dl>
      <div><dt>{s.peakDepth}</dt><dd>
        <span data-testid="comparison-formatted-peak-depth">{depth
          ? savedDepthText(depth, data.units.depth, 'rounded')
          : <span data-testid="comparison-recorded-peak-depth">{common.unavailable}</span>}</span>
        {depth && <ExactDepth peak={depth} unit={data.units.depth} testId="comparison-recorded-peak-depth" />}
      </dd></div>
      <div><dt>{s.peakSpeed}</dt><dd data-testid="comparison-recorded-peak-speed">
        {data.peaks.speed ? common.at(`${exact(data.peaks.speed.value)} ${data.units.velocity}`, exact(data.peaks.speed.elapsed_s)) : common.unavailable}
      </dd></div>
    </dl>
  </div>
}

function PeakDelta({ quantity, left, right, unit, order }: {
  quantity: 'depth' | 'speed'; left: Peak; right: Peak; unit: string; order?: DepthOrder | null
}) {
  const result = peakDifference(left, right)
  const { probes: s, run } = t().comparison
  const label = s.peakDifference[quantity]
  const sign = result && result.value > 0 ? '+' : ''
  return <div className="comparison-peak-delta">
    <h4>{label}</h4>
    {result ? <p>
      <output data-testid={`comparison-peak-${quantity}-difference`} data-value={result.value}
        aria-label={s.signed(label, `${sign}${exact(result.value)} ${unit}`)}>
        {sign}{number(result.value)} {unit}
      </output>
      {order?.kind === 'equal' ? <span data-testid="comparison-depth-order" data-order="equal">{result.direction}</span>
        : <span>{result.direction}</span>}
    </p> : <p>{s.bothPeaks}</p>}
    {order?.kind === 'greater' && <p data-testid="comparison-depth-order" data-order={order.side.toLowerCase()}>
      {s.greater}<strong>{run(order.side)} · {order.studyName}</strong>
    </p>}
  </div>
}

function sampleAt(run: PointResult, elapsed: number) {
  return run.data.samples[elapsed / run.source.period_s]
}

function probePlot([a, b]: Pair<PointResult>, time: Time, quantity: 'depth' | 'speed', texts: Texts): PlotData {
  const s = texts.comparison.probes
  const x = Array.from({ length: time.count }, (_, i) => i * time.period)
  const value = (sample?: PointSample) => quantity === 'depth' ? sample?.depth_m : sample?.speed_m_s
  return {
    x, xLabel: texts.results.elapsed, domain: [0, Math.max(time.period, x.at(-1) ?? time.period)], marks: [],
    columns: [{
      label: quantity === 'depth' ? s.depthDifference : s.speedDifference,
      unit: quantity === 'depth' ? a.data.units.depth : a.data.units.velocity,
      scale: 'difference', color: '#087564',
      values: x.map(elapsed => {
        const left = sampleAt(a, elapsed)
        const right = sampleAt(b, elapsed)
        if (left?.elapsed_s !== elapsed || right?.elapsed_s !== elapsed) return null
        if (quantity === 'speed' && (left.wetness !== 'wet' || right.wetness !== 'wet')) return null
        return difference(value(left), value(right))
      }),
    }],
  }
}

function ProbeResults({ records, runs, blocked, ready, time, index, choose }: {
  records: Pair<ProbeResult>; runs: ArchivePair; blocked: string; ready: boolean
  time: Time; index: number; choose: (index: number) => void
}) {
  const texts = t()
  const { probes: s, checking } = texts.comparison
  const a = records[0]?.status === 'fulfilled' ? records[0].value : null
  const b = records[1]?.status === 'fulfilled' ? records[1].value : null
  const { depth, speed, sameSchedule, reason: probeReason, order } = compareProbe(runs, a, b)
  const [quantity, setQuantity] = useState<'depth' | 'speed'>(depth ? 'depth' : 'speed')
  const reason = blocked || probeReason
  const data = useMemo(() => ready && !reason && a && b ? probePlot([a, b], time, quantity, texts) : null,
    [ready, reason, a, b, time, quantity, texts])
  return <>
    <div className="comparison-probe-grid">
      <ProbeReading side="A" result={records[0]} />
      <ProbeReading side="B" result={records[1]} />
    </div>
    <div className="comparison-probe-difference" data-testid="comparison-probe-difference">
      <h3>{s.difference}</h3>
      {reason ? <p className="comparison-warning" role="status"><strong>{s.withheld}</strong> {say(reason)}</p>
        : !ready ? <p role="status">{checking}</p>
          : data && a && b && <>
            <section className="comparison-peak-differences" aria-label={s.peaks}>
              <p>{s.peaksNote}</p>
              {sameSchedule ? <div>
                {depth && <PeakDelta quantity="depth" left={a.data.peaks.depth} right={b.data.peaks.depth} unit={a.data.units.depth}
                  order={order} />}
                {speed && <PeakDelta quantity="speed" left={a.data.peaks.speed} right={b.data.peaks.speed} unit={a.data.units.velocity} />}
              </div> : <p className="comparison-warning">{s.schedules}</p>}
            </section>
            <h4 className="comparison-series-title">{s.series}</h4>
            <label className="comparison-field">{s.quantity}
              <select aria-label={s.quantity} value={quantity}
                onChange={event => setQuantity(event.currentTarget.value === 'speed' ? 'speed' : 'depth')}>
                {depth && <option value="depth">{s.depth}</option>}
                {speed && <option value="speed">{s.speed}</option>}
              </select>
            </label>
            {data.columns[0]?.values.some(value => value !== null) ? <Suspense fallback={<p role="status">{texts.common.openingPlot}</p>}>
              <DifferenceChart data={data} index={index} choose={choose} />
            </Suspense> : <p>{s.noPairs}</p>}
            {quantity === 'speed' && <p className="muted">{s.wetOnly}</p>}
          </>}
    </div>
  </>
}

export function Probes({ runs, blocked, ready, time, index, choose, cell }: {
  runs: ArchivePair; blocked: string; ready: boolean; time: Time; index: number; choose: (index: number) => void
  cell: MapCell | null
}) {
  const s = t().comparison.probes
  const [a, b] = runs
  const namesA = a.study.domain.probes
  const namesB = b.study.domain.probes
  const names = useMemo(() => [...new Set([...(namesA ?? []), ...(namesB ?? [])].map(probe => probe.id))], [namesA, namesB])
  const [id, setId] = useState(names[0] ?? '')
  const point = id ? null : cell
  const load = useCallback((signal: AbortSignal) => {
    const atCell: PointTarget | null = point ? { target: 'point', point: { easting_m: point.x, northing_m: point.y } } : null
    const target = (probes: typeof namesA): PointTarget | null =>
      probes?.some(probe => probe.id === id) ? { target: 'probe', id } : atCell
    return Promise.all([
      readPoint(a.manifest.run_id, target(namesA), signal),
      readPoint(b.manifest.run_id, target(namesB), signal),
    ])
  }, [a, b, id, namesA, namesB, point])
  const { resource, refresh } = useResource(load)
  return <section className="surface" aria-labelledby="comparison-probes-title" data-testid="comparison-probe">
    <div className="panel-heading"><h2 id="comparison-probes-title">{s.title}</h2>
      {names.length > 0 && <label className="comparison-field">{s.probe}
        <select aria-label={s.probe} value={id} onChange={event => setId(event.currentTarget.value)}>
          {names.map(name => <option value={name} key={name}>{name}</option>)}
          <option value="">{s.mapCell}</option>
        </select>
      </label>}
    </div>
    {!id && !point ? <p className="comparison-note">{s.select}</p>
      : <div className="comparison-probe-body">
        {resource.kind === 'loading' && <p role="status">{s.reading}</p>}
        {resource.kind === 'ready' && <>
          <ProbeResults records={resource.value} runs={runs} blocked={blocked} ready={ready} time={time} index={index} choose={choose} />
          {resource.value.some(entry => entry?.status === 'rejected') &&
            <button type="button" className="button" onClick={refresh}>{s.retry}</button>}
        </>}
        {resource.kind === 'error' && <p role="alert">{say(resource.message)}</p>}
      </div>}
  </section>
}
