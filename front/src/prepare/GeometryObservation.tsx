import { useEffect, useId, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import type { MapCell } from '../map/grid.ts'
import type { Study } from '../studio/api.ts'
import { observationError } from './geometry.ts'
import type { Point, Probe, Section } from './geometry.ts'

export type ObservationDraft =
  | { kind: 'probe'; original?: Probe }
  | { kind: 'section'; original?: Section }

type CoordinateFields = [easting: string, northing: string]
const savedValueReason = 'The current study provides these values when you edit an observation.'

function fields(point?: Point): CoordinateFields {
  return point ? [String(point.easting_m), String(point.northing_m)] : ['', '']
}

function point([easting, northing]: CoordinateFields): Point {
  const decimal = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/
  const coordinate = (value: string) => decimal.test(value.trim()) ? Number(value) : NaN
  return { easting_m: coordinate(easting), northing_m: coordinate(northing) }
}

interface PointFieldsProps {
  label: 'Probe' | 'Start' | 'End'
  coordinates: CoordinateFields
  original?: Point
  selected: MapCell | null
  onChange: (coordinates: CoordinateFields) => void
}

function PointFields({ label, coordinates, original, selected, onChange }: PointFieldsProps) {
  const saved = original ? { 'data-default': 'true', 'data-rationale': savedValueReason } : {}
  return <div className="geometry-point">
    <div className="geometry-coordinate-pair">
      <label className="editor-field">
        {label} easting (m)
        <input {...saved} inputMode="decimal" value={coordinates[0]} onChange={event => onChange([event.target.value, coordinates[1]])} />
      </label>
      <label className="editor-field">
        {label} northing (m)
        <input {...saved} inputMode="decimal" value={coordinates[1]} onChange={event => onChange([coordinates[0], event.target.value])} />
      </label>
    </div>
    <button className="button geometry-use-cell" type="button" disabled={!selected} onClick={() => {
      if (selected) onChange([String(selected.x), String(selected.y)])
    }}>Use selected cell for {label.toLowerCase()}</button>
  </div>
}

interface ObservationFormProps {
  study: Study
  draft: ObservationDraft
  selected: MapCell | null
  locked: boolean
  cancel: () => void
  change: (next: Study) => void
}

export function GeometryObservation({ study, draft, selected, locked, cancel, change }: ObservationFormProps) {
  const errorId = useId()
  const nameInput = useRef<HTMLInputElement>(null)
  const { kind, original } = draft
  const firstPoint = draft.kind === 'probe' ? draft.original?.point : draft.original?.start
  const secondPoint = draft.kind === 'section' ? draft.original?.end : undefined
  const [name, setName] = useState(original?.id ?? '')
  const [first, setFirst] = useState(() => fields(firstPoint))
  const [second, setSecond] = useState(() => fields(secondPoint))
  const [submitted, setSubmitted] = useState(false)
  const label = kind === 'probe' ? 'Probe' : 'Section'
  const item: Probe | Section = kind === 'probe'
    ? { id: name, point: point(first) }
    : { id: name, start: point(first), end: point(second) }
  const error = submitted ? observationError(study.domain, item, original?.id ?? null) : null
  useEffect(() => { nameInput.current?.focus() }, [])

  function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (locked) return
    if (observationError(study.domain, item, original?.id ?? null)) {
      setSubmitted(true)
      return
    }
    function replace<T extends Probe | Section>(existing: T[], next: T) {
      return original ? existing.map(entry => entry.id === original.id ? next : entry) : [...existing, next]
    }
    const domain = 'point' in item
      ? { ...study.domain, probes: replace(study.domain.probes ?? [], item) }
      : { ...study.domain, sections: replace(study.domain.sections ?? [], item) }
    change({ ...study, domain })
  }

  function remove() {
    if (locked || !original) return
    const domain = { ...study.domain }
    if (kind === 'probe') {
      const remaining = domain.probes?.filter(entry => entry.id !== original.id)
      if (remaining?.length) domain.probes = remaining
      else delete domain.probes
    } else {
      const remaining = domain.sections?.filter(entry => entry.id !== original.id)
      if (remaining?.length) domain.sections = remaining
      else delete domain.sections
    }
    change({ ...study, domain })
  }

  return <form data-testid="geometry-observation" onSubmit={save} aria-describedby={error ? errorId : undefined}>
    <fieldset className="geometry-observation-fields" disabled={locked}>
      <legend>{original ? 'Edit' : 'New'} {kind}</legend>
      {original && <p className="editor-note">{savedValueReason}</p>}
      <label className="editor-field">
        {label} name
        <input ref={nameInput} value={name} onChange={event => setName(event.target.value)}
          data-default={original ? 'true' : undefined} data-rationale={original ? savedValueReason : undefined} />
      </label>
      <PointFields label={kind === 'probe' ? 'Probe' : 'Start'} coordinates={first} original={firstPoint} selected={selected} onChange={setFirst} />
      {kind === 'section' && <PointFields label="End" coordinates={second} original={secondPoint} selected={selected} onChange={setSecond} />}
      {error && <p className="editor-error" id={errorId} role="alert">{error}</p>}
      <div className="geometry-actions">
        <button className="button primary" type="submit">Save {kind}</button>
        <button className="button" type="button" onClick={cancel}>Cancel</button>
      </div>
      {original && <button className="geometry-remove" type="button" onClick={remove}>Remove {kind}</button>}
    </fieldset>
  </form>
}
