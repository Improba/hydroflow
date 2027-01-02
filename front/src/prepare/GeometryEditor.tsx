import { useEffect, useMemo, useState } from 'react'
import { exact, message, say, t } from '../lang/index.ts'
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
  return t().common.rowColumn(cell.row + 1, cell.column + 1)
}

function location(point: Point) {
  return t().prepare.geometry.place(exact(point.easting_m), exact(point.northing_m))
}

export function GeometryEditor({ study, change, locked, selected, onPendingChange, onCropPreview }: Props) {
  const s = t().prepare.geometry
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
      setNotice({ group: 'domain', message: message(texts => texts.prepare.geometry.cropped) })
    } else setNotice({ group: 'domain', message: message(texts => texts.prepare.geometry.full) })
    clearCrop()
  }

  function edit(next: ObservationDraft) {
    setNotice(null)
    setDraft(next)
  }

  function updateObservation(next: Study) {
    const kind = draft?.kind ?? 'probe'
    const before = probes.length + sections.length
    const after = (next.domain.probes?.length ?? 0) + (next.domain.sections?.length ?? 0)
    change(next)
    setDraft(null)
    setNotice({ group: 'observations', message: message(texts => texts.prepare.geometry[kind][after < before ? 'removed' : 'saved']) })
  }

  return <div className="geometry-editor" data-testid="geometry-editor">
    <p className="geometry-selection" data-testid="geometry-selected-cell" role="status">
      {cell ? <><strong>{cellLabel(cell)}</strong><span>{location({ easting_m: cell.x, northing_m: cell.y })} m</span></>
        : s.pick}
    </p>
    <section className="editor-group" aria-label={s.domain} data-testid="geometry-crop">
      <div className="geometry-heading">
        <h3>{s.domain}</h3>
        <span>EPSG:{crs.epsg}</span>
      </div>
      <p className="geometry-size"><strong>{grid.columns} × {grid.rows}</strong> {s.cells}
        <span>{number(grid.columns * grid.cell_width_m)} × {number(grid.rows * grid.cell_height_m)} m</span></p>
      <p className="editor-note">{s.corners}</p>
      <div className="geometry-corners">
        <div>
          {first && <span>{cellLabel(first)}</span>}
          <button className="button" type="button" disabled={locked || !cell || !!draft} onClick={() => {
            setNotice(null)
            setFirst(cell)
            setOpposite(null)
            setError('')
          }}>{s.first}</button>
        </div>
        {first && <div>
          {opposite && <span>{cellLabel(opposite)}</span>}
          <button className="button" type="button" disabled={locked || !cell} onClick={() => {
            setOpposite(cell)
            setError('')
          }}>{s.opposite}</button>
        </div>}
      </div>
      {crop && <>
        <p className="geometry-size"><strong>{crop.right - crop.left} × {crop.bottom - crop.top}</strong> {s.previewCells}</p>
        <p className="editor-note">{s.walls}</p>
      </>}
      {error && <p className="editor-error" role="alert">{say(error)}</p>}
      {first && <div className="geometry-actions">
        <button className="button primary" type="button" disabled={locked || !crop} onClick={applyCrop}>{s.apply}</button>
        <button className="button" type="button" disabled={locked} onClick={clearCrop}>{s.cancelCrop}</button>
      </div>}
      {notice?.group === 'domain' && <p className="geometry-notice" role="status">{say(notice.message)}</p>}
    </section>
    <section className="editor-group" aria-label={s.observations}>
      <div className="geometry-heading">
        <h3>{s.observations}</h3>
        <span>{probes.length + sections.length}</span>
      </div>
      <p className="editor-note">{s.exact(crs.epsg)}</p>
      {draft && <GeometryObservation study={study} draft={draft} selected={cell} locked={locked}
        cancel={() => setDraft(null)} change={updateObservation} />}
      {notice?.group === 'observations' && <p className="geometry-notice" role="status">{say(notice.message)}</p>}
      {(probes.length > 0 || sections.length > 0) && <ul className="geometry-observations">
        {probes.map(probe => <li key={probe.id}>
          <span className="geometry-symbol geometry-symbol-probe" aria-hidden />
          <div><strong>{probe.id}</strong><span>{s.probe.one} · {location(probe.point)} m</span></div>
          <button className="button" type="button" aria-label={`${s.probe.change} ${probe.id}`} disabled={locked || pending}
            onClick={() => edit({ kind: 'probe', original: probe })}>{s.edit}</button>
        </li>)}
        {sections.map(section => <li key={section.id}>
          <span className="geometry-symbol geometry-symbol-section" aria-hidden />
          <div><strong>{section.id}</strong><span>{s.section.one} · {number(Math.hypot(section.end.easting_m - section.start.easting_m, section.end.northing_m - section.start.northing_m))} m</span></div>
          <button className="button" type="button" aria-label={`${s.section.change} ${section.id}`} disabled={locked || pending}
            onClick={() => edit({ kind: 'section', original: section })}>{s.edit}</button>
        </li>)}
      </ul>}
      {!draft && <div className="geometry-actions">
          <button className="button" type="button" disabled={locked || pending} onClick={() => edit({ kind: 'probe' })}>{s.probe.add}</button>
          <button className="button" type="button" disabled={locked || pending} onClick={() => edit({ kind: 'section' })}>{s.section.add}</button>
        </div>}
    </section>
  </div>
}
