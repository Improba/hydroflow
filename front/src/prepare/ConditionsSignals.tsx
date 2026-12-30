import { useState } from 'react'
import { ConditionField, ConditionNumber, prefilled } from './ConditionsFields.tsx'
import type { SignalDraft } from './conditions-model.ts'

type SampleFile = { file: File } & ({ text: string } | { error: string } | { loading: true })

function SampleFileInput({ id, replaceSamples }: { id: string; replaceSamples: (samples: string) => void }) {
  const [selected, setSelected] = useState<SampleFile>()

  function readFile(file: File) {
    setSelected({ file, loading: true })
    void file.text().then(text => {
      setSelected(current => current?.file === file ? { file, text } : current)
    }).catch(() => {
      setSelected(current => current?.file === file ? { file, error: 'The file could not be read. Choose it again or paste the samples.' } : current)
    })
  }

  return <details className="conditions-advanced">
    <summary>Replace samples from a file</summary>
    <ConditionField id={id} label="Sample file">
      <input id={id} type="file" accept=".csv,.tsv,.txt,text/csv,text/tab-separated-values,text/plain"
        onChange={event => {
          const file = event.target.files?.[0]
          if (file) readFile(file)
        }} />
      {selected && 'loading' in selected && <small className="editor-note" role="status">Reading samples…</small>}
      {selected && 'error' in selected && <small className="editor-error" role="alert">{selected.error}</small>}
      {selected && 'text' in selected && <button className="button" type="button" onClick={() => replaceSamples(selected.text)}>
        Use file samples
      </button>}
    </ConditionField>
  </details>
}

export function ConditionsSignal({ id, label, unit, value, original, edit, help }: {
  id: string
  label: string
  unit: string
  value: SignalDraft
  original: SignalDraft
  edit: (value: SignalDraft) => void
  help: string
}) {
  const series = value.mode === 'series'
  const modeId = `${id}-mode`
  const samplesId = `${id}-samples`
  const interpolationId = `${id}-interpolation`
  const modeReason = value.mode === original.mode
    ? series ? 'The study supplies values over time.' : 'A constant applies throughout the run.'
    : undefined
  const constantReason = value.constant && value.constant === original.constant ? help : undefined
  const interpolationReason = series && value.interpolation === original.interpolation
    ? value.interpolation === 'linear' ? 'Linear changes the value steadily between samples.' : 'Hold keeps each value until the next sample.'
    : undefined
  const samplesReason = value.samples && value.samples === original.samples
    ? 'These are the existing sample times and values.'
    : original.constant && value.samples === `0, ${original.constant}`
      ? 'The current constant supplies the first sample at 0 s.' : undefined

  function changeMode(mode: SignalDraft['mode']) {
    const samples = value.samples || (value.constant ? `0, ${value.constant}` : '')
    edit({ ...value, mode, samples })
  }

  return <div className="conditions-signal">
    <ConditionField id={modeId} label={`${label} input`} rationale={modeReason}>
      <select id={modeId} value={value.mode} {...prefilled(modeId, modeReason)}
        onChange={event => changeMode(event.target.value as SignalDraft['mode'])}>
        <option value="constant">Constant</option>
        <option value="series">{unit === 'm²/s' ? 'Hydrograph' : 'Time series'}</option>
      </select>
    </ConditionField>
    {series ? <>
      <ConditionField id={samplesId} label={`${label} samples (s, ${unit})`} rationale={samplesReason}>
        <textarea id={samplesId} rows={4} spellCheck={false} value={value.samples} {...prefilled(samplesId, samplesReason)}
          aria-describedby={`${samplesId}-help${samplesReason ? ` ${samplesId}-reason` : ''}`}
          onChange={event => edit({ ...value, samples: event.target.value })} />
        <small className="editor-note" id={`${samplesId}-help`}>Paste CSV or tab-separated rows with elapsed time and value. Start at 0 s and use increasing times.</small>
      </ConditionField>
      <SampleFileInput id={`${id}-file`} replaceSamples={samples => edit({ ...value, samples })} />
      <ConditionField id={interpolationId} label={`${label} interpolation`} rationale={interpolationReason}>
        <select id={interpolationId} value={value.interpolation} {...prefilled(interpolationId, interpolationReason)}
          onChange={event => edit({ ...value, interpolation: event.target.value as SignalDraft['interpolation'] })}>
          <option value="linear">Linear</option>
          <option value="hold">Hold previous value</option>
        </select>
        <small className="editor-note">The last value holds after the final sample.</small>
      </ConditionField>
    </> : <ConditionNumber id={`${id}-value`} label={`${label} (${unit})`} value={value.constant}
      rationale={constantReason || undefined} edit={constant => edit({ ...value, constant })} />}
  </div>
}
