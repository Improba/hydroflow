import type { MapApplicability } from './exclusions.ts'
import type { FieldKind } from './grid.ts'
import { fieldBands } from './rasters.ts'

const labels = {
  depth: ['<0.25', '0.25–1', '1–3', '≥3'],
  velocity: ['<−3', '−3 to −1.5', '−1.5 to −0.5', '−0.5 to 0.5', '0.5 to 1.5', '1.5 to 3', '≥3'],
  scalar: ['Negative', 'Zero', 'Positive'],
  speed: ['<0.5', '0.5–1.5', '1.5–3', '≥3'],
  extent: ['Inundated'],
}

const titles = { depth: 'Water depth', velocity: 'Velocity', scalar: 'Signal', speed: 'Speed', extent: 'Inundation extent' }
const unitsByKind = { depth: 'm', velocity: 'm/s', scalar: '', speed: 'm/s', extent: '' }

function ApplicabilityKey({ applicability }: { applicability: MapApplicability }) {
  if (applicability.kind === 'unverified') return <span className="studio-map-applicability" data-testid="map-applicability" data-status="unverified">
    Applicability unverified · {applicability.reason === 'missing_mask' ? 'No exclusion mask' : 'Uncertain mask registration'}
  </span>
  return <span className="studio-map-applicability" data-testid="map-applicability" data-status="registered">
    {applicability.excluded ? <><i className="studio-map-key-excluded" aria-hidden="true" />Registered exclusion</>
      : 'Registered mask has no excluded cells'}
  </span>
}

export function MapLegend({ kind, label, units, contourInterval, applicability }: {
  kind?: FieldKind
  label?: string
  units?: string
  contourInterval?: number | null
  applicability?: MapApplicability
}) {
  if (!kind && !contourInterval && !applicability) return null
  const unitLabel = units ?? (kind ? unitsByKind[kind] : '')
  return (
    <div className="studio-map-legend" role="group" aria-label="Map legend">
      {kind ? <div className="studio-map-field-legend">
        <b>{label ?? titles[kind]}{unitLabel ? ` (${unitLabel})` : ''}</b>
        <span className="studio-map-legend-values">
          {fieldBands[kind].colours.map((colour, index) => <span key={colour}><i style={{ backgroundColor: colour }} />{labels[kind][index]}</span>)}
        </span>
        <span className="studio-map-legend-values">
          {kind !== 'scalar' && <span><i className="studio-map-key-dry" />Dry</span>}
          <span><i className="studio-map-key-missing" />Missing</span>
          {contourInterval && <span>Terrain contours every {contourInterval} m</span>}
        </span>
      </div> : contourInterval && <div className="studio-map-field-legend">Terrain contours every {contourInterval} m</div>}
      {applicability && <ApplicabilityKey applicability={applicability} />}
    </div>
  )
}
