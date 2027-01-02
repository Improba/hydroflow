import { exact, t } from '../lang/index.ts'
import type { MapApplicability } from './exclusions.ts'
import type { FieldKind } from './grid.ts'
import { fieldBands } from './rasters.ts'

const unitsByKind = { depth: 'm', velocity: 'm/s', scalar: '', speed: 'm/s', extent: '' }

function ApplicabilityKey({ applicability }: { applicability: MapApplicability }) {
  const s = t().map
  if (applicability.kind === 'unverified') return <span className="studio-map-applicability" data-testid="map-applicability" data-status="unverified">
    {s.unverified(t().common.mask[applicability.reason])}
  </span>
  return <span className="studio-map-applicability" data-testid="map-applicability" data-status="registered">
    {applicability.excluded ? <><i className="studio-map-key-excluded" aria-hidden="true" />{s.exclusion}</>
      : s.noExclusion}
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
  const s = t().map
  const contours = contourInterval ? s.contours(exact(contourInterval)) : ''
  const unitLabel = units ?? (kind ? unitsByKind[kind] : '')
  return (
    <div className="studio-map-legend" role="group" aria-label={s.legend}>
      {kind ? <div className="studio-map-field-legend">
        <b>{label ?? s.titles[kind]}{unitLabel ? ` (${unitLabel})` : ''}</b>
        <span className="studio-map-legend-values">
          {fieldBands[kind].colours.map((colour, index) => <span key={colour}><i style={{ backgroundColor: colour }} />{s.bands[kind][index]}</span>)}
        </span>
        <span className="studio-map-legend-values">
          {kind !== 'scalar' && <span><i className="studio-map-key-dry" />{s.dry}</span>}
          <span><i className="studio-map-key-missing" />{s.missing}</span>
          {(kind === 'velocity' || kind === 'speed') && <span><i style={{ backgroundColor: '#968ea3' }} />{s.unknown}</span>}
          {contours && <span>{contours}</span>}
        </span>
      </div> : contours && <div className="studio-map-field-legend">{contours}</div>}
      {applicability && <ApplicabilityKey applicability={applicability} />}
    </div>
  )
}
