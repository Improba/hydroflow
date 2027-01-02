import { useId, useState } from 'react'
import { exact, t } from '../lang/index.ts'
import { number } from '../studio/grid.ts'
import { NumberInput } from '../studio/ui.tsx'
import { bedText, extentFields, readBed, terrainExtent } from './terrain.ts'
import type { Bed, Extent, TerrainFacts, TerrainProvenance } from './terrain.ts'

export function bedName(bed?: Bed) {
  return t().terrain.bed.names[bed?.kind ?? 'none']
}

export function Provenance({ entries, artefact }: { entries: TerrainProvenance[]; artefact?: string }) {
  const s = t().terrain.facts
  if (!entries.length) return <p className="editor-note">{s.noProvenance}</p>
  return <section className="terrain-sources" aria-label={s.provenance}>
    {entries.map((source, index) => <div className="terrain-source" key={`${source.input_sha256}-${index}`}>
      <strong>{source.source}</strong>
      <dl className="terrain-facts">
        <dt>{s.licence}</dt><dd>{source.licence}</dd>
        <dt>{s.edition}</dt><dd>{source.source_date}</dd>
        {source.attribution && <><dt>{s.attribution}</dt><dd>{source.attribution}</dd></>}
      </dl>
      <details className="terrain-evidence">
        <summary>{s.sourceEvidence}{entries.length > 1 && s.tile(index + 1)}</summary>
        <dl className="terrain-facts">
          <dt>{s.projectionEvidence}</dt><dd>{s.evidence[source.horizontal_reference]}</dd>
          <dt>{s.datumEvidence}</dt><dd>{source.vertical_reference?.evidence ?? s.fromFile}</dd>
          {source.archive_member && <><dt>{s.member}</dt><dd>{source.archive_member}</dd></>}
          {source.source_url && <><dt>{s.url}</dt><dd className="terrain-wrap">{source.source_url}</dd></>}
          {source.licence_url && <><dt>{s.licenceUrl}</dt><dd className="terrain-wrap">{source.licence_url}</dd></>}
          <dt>{s.changes}</dt><dd>{source.transformations.map(value => s.transformations[value]).join(t().common.list) || s.native}</dd>
          <dt>{s.inputDigest}</dt><dd><code>{source.input_sha256}</code></dd>
          <dt>{s.rasterDigest}</dt><dd><code>{source.raster_sha256}</code></dd>
          {artefact && <><dt>{s.importDigest}</dt><dd><code>{artefact}</code></dd></>}
        </dl>
      </details>
    </div>)}
  </section>
}

export function TerrainFactsPanel({ facts }: { facts: TerrainFacts }) {
  const { grid, horizontal_epsg: epsg, vertical_epsg: vertical, quality, provenance, artefact } = facts
  const { min_elevation_m: min, max_elevation_m: max, missing_extent: missing, no_data: marker } = quality
  const bounds = terrainExtent(grid)
  const { terrain: { facts: s }, common } = t()
  return <>
    <dl className="terrain-facts">
      <dt>{s.grid}</dt><dd>{common.cells(`${number(grid.columns)} × ${number(grid.rows)}`)} · {number(grid.cell_width_m)} × {number(grid.cell_height_m)} m</dd>
      <dt>{s.projection}</dt><dd>{epsg === 2154 ? 'Lambert-93 · ' : ''}EPSG:{epsg}</dd>
      <dt>{s.datum}</dt><dd>{vertical ? `${vertical === 5720 ? 'NGF-IGN69 · ' : ''}EPSG:${vertical}` : s.unknown}</dd>
      <dt>{s.range}</dt><dd>{min !== undefined && max !== undefined ? s.between(number(min), number(max)) : common.unavailable}</dd>
      <dt>{s.valid}</dt><dd>{number(quality.valid_cells)}</dd>
      <dt>{s.missing}</dt><dd className={quality.missing_cells ? 'terrain-gaps' : undefined}>{number(quality.missing_cells)}
        {quality.missing_cells > 0 && s.across(quality.rows_with_missing_cells, number(quality.rows_with_missing_cells))}</dd>
      {marker && <><dt>{s.noData}</dt><dd>{marker.kind === 'nan' ? 'NaN' : number(marker.value)}</dd></>}
      {missing && <><dt>{s.noDataBounds}</dt><dd>{s.block(missing.first_column + 1, missing.last_column + 1, missing.first_row + 1, missing.last_row + 1)}</dd></>}
    </dl>
    <details className="terrain-grid-details terrain-evidence">
      <summary>{s.placement}</summary>
      <dl className="terrain-facts">
        <dt>{s.easting}</dt><dd>{s.between(exact(bounds.min_easting_m), exact(bounds.max_easting_m))}</dd>
        <dt>{s.northing}</dt><dd>{s.between(exact(bounds.min_northing_m), exact(bounds.max_northing_m))}</dd>
        <dt>{s.registration}</dt><dd>{grid.pixel_registration === 'cell_centre' ? s.centre : s.corner}</dd>
        <dt>{s.order}</dt><dd>{grid.row_order === 'north_to_south' ? s.northFirst : s.southFirst}</dd>
      </dl>
    </details>
    <Provenance entries={provenance} artefact={artefact} />
  </>
}

export function BedFields({ initial, allowBathymetry = true }: { initial?: Bed; allowBathymetry?: boolean }) {
  const [kind, setKind] = useState<Bed['kind']>(initial?.kind ?? 'assumption')
  const s = t().terrain.bed
  const id = useId()
  const rationale = initial ? s.loaded : s.startAssumed
  return <div className="terrain-bed-fields">
    {allowBathymetry ? <label className="editor-field"><span id={`${id}-kind`}>{s.declaration}</span>
      <select name="bed_kind" value={kind} aria-labelledby={`${id}-kind`} aria-describedby={id} data-default={initial?.kind ?? 'assumption'} data-rationale={rationale}
        onChange={event => setKind(event.currentTarget.value === 'bathymetry' ? 'bathymetry' : 'assumption')}>
        <option value="assumption">{s.assumption}</option><option value="bathymetry">{s.names.bathymetry}</option>
      </select>
      <small id={id} className="editor-note">{rationale}</small>
    </label> : <>
      <input type="hidden" name="bed_kind" value="assumption" />
      <p className="editor-note" id={id}>{s.explicit}</p>
    </>}
    <label className="editor-field"><span id={`${id}-label`}>{kind === 'bathymetry' ? s.source : s.description}</span>
      <input key={kind} name="bed_text" required maxLength={160} aria-labelledby={`${id}-label`} aria-describedby={`${id}-bed`}
        defaultValue={initial?.kind === kind ? bedText(initial) : undefined}
        data-default={initial?.kind === kind ? bedText(initial) : undefined}
        data-rationale={initial?.kind === kind ? rationale : undefined} />
      <small id={`${id}-bed`} className="editor-note">{initial?.kind === kind && `${rationale} `}{kind === 'bathymetry'
        ? s.cite
        : s.explain}</small>
    </label>
  </div>
}

export function readBedForm(values: FormData) {
  return readBed(values.get('bed_kind') === 'bathymetry' ? 'bathymetry' : 'assumption', String(values.get('bed_text') ?? ''))
}

export function TerrainExtentFields({ initial, rationale }: { initial?: Extent; rationale?: string }) {
  const s = t().terrain.extent
  const id = useId()
  return <fieldset className="terrain-extent">
    <legend>{s.title}</legend>
    <div className="terrain-pairs">{extentFields.map(key => <label className="editor-field" key={key}>{s.fields[key]}
      <NumberInput name={key} required initial={initial && String(initial[key])}
        data-default={initial && exact(initial[key])} data-rationale={initial ? rationale : undefined}
        aria-describedby={rationale ? id : undefined} />
    </label>)}</div>
    {rationale && <p className="editor-note" id={id}>{rationale}</p>}
  </fieldset>
}
