import { useEffect, useMemo, useState } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import type { MapBounds } from '../map/geometry-overlay.ts'
import type { Study } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { GeometryObservation } from './GeometryObservation.tsx'
import type { ObservationDraft } from './GeometryObservation.tsx'
import { bounds, cropBetween, cropStudy, selection } from './geometry.ts'
import type { Point } from './geometry.ts'
import './geometry.css'

interface Props {
  study: Study
  change: (next: Study) => void
  locked: boolean
  selected: MapCell | null
  onPendingChange?: (pending: boolean) => void
  onCropPreview?: (preview: MapBounds | null) => void
}

function cellLabel(cell: MapCell) {
  return `Row ${cell.row + 1}, column ${cell.column + 1}`
}

function location(point: Point) {
  return `${number(point.easting_m)} E, ${number(point.northing_m)} N`
}

export function GeometryEditor({ study, change, locked, selected, onPendingChange, onCropPreview }: Props) {
  const { grid, projected_crs: crs, probes = [], sections = [] } = study.domain
  const cell = selection(study, selected)
  const [first, setFirst] = useState<MapCell | null>(null)
  const [opposite, setOpposite] = useState<MapCell | null>(null)
  const [draft, setDraft] = useState<ObservationDraft | null>(null)
  const [error, setError] = useState('')
  const [notice, setNotice] = useState<{ group: 'domain' | 'observations'; message: string } | null>(null)
  const crop = useMemo(() => first && opposite ? cropBetween(first, opposite) : null, [first, opposite])
  const preview = useMemo(() => crop ? bounds(grid, crop) : null, [crop, grid])
  const pending = Boolean(first || draft)

  useEffect(() => { onPendingChange?.(pending) }, [onPendingChange, pending])
  useEffect(() => { onCropPreview?.(preview) }, [onCropPreview, preview])

  function clearCrop() {
    setFirst(null)
    setOpposite(null)
    setError('')
  }

  function applyCrop() {
    if (locked || !crop) return
    const result = cropStudy(study, crop)
    if (!result.study) {
      setError(result.error)
      return
    }
    if (result.study !== study) {
      change(result.study)
      setNotice({ group: 'domain', message: 'Domain cropped. Review the boundary conditions before launching.' })
    } else setNotice({ group: 'domain', message: 'The selected rectangle already covers the full domain.' })
    clearCrop()
  }

  function edit(next: ObservationDraft) {
    setNotice(null)
    setDraft(next)
  }

  function updateObservation(next: Study) {
    const noun = draft?.kind === 'section' ? 'Section' : 'Probe'
    const before = probes.length + sections.length
    const after = (next.domain.probes?.length ?? 0) + (next.domain.sections?.length ?? 0)
    change(next)
    setDraft(null)
    setNotice({ group: 'observations', message: after < before ? `${noun} removed.` : `${noun} saved.` })
  }

  return <div className="geometry-editor" data-testid="geometry-editor">
    <p className="geometry-selection" data-testid="geometry-selected-cell" role="status">
      {cell ? <><strong>{cellLabel(cell)}</strong><span>{location({ easting_m: cell.x, northing_m: cell.y })} m</span></>
        : 'Select a cell on the map. Use the arrow keys to move the selection.'}
    </p>
    <section className="editor-group" aria-label="Simulation domain" data-testid="geometry-crop">
      <div className="geometry-heading">
        <h3>Simulation domain</h3>
        <span>EPSG:{crs.epsg}</span>
      </div>
      <p className="geometry-size"><strong>{grid.columns} × {grid.rows}</strong> cells
        <span>{number(grid.columns * grid.cell_width_m)} × {number(grid.rows * grid.cell_height_m)} m</span></p>
      <p className="editor-note">Select opposite corner cells on the map to crop the domain. The crop includes both corners and keeps the original cell size.</p>
      <div className="geometry-corners">
        <div>
          {first && <span>{cellLabel(first)}</span>}
          <button className="button" type="button" disabled={locked || !cell || !!draft} onClick={() => {
            setNotice(null)
            setFirst(cell)
            setOpposite(null)
            setError('')
          }}>Use selection as first corner</button>
        </div>
        {first && <div>
          {opposite && <span>{cellLabel(opposite)}</span>}
          <button className="button" type="button" disabled={locked || !cell} onClick={() => {
            setOpposite(cell)
            setError('')
          }}>Use selection as opposite corner</button>
        </div>}
      </div>
      {crop && <>
        <p className="geometry-size"><strong>{crop.right - crop.left} × {crop.bottom - crop.top}</strong> cells in preview</p>
        <p className="editor-note">A moved wall stays closed. Keep open, prescribed and periodic edges in place.</p>
      </>}
      {error && <p className="editor-error" role="alert">{error}</p>}
      {first && <div className="geometry-actions">
        <button className="button primary" type="button" disabled={locked || !crop} onClick={applyCrop}>Apply crop</button>
        <button className="button" type="button" disabled={locked} onClick={clearCrop}>Cancel crop</button>
      </div>}
      {notice?.group === 'domain' && <p className="geometry-notice" role="status">{notice.message}</p>}
    </section>
    <section className="editor-group" aria-label="Map observations">
      <div className="geometry-heading">
        <h3>Map observations</h3>
        <span>{probes.length + sections.length}</span>
      </div>
      <p className="editor-note">Use a selected cell centre or enter exact coordinates in EPSG:{crs.epsg}.</p>
      {draft && <GeometryObservation study={study} draft={draft} selected={cell} locked={locked}
        cancel={() => setDraft(null)} change={updateObservation} />}
      {notice?.group === 'observations' && <p className="geometry-notice" role="status">{notice.message}</p>}
      {(probes.length > 0 || sections.length > 0) && <ul className="geometry-observations">
        {probes.map(probe => <li key={probe.id}>
          <span className="geometry-symbol geometry-symbol-probe" aria-hidden />
          <div><strong>{probe.id}</strong><span>Probe · {location(probe.point)} m</span></div>
          <button className="button" type="button" aria-label={`Edit probe ${probe.id}`} disabled={locked || pending}
            onClick={() => edit({ kind: 'probe', original: probe })}>Edit</button>
        </li>)}
        {sections.map(section => <li key={section.id}>
          <span className="geometry-symbol geometry-symbol-section" aria-hidden />
          <div><strong>{section.id}</strong><span>Section · {number(Math.hypot(section.end.easting_m - section.start.easting_m, section.end.northing_m - section.start.northing_m))} m</span></div>
          <button className="button" type="button" aria-label={`Edit section ${section.id}`} disabled={locked || pending}
            onClick={() => edit({ kind: 'section', original: section })}>Edit</button>
        </li>)}
      </ul>}
      {!draft && <div className="geometry-actions">
          <button className="button" type="button" disabled={locked || pending} onClick={() => edit({ kind: 'probe' })}>Add probe</button>
          <button className="button" type="button" disabled={locked || pending} onClick={() => edit({ kind: 'section' })}>Add section</button>
        </div>}
    </section>
  </div>
}
