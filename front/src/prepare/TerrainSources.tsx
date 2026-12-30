import { useEffect, useId, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import { BedFields, readBedForm, TerrainExtentFields, TerrainFactsPanel } from './TerrainFacts.tsx'
import { ignDomain, importedDomain, importFacts, inspectTerrain } from './terrain-api.ts'
import { readExtent, reyranExtent, terrainExtent } from './terrain.ts'
import type { TerrainCandidate } from './terrain.ts'

type Task = (message: string, work: (signal: AbortSignal, progress: (message: string) => void) => Promise<void>) => void

type SourceProps = {
  disabled: boolean
  run: Task
  prepare: (candidate: TerrainCandidate) => void
  dirty: () => void
}

const inputText = (values: FormData, key: string) => String(values.get(key) ?? '').trim()

export function TerrainImport({ disabled, run, prepare, dirty, empty }: SourceProps & { empty: boolean }) {
  const [imported, setImported] = useState<Awaited<ReturnType<typeof inspectTerrain>> | null>(null)
  const [crop, setCrop] = useState(false)
  const id = useId()
  const inspected = useRef<HTMLHeadingElement>(null)
  const [filename, setFilename] = useState('')
  useEffect(() => {
    if (!imported || !inspected.current) return
    inspected.current.focus({ preventScroll: true })
    inspected.current.scrollIntoView({ block: 'start', behavior: 'instant' })
  }, [imported])

  const inspect = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const values = new FormData(event.currentTarget)
    run('Reading and verifying the elevation file…', async (signal, progress) => {
      const file = values.get('file')
      if (!(file instanceof File)) throw new Error('Choose a local elevation file.')
      const source = inputText(values, 'source')
      const licence = inputText(values, 'licence')
      const source_date = inputText(values, 'source_date')
      const day = Date.parse(source_date + 'T00:00:00Z')
      if (!/^[0-9]{4}-[0-9]{2}-[0-9]{2}$/u.test(source_date) || source_date.startsWith('0000')
        || !Number.isFinite(day) || new Date(day).toISOString().slice(0, 10) !== source_date) {
        throw new Error('Enter a real source edition date in YYYY-MM-DD format.')
      }
      const evidence = inputText(values, 'vertical_evidence')
      const digest = inputText(values, 'expected_sha256').toLowerCase()
      if (!source || !licence) throw new Error('Enter the terrain source and its licence.')
      if (digest && !/^[0-9a-f]{64}$/u.test(digest)) throw new Error('Enter the 64 hexadecimal digits of the expected SHA-256.')
      const result = await inspectTerrain(file, {
        source, licence, source_date,
        ...(evidence ? { vertical_reference: { epsg: 5720, evidence } } : {}),
        ...(digest ? { expected_sha256: digest } : {}),
      }, signal, received => progress(received === 1 ? 'Decoding the verified terrain file…'
        : `Uploading to the local service · ${Math.floor(received * 10) * 10}%`))
      if (!signal.aborted) {
        setFilename(file.name)
        setImported(result)
      }
    })
  }

  const prepareGrid = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    if (!imported) return
    const values = new FormData(event.currentTarget)
    run(empty ? 'Preparing the terrain grid…' : 'Preparing the replacement grid…', async signal => {
      if (imported.report.quality.missing_cells && !crop) {
        throw new Error('The raster contains missing elevations. Select a smaller area with complete coverage or import a different file.')
      }
      const result = await importedDomain({
        artefact_sha256: imported.artefact_sha256,
        bed: readBedForm(values),
        block_size: Number(values.get('block_size')),
        ...(crop ? { requested_extent: readExtent(values) } : {}),
      }, signal)
      if (!signal.aborted) prepare(result)
    })
  }

  const cropRationale = 'Starts with the whole raster. Select a smaller area to use only part of the survey.'
  const blockRationale = 'One source cell per output cell preserves the native resolution. Larger blocks average source elevations.'
  return <details className="terrain-disclosure" name="terrain-inputs">
    <summary>Import local terrain</summary>
    <div className="terrain-disclosure-body">
      <form onSubmit={inspect} onChange={dirty} hidden={!!imported}>
        <fieldset className="terrain-fields" disabled={disabled || !!imported} aria-label="Local terrain source">
          <label className="editor-field"><span id={`${id}-file-label`}>Elevation file</span>
            <input name="file" aria-labelledby={`${id}-file-label`} aria-describedby={`${id}-file-help`} type="file" accept=".tif,.tiff,.zip,image/tiff,application/zip" required />
            <small className="editor-note" id={`${id}-file-help`}>Single-band GeoTIFF or a ZIP containing one GeoTIFF, up to 64 MiB. The file stays local.</small>
          </label>
          <label className="editor-field">Terrain source<input name="source" required maxLength={160} /></label>
          <label className="editor-field">Licence<input name="licence" required maxLength={160} /></label>
          <label className="editor-field"><span id={`${id}-date-label`}>Source edition date</span><input name="source_date" aria-labelledby={`${id}-date-label`} aria-describedby={`${id}-date-help`} type="text"
              placeholder="YYYY-MM-DD" autoComplete="off" spellCheck={false} required />
            <small className="editor-note" id={`${id}-date-help`}>Enter or paste the producer’s date as YYYY-MM-DD.</small>
          </label>
          <details className="terrain-evidence">
            <summary>Reference evidence</summary>
            <div className="terrain-fields">
              <label className="editor-field"><span id={`${id}-reference-label`}>Vertical CRS evidence</span><input name="vertical_evidence" aria-labelledby={`${id}-reference-label`} aria-describedby={`${id}-reference-help`} maxLength={160} />
                <small className="editor-note" id={`${id}-reference-help`}>If the file omits elevation reference metadata, cite the source that confirms NGF-IGN69 (EPSG:5720) in metres.</small>
              </label>
              <label className="editor-field"><span id={`${id}-digest-label`}>Expected SHA-256</span><input name="expected_sha256" aria-labelledby={`${id}-digest-label`} aria-describedby={`${id}-digest-help`} maxLength={64} spellCheck={false} autoComplete="off" />
                <small className="editor-note" id={`${id}-digest-help`}>Optional digest of the original file from a trusted source manifest.</small>
              </label>
            </div>
          </details>
          <button type="submit" className="button primary">Inspect terrain file</button>
        </fieldset>
      </form>
      {imported && <section className="terrain-inspected">
        <h4 ref={inspected} tabIndex={-1}>Inspected file</h4>
        <p className="terrain-wrap">{filename}</p>
        <TerrainFactsPanel facts={importFacts(imported.report, imported.artefact_sha256)} />
        {imported.report.quality.missing_cells > 0 && <p className="terrain-caution" role="status">Choose an area with complete elevations. Missing cells prevent use as a simulation grid.</p>}
        <form onSubmit={prepareGrid} onChange={dirty}>
          <fieldset className="terrain-fields" disabled={disabled} aria-label="Imported grid and bed">
            <div className="terrain-crop-choice">
              <label className="terrain-checkbox"><input type="checkbox" checked={crop} name="crop"
                data-default="false" data-rationale={cropRationale} aria-describedby={`${id}-crop-help`}
                onChange={event => setCrop(event.currentTarget.checked)} /> Select a smaller area</label>
              <p className="editor-note" id={`${id}-crop-help`}>{cropRationale}</p>
            </div>
            {crop && <TerrainExtentFields initial={terrainExtent(imported.report.grid)}
              rationale="Starts at the source raster edges. Enter a smaller extent to crop inward to complete source cells." />}
            <label className="editor-field"><span id={`${id}-block-label`}>Source cells per output edge</span>
              <input name="block_size" aria-labelledby={`${id}-block-label`} aria-describedby={`${id}-block-help`} type="number" min="1" step="1" required defaultValue="1"
                data-default="1" data-rationale={blockRationale} />
              <small className="editor-note" id={`${id}-block-help`}>{blockRationale}</small>
            </label>
            <BedFields />
            <button type="submit" className="button primary">{empty ? 'Prepare terrain grid' : 'Prepare replacement grid'}</button>
          </fieldset>
        </form>
      </section>}
    </div>
  </details>
}

export function TerrainIgn({ disabled, run, prepare, dirty }: SourceProps) {
  const id = useId()
  const [sample, setSample] = useState(0)
  const cellRationale = 'The registered Reyran worked example uses 5 m cells. Enter a multiple of the native 0.5 m pixel size.'
  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const values = new FormData(event.currentTarget)
    const submitter = (event.nativeEvent as SubmitEvent).submitter
    const allow_network = submitter instanceof HTMLButtonElement && submitter.value === 'download'
    run(allow_network ? 'Checking the cache and fetching any missing registered tiles…' : 'Checking the local IGN cache…', async signal => {
      const result = await ignDomain({ requested_extent: readExtent(values), cell_size_m: Number(values.get('cell_size_m')),
        bed: readBedForm(values), allow_network }, signal)
      if (!signal.aborted) prepare(result)
    })
  }
  return <details className="terrain-disclosure" name="terrain-inputs">
    <summary>Get IGN terrain</summary>
    <form className="terrain-disclosure-body" onSubmit={submit} onChange={dirty}>
      <fieldset className="terrain-fields" disabled={disabled} aria-label="Registered IGN terrain source">
        <p className="editor-note">IGN LiDAR HD · Reyran gorge registered coverage · Licence Ouverte 2.0. Use the verified cache while offline.</p>
        <button type="button" className="button" onClick={() => { setSample(value => value + 1); dirty() }}>Use Reyran sample extent</button>
        <TerrainExtentFields key={sample} initial={sample ? reyranExtent : undefined}
          rationale={sample ? 'Documented Reyran example extent within the registered IGN coverage.' : undefined} />
        <label className="editor-field"><span id={`${id}-size-label`}>IGN output cell size (m)</span>
          <input name="cell_size_m" aria-labelledby={`${id}-size-label`} aria-describedby={`${id}-size-help`} type="number" min="0.5" step="0.5" required defaultValue="5"
            data-default="5" data-rationale={cellRationale} />
          <small className="editor-note" id={`${id}-size-help`}>{cellRationale}</small>
        </label>
        <BedFields allowBathymetry={false} />
        <button type="submit" className="button primary" onClick={dirty}>Use verified cache</button>
        <details className="terrain-evidence">
          <summary>Online retrieval</summary>
          <p className="editor-note">Approving this request allows the local service to send the bounds of missing registered tiles to IGN Géoplateforme (data.geopf.fr). Your requested rectangle is clipped locally.</p>
          <button type="submit" className="button" value="download" onClick={dirty}>Download missing IGN tiles</button>
        </details>
      </fieldset>
    </form>
  </details>
}
