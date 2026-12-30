import { Fragment, memo, useMemo, useState } from 'react'
import type { Study } from '../studio/api.ts'
import { number } from '../studio/grid.ts'
import { coordinates, differingAssumptions, entryAt, humanName, previewIndices, record } from './assumptions.ts'
import type { ListChange } from './assumptions.ts'
import { sameValue } from './model.ts'
import type { Pair } from './model.ts'

const pageSize = 12

function Pagination({ page, count, label, choose }: { page: number; count: number; label: string; choose: (page: number) => void }) {
  const max = Math.ceil(count / pageSize)
  if (max < 2) return null
  return <div className="assumption-pager" role="group" aria-label={label}>
    <button className="button" type="button" disabled={page === 0} onClick={() => choose(page - 1)}>Previous page</button>
    <form onSubmit={event => {
      event.preventDefault()
      const requested = Number(new FormData(event.currentTarget).get('page'))
      if (Number.isInteger(requested) && requested >= 1 && requested <= max) choose(requested - 1)
    }}>
      <label>Page <input key={page} name="page" type="number" min={1} max={max} defaultValue={page + 1}
        aria-label={`Page number for ${label}`} required /> of {number(max)}</label>
      <button className="button" type="submit">Go to page</button>
    </form>
    <button className="button" type="button" disabled={page + 1 === max} onClick={() => choose(page + 1)}>Next page</button>
    <span role="status">{number(page * pageSize + 1)}–{number(Math.min((page + 1) * pageSize, count))} of {number(count)} shown</span>
  </div>
}

function Entries({ values }: { values: unknown[] }) {
  const [open, setOpen] = useState(false)
  const [page, choose] = useState(0)
  return <details onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>{number(values.length)} entries</summary>
    {open && <>
      <ol className="assumption-entries" start={page * pageSize + 1}>
        {values.slice(page * pageSize, (page + 1) * pageSize).map((value, i) => <li key={i}><Value value={value} /></li>)}
      </ol>
      <Pagination page={page} count={values.length} label="Recorded entries" choose={choose} />
    </>}
  </details>
}

function Value({ value, unit, mask }: { value: unknown; unit?: string; mask?: boolean }) {
  if (value === undefined || value === null) return 'None recorded'
  if (typeof value === 'boolean') return mask ? value ? 'Excluded' : 'Clear' : value ? 'Yes' : 'No'
  if (typeof value === 'number') return <span title={String(value)}>{String(value)}{unit && ` ${unit}`}</span>
  if (typeof value === 'string') return value
  if (Array.isArray(value)) return value.length ? <Entries values={value} /> : 'No entries'
  const fields = record(value)
  if (!fields) return 'Unavailable'
  if (typeof fields.time_s === 'number' && typeof fields.value === 'number') {
    return <><Value value={fields.value} unit={unit} /> at {fields.time_s} s</>
  }
  return <dl className="assumption-facts">{Object.entries(fields).map(([field, item]) =>
    <div key={field}><dt>{humanName(field)}</dt><dd><Value value={item} /></dd></div>)}</dl>
}

type Mask = NonNullable<Study['domain']['exclusion_mask']>

function MaskValue({ mask }: { mask?: Mask }) {
  const excluded = useMemo(() => mask?.excluded.reduce((count, item) => count + Number(item), 0) ?? 0, [mask])
  if (!mask) return 'No exclusion mask'
  const { registration, provenance } = mask
  return <div className="assumption-mask">
    <strong>{registration.kind === 'registered' ? 'Registered exclusion mask' : 'Unverified exclusion mask'}</strong>
    <p>{number(excluded)} of {number(mask.excluded.length)} cells excluded</p>
    <details>
      <summary>Mask details</summary>
      <dl className="assumption-facts">
        <div><dt>Source</dt><dd>{provenance.source}</dd></div>
        <div><dt>Description</dt><dd>{provenance.description}</dd></div>
        {provenance.source_sha256 && <div><dt>Source SHA-256</dt><dd>{provenance.source_sha256}</dd></div>}
        {registration.kind === 'unverified' ? <div><dt>Registration reason</dt><dd>{registration.reason}</dd></div>
          : <><div><dt>Projected CRS</dt><dd>EPSG:{registration.projected_crs.epsg}</dd></div>
            <div><dt>Registration grid</dt><dd><Value value={registration.grid} /></dd></div></>}
      </dl>
    </details>
  </div>
}

function ChangeRows({ change, studies, indices, preview }: {
  change: ListChange; studies: Pair<Study>; indices: readonly number[]; preview?: boolean
}) {
  const [studyA, studyB] = studies
  const aligned = sameValue(studyA.domain.grid, studyB.domain.grid)
    && sameValue(studyA.domain.projected_crs, studyB.domain.projected_crs)
  const mask = change.path === 'domain.exclusion_mask.excluded'
  return <table className="assumption-list" aria-label={`${change.label}${preview ? ' preview' : ' changes'}`}
    data-testid={preview ? 'assumption-change-preview' : 'assumption-change-list'}>
    <thead><tr><th scope="col">{change.cell ? 'Location' : 'Entry'}</th><th scope="col">A · Original</th><th scope="col">B · Variant</th></tr></thead>
    <tbody>{indices.map(index => {
      const a = entryAt(change.left, index)
      const b = entryAt(change.right, index)
      const placeA = change.cell ? coordinates(studyA, index) : null
      const placeB = change.cell ? coordinates(studyB, index) : null
      const place = aligned ? placeA ?? placeB : null
      return <tr key={index} data-entry={index}>
        <th scope="row" aria-label={place?.label} aria-description={place?.centre}>
          {place?.label ?? (change.cell ? `Stored cell ${number(index + 1)}` : `Entry ${number(index + 1)}`)}
          {place && <small>{place.centre}</small>}</th>
        <td data-side="a" data-value={typeof a === 'number' ? a : undefined}>
          {a !== undefined && !aligned && placeA && <small>{placeA.label} · {placeA.centre}</small>}
          <Value value={a} unit={change.unit} mask={mask} />
        </td>
        <td data-side="b" data-value={typeof b === 'number' ? b : undefined}>
          {b !== undefined && !aligned && placeB && <small>{placeB.label} · {placeB.centre}</small>}
          <Value value={b} unit={change.unit} mask={mask} />
        </td>
      </tr>
    })}</tbody>
  </table>
}

function ListDetails({ change, studies }: { change: ListChange; studies: Pair<Study> }) {
  const count = change.indices.length
  const [open, setOpen] = useState(false)
  const [page, choose] = useState(0)
  const preview = useMemo(() => count > 4 ? previewIndices(change) : [], [change, count])
  if (count === 0) return null
  const unit = change.cell ? 'cells' : 'entries'
  return <tr className="assumption-details"><td colSpan={3} data-list={change.path}>
    {count <= 4 ? <ChangeRows change={change} studies={studies} indices={change.indices} /> : <>
      {!open && <div className="assumption-preview">
        <p>Two of {number(count)} changed {unit}</p>
        <ChangeRows change={change} studies={studies} indices={preview} preview />
      </div>}
      <details onToggle={event => setOpen(event.currentTarget.open)}>
        <summary>Inspect {number(count)} changed {unit}</summary>
        {open && <>
          <ChangeRows change={change} studies={studies} indices={change.indices.slice(page * pageSize, (page + 1) * pageSize)} />
          <Pagination page={page} count={count} label={change.label} choose={choose} />
        </>}
      </details>
    </>}
  </td></tr>
}

function ListSummary({ value, change }: { value: unknown; change: ListChange }) {
  if (!Array.isArray(value)) return <Value value={value} unit={change.unit} />
  const unit = change.cell ? value.length === 1 ? 'cell' : 'cells' : value.length === 1 ? 'entry' : 'entries'
  return <>{number(value.length)} {unit} recorded</>
}

export const Assumptions = memo(function Assumptions({ left, right }: { left: Study; right: Study }) {
  const changes = useMemo(() => differingAssumptions(left, right), [left, right])
  const [page, choose] = useState(0)
  return <section className="surface" aria-labelledby="assumptions-title">
    <div className="panel-heading"><h2 id="assumptions-title">Differing assumptions</h2></div>
    {changes.length ? <div className="comparison-table assumption-table" role="region" aria-label="Differing assumptions" tabIndex={0}>
      <table data-testid="assumption-differences" aria-labelledby="assumptions-title">
        <thead><tr><th scope="col">Setting</th><th scope="col">A · Original</th><th scope="col">B · Variant</th></tr></thead>
        <tbody>{changes.slice(page * pageSize, (page + 1) * pageSize).map(change => <Fragment key={change.path}>
          <tr data-setting={change.path}>
            <th scope="row" aria-label={change.unit ? `${change.label} (${change.unit})` : change.label}
              aria-describedby={change.kind === 'list' ? `assumption-count-${change.path}` : undefined}>
              {change.label}{change.unit && ` (${change.unit})`}
              {change.kind === 'list' && <small id={`assumption-count-${change.path}`}>{number(change.indices.length)} changed {
                change.cell ? change.indices.length === 1 ? 'cell' : 'cells' : change.indices.length === 1 ? 'entry' : 'entries'
              }</small>}
            </th>
            {([change.left, change.right] as const).map((value, index) => <td key={index}>
              {change.kind === 'list' ? <ListSummary value={value} change={change} />
                : change.kind === 'mask' ? <MaskValue mask={value as Mask | undefined} />
                  : <Value value={value} unit={change.sideUnits?.[index] ?? change.unit} />}
            </td>)}
          </tr>
          {change.kind === 'list' && <ListDetails change={change} studies={[left, right]} />}
        </Fragment>)}</tbody>
      </table>
      <Pagination page={page} count={changes.length} label="Differing assumptions" choose={choose} />
    </div> : <p className="comparison-note">The recorded assumptions match.</p>}
  </section>
})
