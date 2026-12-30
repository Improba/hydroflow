import type { FieldKind } from './grid.ts'
import { depthBands, scalarBands, velocityBands } from './rasters.ts'

const labels = {
  depth: ['<0.25', '0.25–1', '1–3', '≥3'],
  velocity: ['<−3', '−3 to −1.5', '−1.5 to −0.5', '−0.5 to 0.5', '0.5 to 1.5', '1.5 to 3', '≥3'],
  scalar: ['Negative', 'Zero', 'Positive'],
}

const titles = { depth: 'Water depth', velocity: 'Velocity', scalar: 'Signal' }
const unitsByKind = { depth: 'm', velocity: 'm/s', scalar: '' }

export function MapLegend({ kind, label, units, contourInterval }: {
  kind: FieldKind
  label?: string
  units?: string
  contourInterval?: number | null
}) {
  const palette = { depth: depthBands, velocity: velocityBands, scalar: scalarBands }[kind]
  const unitLabel = units ?? unitsByKind[kind]
  return (
    <div className="studio-map-legend" aria-label="Map legend">
      <b>{label ?? titles[kind]}{unitLabel ? ` (${unitLabel})` : ''}</b>
      <span className="studio-map-legend-values">
        {palette.colours.map((colour, index) => <span key={colour}><i style={{ backgroundColor: colour }} />{labels[kind][index]}</span>)}
      </span>
      <span className="studio-map-legend-values">
        {kind !== 'scalar' && <span><i className="studio-map-key-dry" />Dry</span>}
        <span><i className="studio-map-key-missing" />Missing</span>
        {contourInterval && <span>Terrain contours every {contourInterval} m</span>}
      </span>
    </div>
  )
}
