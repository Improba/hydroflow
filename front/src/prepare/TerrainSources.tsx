import { useEffect, useId, useRef, useState } from 'react'
import type { FormEvent } from 'react'
import { message, t } from '../lang/index.ts'
import { BedFields, readBedForm, TerrainExtentFields, TerrainFactsPanel } from './TerrainFacts.tsx'
import { ignDomain, importedDomain, importFacts, inspectTerrain } from './terrain-api.ts'
import { readExtent, reyranExtent, terrainExtent } from './terrain.ts'
import type { TerrainCandidate } from './terrain.ts'

type Task = (task: string, work: (signal: AbortSignal, progress: (task: string) => void) => Promise<void>) => void

type SourceProps = {
  disabled: boolean
  run: Task
  prepare: (candidate: TerrainCandidate) => void
  dirty: () => void
}

const inputText = (values: FormData, key: string) => String(values.get(key) ?? '').trim()

export function TerrainImport({ disabled, run, prepare, dirty }: SourceProps) {
  const s = t().terrain.file
  const [imported, setImported] = useState<Awaited<ReturnType<typeof inspectTerrain>> | null>(null)
  const [crop, setCrop] = useState(false)
  const id = useId()
  const inspected = useRef<HTMLHeadingElement>(null)
  useEffect(() => { if (imported) inspected.current?.focus() }, [imported])

  const inspect = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const values = new FormData(event.currentTarget)
    run(message(texts => texts.terrain.work.reading), async (signal, progress) => {
      const file = values.get('file')
      if (!(file instanceof File)) throw new Error(message(texts => texts.terrain.errors.choose))
      const source = inputText(values, 'source')
      const licence = inputText(values, 'licence')
      const source_date = inputText(values, 'source_date')
      const evidence = inputText(values, 'vertical_evidence')
      const digest = inputText(values, 'expected_sha256').toLowerCase()
      if (!source || !licence) throw new Error(message(texts => texts.terrain.errors.source))
      if (digest && !/^[0-9a-f]{64}$/u.test(digest)) throw new Error(message(texts => texts.terrain.errors.digits))
      const result = await inspectTerrain(file, {
        source, licence, source_date,
        ...(evidence ? { vertical_reference: { epsg: 5720, evidence } } : {}),
        ...(digest ? { expected_sha256: digest } : {}),
      }, signal, received => progress(message(({ terrain: { work } }) => received === 1 ? work.decoding
        : work.uploading(Math.floor(received * 10) * 10))))
      if (!signal.aborted) setImported(result)
    })
  }

  const prepareGrid = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    if (!imported) return
    const values = new FormData(event.currentTarget)
    run(message(texts => texts.terrain.work.preparing), async signal => {
      if (imported.report.quality.missing_cells && !crop) {
        throw new Error(message(texts => texts.terrain.errors.gaps))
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

  return <details className="terrain-disclosure" name="terrain-inputs">
    <summary>{s.title}</summary>
    <div className="terrain-disclosure-body">
      <form onSubmit={inspect} onChange={dirty} hidden={!!imported}>
        <fieldset className="terrain-fields" disabled={disabled || !!imported} aria-label={s.form}>
          <label className="editor-field"><span id={`${id}-file-label`}>{s.file}</span>
            <input name="file" aria-labelledby={`${id}-file-label`} aria-describedby={`${id}-file-help`} type="file" accept=".tif,.tiff,.zip,image/tiff,application/zip" required />
            <small className="editor-note" id={`${id}-file-help`}>{s.fileHelp}</small>
          </label>
          <label className="editor-field">{s.source}<input name="source" required maxLength={160} /></label>
          <label className="editor-field">{t().terrain.facts.licence}<input name="licence" required maxLength={160} /></label>
          <label className="editor-field"><span id={`${id}-date-label`}>{s.date}</span><input name="source_date" aria-labelledby={`${id}-date-label`} aria-describedby={`${id}-date-help`} required maxLength={10} />
            <small className="editor-note" id={`${id}-date-help`}>{s.dateHelp}</small>
          </label>
          <details className="terrain-evidence">
            <summary>{s.references}</summary>
            <div className="terrain-fields">
              <label className="editor-field"><span id={`${id}-reference-label`}>{s.vertical}</span><input name="vertical_evidence" aria-labelledby={`${id}-reference-label`} aria-describedby={`${id}-reference-help`} maxLength={160} />
                <small className="editor-note" id={`${id}-reference-help`}>{s.verticalHelp}</small>
              </label>
              <label className="editor-field"><span id={`${id}-digest-label`}>{s.digest}</span><input name="expected_sha256" aria-labelledby={`${id}-digest-label`} aria-describedby={`${id}-digest-help`} maxLength={64} spellCheck={false} autoComplete="off" />
                <small className="editor-note" id={`${id}-digest-help`}>{s.digestHelp}</small>
              </label>
            </div>
          </details>
          <button type="submit" className="button primary">{s.inspect}</button>
        </fieldset>
      </form>
      {imported && <section className="terrain-inspected">
        <h4 ref={inspected} tabIndex={-1}>{s.inspected}</h4>
        <TerrainFactsPanel facts={importFacts(imported.report, imported.artefact_sha256)} />
        {imported.report.quality.missing_cells > 0 && <p className="terrain-caution" role="status">{s.gaps}</p>}
        <form onSubmit={prepareGrid} onChange={dirty}>
          <fieldset className="terrain-fields" disabled={disabled} aria-label={s.gridForm}>
            <div className="terrain-crop-choice">
              <label className="terrain-checkbox"><input type="checkbox" checked={crop} name="crop"
                data-default="false" data-rationale={s.cropHelp} aria-describedby={`${id}-crop-help`}
                onChange={event => setCrop(event.currentTarget.checked)} /> {s.crop}</label>
              <p className="editor-note" id={`${id}-crop-help`}>{s.cropHelp}</p>
            </div>
            {crop && <TerrainExtentFields initial={terrainExtent(imported.report.grid)}
              rationale={s.edges} />}
            <label className="editor-field"><span id={`${id}-block-label`}>{s.block}</span>
              <input name="block_size" aria-labelledby={`${id}-block-label`} aria-describedby={`${id}-block-help`} type="number" min="1" step="1" required defaultValue="1"
                data-default="1" data-rationale={s.blockHelp} />
              <small className="editor-note" id={`${id}-block-help`}>{s.blockHelp}</small>
            </label>
            <BedFields />
            <button type="submit" className="button primary">{s.prepare}</button>
          </fieldset>
        </form>
      </section>}
    </div>
  </details>
}

export function TerrainIgn({ disabled, run, prepare, dirty }: SourceProps) {
  const s = t().terrain.ign
  const id = useId()
  const [sample, setSample] = useState(0)
  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault()
    const values = new FormData(event.currentTarget)
    const submitter = (event.nativeEvent as SubmitEvent).submitter
    const allow_network = submitter instanceof HTMLButtonElement && submitter.value === 'download'
    run(message(({ terrain: { work } }) => allow_network ? work.fetching : work.cache), async signal => {
      const result = await ignDomain({ requested_extent: readExtent(values), cell_size_m: Number(values.get('cell_size_m')),
        bed: readBedForm(values), allow_network }, signal)
      if (!signal.aborted) prepare(result)
    })
  }
  return <details className="terrain-disclosure" name="terrain-inputs">
    <summary>{s.title}</summary>
    <form className="terrain-disclosure-body" onSubmit={submit} onChange={dirty}>
      <fieldset className="terrain-fields" disabled={disabled} aria-label={s.form}>
        <p className="editor-note">{s.about}</p>
        <button type="button" className="button" onClick={() => { setSample(value => value + 1); dirty() }}>{s.sample}</button>
        <TerrainExtentFields key={sample} initial={sample ? reyranExtent : undefined}
          rationale={sample ? s.sampleNote : undefined} />
        <label className="editor-field"><span id={`${id}-size-label`}>{s.size}</span>
          <input name="cell_size_m" aria-labelledby={`${id}-size-label`} aria-describedby={`${id}-size-help`} type="number" min="0.5" step="0.5" required defaultValue="5"
            data-default="5" data-rationale={s.sizeHelp} />
          <small className="editor-note" id={`${id}-size-help`}>{s.sizeHelp}</small>
        </label>
        <BedFields allowBathymetry={false} />
        <button type="submit" className="button primary" onClick={dirty}>{s.cache}</button>
        <details className="terrain-evidence">
          <summary>{s.online}</summary>
          <p className="editor-note">{s.onlineNote}</p>
          <button type="submit" className="button" value="download" onClick={dirty}>{s.download}</button>
        </details>
      </fieldset>
    </form>
  </details>
}
