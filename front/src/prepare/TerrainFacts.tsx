import { useId, useState } from 'react'
import { number } from '../studio/grid.ts'
import { bedText, extentFields, readBed, terrainExtent } from './terrain.ts'
import type { Bed, Extent, TerrainFacts, TerrainProvenance } from './terrain.ts'

const transformations = {
  extract_zip_member: 'ZIP member extracted',
  map_no_data_to_missing: 'No-data values mapped to missing elevations',
  mosaic_tiles: 'Tiles mosaicked',
  clip_to_extent: 'Clipped to the requested extent',
  block_average: 'Source elevations averaged within blocks',
} satisfies Record<TerrainProvenance['transformations'][number], string>

const horizontalEvidence = {
  epsg_geo_key: 'EPSG code from the GeoTIFF GeoKey',
  ign_lambert93_citation: 'IGN Lambert-93 citation in the GeoTIFF',
} satisfies Record<TerrainProvenance['horizontal_reference'], string>

export function bedName(bed?: Bed) {
  if (!bed) return 'Bed undeclared'
  return bed.kind === 'bathymetry' ? 'Supplied bathymetry' : 'Assumed bed'
}

export function Provenance({ entries, artefact }: { entries: TerrainProvenance[]; artefact?: string }) {
  if (!entries.length) return <p className="editor-note">No raster provenance is recorded for this study.</p>
  return <section className="terrain-sources" aria-label="Source provenance">
    {entries.map((source, index) => <div className="terrain-source" key={`${source.input_sha256}-${index}`}>
      <strong>{source.source}</strong>
      <dl className="terrain-facts">
        <dt>Licence</dt><dd>{source.licence}</dd>
        <dt>Edition date</dt><dd>{source.source_date}</dd>
        {source.attribution && <><dt>Attribution</dt><dd>{source.attribution}</dd></>}
      </dl>
      <details className="terrain-evidence">
        <summary>Source evidence{entries.length > 1 ? ` · tile ${index + 1}` : ''}</summary>
        <dl className="terrain-facts">
          <dt>Projection evidence</dt><dd>{horizontalEvidence[source.horizontal_reference]}</dd>
          <dt>Datum evidence</dt><dd>{source.vertical_reference?.evidence ?? 'Read from the GeoTIFF'}</dd>
          {source.archive_member && <><dt>ZIP member</dt><dd>{source.archive_member}</dd></>}
          {source.source_url && <><dt>Source URL</dt><dd className="terrain-wrap">{source.source_url}</dd></>}
          {source.licence_url && <><dt>Licence URL</dt><dd className="terrain-wrap">{source.licence_url}</dd></>}
          <dt>Transformations</dt><dd>{source.transformations.map(value => transformations[value]).join(', ') || 'Native raster values'}</dd>
          <dt>Input SHA-256</dt><dd><code>{source.input_sha256}</code></dd>
          <dt>Raster SHA-256</dt><dd><code>{source.raster_sha256}</code></dd>
          {artefact && <><dt>Import SHA-256</dt><dd><code>{artefact}</code></dd></>}
        </dl>
      </details>
    </div>)}
  </section>
}

export function TerrainFactsPanel({ facts }: { facts: TerrainFacts }) {
  const { grid, horizontal_epsg: epsg, vertical_epsg: vertical, quality, provenance, artefact } = facts
  const { min_elevation_m: min, max_elevation_m: max, missing_extent: missing, no_data: marker } = quality
  const bounds = terrainExtent(grid)
  return <>
    <dl className="terrain-facts">
      <dt>Grid</dt><dd>{number(grid.columns)} × {number(grid.rows)} cells · {number(grid.cell_width_m)} × {number(grid.cell_height_m)} m</dd>
      <dt>Projection</dt><dd>{epsg === 2154 ? 'Lambert-93 · ' : ''}EPSG:{epsg}</dd>
      <dt>Elevation datum</dt><dd>{vertical ? `${vertical === 5720 ? 'NGF-IGN69 · ' : ''}EPSG:${vertical}` : 'Unknown'}</dd>
      <dt>Elevation range</dt><dd>{min !== undefined && max !== undefined ? `${number(min)} to ${number(max)} m` : 'Unavailable'}</dd>
      <dt>Valid cells</dt><dd>{number(quality.valid_cells)}</dd>
      <dt>Missing cells</dt><dd className={quality.missing_cells ? 'terrain-gaps' : undefined}>{number(quality.missing_cells)}
        {quality.missing_cells > 0 && ` across ${number(quality.rows_with_missing_cells)} ${quality.rows_with_missing_cells === 1 ? 'row' : 'rows'}`}</dd>
      {marker && <><dt>Source no-data</dt><dd>{marker.kind === 'nan' ? 'NaN' : number(marker.value)}</dd></>}
      {missing && <><dt>No-data bounds</dt><dd>Columns {missing.first_column + 1} to {missing.last_column + 1}, rows {missing.first_row + 1} to {missing.last_row + 1} in raster order.</dd></>}
    </dl>
    <details className="terrain-grid-details terrain-evidence">
      <summary>Grid placement</summary>
      <dl className="terrain-facts">
        <dt>Easting bounds</dt><dd>{number(bounds.min_easting_m)} to {number(bounds.max_easting_m)} m</dd>
        <dt>Northing bounds</dt><dd>{number(bounds.min_northing_m)} to {number(bounds.max_northing_m)} m</dd>
        <dt>Registration</dt><dd>{grid.pixel_registration === 'cell_centre' ? 'Cell centre' : 'Cell corner'}</dd>
        <dt>Row order</dt><dd>{grid.row_order === 'north_to_south' ? 'North to south' : 'South to north'}</dd>
      </dl>
    </details>
    <Provenance entries={provenance} artefact={artefact} />
  </>
}

export function BedFields({ initial, allowBathymetry = true }: { initial?: Bed; allowBathymetry?: boolean }) {
  const [kind, setKind] = useState<Bed['kind']>(initial?.kind ?? 'assumption')
  const id = useId()
  const rationale = initial ? 'Loaded from the current study declaration.'
    : 'Start with an assumption until you can cite bathymetry already included in the grid.'
  return <div className="terrain-bed-fields">
    {allowBathymetry ? <label className="editor-field"><span id={`${id}-kind`}>Bed declaration</span>
      <select name="bed_kind" value={kind} aria-labelledby={`${id}-kind`} aria-describedby={id} data-default={initial?.kind ?? 'assumption'} data-rationale={rationale}
        onChange={event => setKind(event.currentTarget.value === 'bathymetry' ? 'bathymetry' : 'assumption')}>
        <option value="assumption">Assumption</option><option value="bathymetry">Supplied bathymetry</option>
      </select>
      <small id={id} className="editor-note">{rationale}</small>
    </label> : <>
      <input type="hidden" name="bed_kind" value="assumption" />
      <p className="editor-note" id={id}>The supplied surface requires an explicit description of how it represents the riverbed.</p>
    </>}
    <label className="editor-field"><span id={`${id}-label`}>{kind === 'bathymetry' ? 'Bathymetry source' : 'Bed assumption'}</span>
      <input key={kind} name="bed_text" required maxLength={160} aria-labelledby={`${id}-label`} aria-describedby={`${id}-bed`}
        defaultValue={initial?.kind === kind ? bedText(initial) : undefined}
        data-default={initial?.kind === kind ? bedText(initial) : undefined}
        data-rationale={initial?.kind === kind ? rationale : undefined} />
      <small id={`${id}-bed`} className="editor-note">{initial?.kind === kind && `${rationale} `}{kind === 'bathymetry'
        ? 'Cite the riverbed survey already incorporated in these elevations and its datum.'
        : 'Explain how the elevations represent the bed, including any treatment of surveyed water surfaces.'}</small>
    </label>
  </div>
}

export function readBedForm(values: FormData) {
  return readBed(values.get('bed_kind') === 'bathymetry' ? 'bathymetry' : 'assumption', String(values.get('bed_text') ?? ''))
}

export function TerrainExtentFields({ initial, rationale }: { initial?: Extent; rationale?: string }) {
  const id = useId()
  return <fieldset className="terrain-extent">
    <legend>Requested extent · Lambert-93</legend>
    <div className="terrain-pairs">{extentFields.map(([key, label]) => <label className="editor-field" key={key}>{label}
      <input name={key} type="number" step="any" required defaultValue={initial?.[key]}
        data-default={initial?.[key]} data-rationale={initial ? rationale : undefined}
        aria-describedby={rationale ? id : undefined} />
    </label>)}</div>
    {rationale && <p className="editor-note" id={id}>{rationale}</p>}
  </fieldset>
}
