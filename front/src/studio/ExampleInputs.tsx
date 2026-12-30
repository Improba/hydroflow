import { boundaryType, boundaryTypes, edgeNames } from '../prepare/conditions-model.ts'
import { bedName } from '../prepare/TerrainFacts.tsx'
import type { Study } from './api.ts'
import { bridgeInflow, reyranBed } from './example-studies.ts'
import { number } from './grid.ts'
import './study-tools.css'

export function BridgeInput({ study }: { study: Study }) {
  const inflow = bridgeInflow(study)
  if (!inflow) return null
  const { signal, label } = inflow
  return <section className="example-inputs" aria-label="West boundary incoming flow" data-testid="bridge-inflow">
    <h3>{label}</h3>
    <p>Prescribed discharge per metre of the west boundary.</p>
    {'constant' in signal ? <p>{number(signal.constant)} m²/s</p> : <details>
      <summary>Input series ({signal.series.samples.length} samples)</summary>
      <table className="inflow-samples" aria-label="West boundary input series">
        <thead><tr><th scope="col">Elapsed time (s)</th><th scope="col">Inflow (m²/s)</th></tr></thead>
        <tbody>{signal.series.samples.map(sample => <tr key={sample.time_s}>
          <td>{number(sample.time_s)}</td><td>{number(sample.value)}</td>
        </tr>)}</tbody>
      </table>
      <p>{signal.series.interpolation === 'linear' ? 'Linear interpolation' : 'Hold each value'} between input samples.</p>
    </details>}
  </section>
}

export function ReyranAssumptions({ study }: { study: Study }) {
  const bed = reyranBed(study)
  if (!bed) return null
  const manning = 'dry_depth' in study.numerics ? study.numerics.manning : undefined
  return <section className="example-inputs" aria-label="Fictional Reyran gorge exercise" data-testid="reyran-assumptions">
    <h3>Fictional Reyran gorge exercise</h3>
    <section aria-label="Riverbed declaration">
      <h4>Bed elevation source</h4>
      <p><strong>{bedName(bed)}</strong> · Original study declaration</p>
      <p>{bed.description}</p>
    </section>
    {manning && <p>Default Manning n {number(manning.default.n)} s/m⅓</p>}
    <details>
      <summary>Boundary assumptions in this study</summary>
      <ul className="boundary-list" aria-label="Boundary assumptions">
        {study.conditions.boundaries.map(segment => <li key={`${segment.edge}-${segment.start_index}`}>
          <span>{edgeNames[segment.edge]} · cells {segment.start_index + 1}–{segment.end_index_exclusive}</span>
          <strong>{boundaryTypes[boundaryType(segment.condition)]}</strong>
        </li>)}
      </ul>
    </details>
  </section>
}
