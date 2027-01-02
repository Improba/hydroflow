import { t } from '../lang/index.ts'
import { boundaryType } from '../prepare/conditions-model.ts'
import type { Study } from './api.ts'
import { bridgeInflow, reyranBed } from './example-studies.ts'
import { number } from './grid.ts'
import './study-tools.css'

export function BridgeInput({ study }: { study: Study }) {
  const inflow = bridgeInflow(study)
  if (!inflow) return null
  const { signal, kind } = inflow
  const s = t().workspace.inputs
  return <section className="example-inputs" aria-label={s.west} data-testid="bridge-inflow">
    <h3>{s.flows[kind]}</h3>
    <p>{s.perMetre}</p>
    {'constant' in signal ? <p>{number(signal.constant)} m²/s</p> : <details>
      <summary>{s.series(signal.series.samples.length)}</summary>
      <table className="inflow-samples" aria-label={s.table}>
        <thead><tr><th scope="col">{s.elapsed}</th><th scope="col">{s.inflow}</th></tr></thead>
        <tbody>{signal.series.samples.map(sample => <tr key={sample.time_s}>
          <td>{number(sample.time_s)}</td><td>{number(sample.value)}</td>
        </tr>)}</tbody>
      </table>
      <p>{signal.series.interpolation === 'linear' ? s.linear : s.step}</p>
    </details>}
  </section>
}

export function ReyranAssumptions({ study }: { study: Study }) {
  const bed = reyranBed(study)
  if (!bed) return null
  const { workspace: { inputs: s, details }, home, common } = t()
  const manning = 'dry_depth' in study.numerics ? study.numerics.manning : undefined
  return <section className="example-inputs" aria-label={home.reyranTitle} data-testid="reyran-assumptions">
    <h3>{home.reyranTitle}</h3>
    <section aria-label={details.bed}>
      <p><strong>{s.declaration}</strong></p>
      <p>{bed.description}</p>
    </section>
    {manning && <p>{s.manning(number(manning.default.n))}</p>}
    <details>
      <summary>{s.boundaries}</summary>
      <ul className="boundary-list" aria-label={s.boundaryList}>
        {study.conditions.boundaries.map(segment => <li key={`${segment.edge}-${segment.start_index}`}>
          <span>{common.segment(common.edges[segment.edge], segment.start_index + 1, segment.end_index_exclusive)}</span>
          <strong>{common.boundaries[boundaryType(segment.condition)]}</strong>
        </li>)}
      </ul>
    </details>
  </section>
}
