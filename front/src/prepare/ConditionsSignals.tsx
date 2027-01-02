import { useState } from 'react'
import { message, say, t } from '../lang/index.ts'
import { ConditionField, ConditionNumber, prefilled } from './ConditionsFields.tsx'
import type { SignalDraft } from './conditions-model.ts'

type SampleFile = { file: File } & ({ text: string } | { error: string } | { loading: true })

function SampleFileInput({ id, replaceSamples }: { id: string; replaceSamples: (samples: string) => void }) {
  const s = t().conditions.signal
  const [selected, setSelected] = useState<SampleFile>()

  function readFile(file: File) {
    setSelected({ file, loading: true })
    void file.text().then(text => {
      setSelected(current => current?.file === file ? { file, text } : current)
    }).catch(() => {
      setSelected(current => current?.file === file ? { file, error: message(texts => texts.conditions.signal.unreadable) } : current)
    })
  }

  return <details className="conditions-advanced">
    <summary>{s.replace}</summary>
    <ConditionField id={id} label={s.file}>
      <input id={id} type="file" accept=".csv,.tsv,.txt,text/csv,text/tab-separated-values,text/plain"
        onChange={event => {
          const file = event.target.files?.[0]
          if (file) readFile(file)
        }} />
      {selected && 'loading' in selected && <small className="editor-note" role="status">{s.reading}</small>}
      {selected && 'error' in selected && <small className="editor-error" role="alert">{say(selected.error)}</small>}
      {selected && 'text' in selected && <button className="button" type="button" onClick={() => replaceSamples(selected.text)}>
        {s.use}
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
  const { signal: s, input, withUnit } = t().conditions
  const series = value.mode === 'series'
  const modeId = `${id}-mode`
  const samplesId = `${id}-samples`
  const interpolationId = `${id}-interpolation`
  const modeReason = value.mode === original.mode
    ? series ? s.suppliedSeries : s.constantReason
    : undefined
  const constantReason = value.constant && value.constant === original.constant ? help : undefined
  const interpolationReason = series && value.interpolation === original.interpolation
    ? value.interpolation === 'linear' ? s.linearReason : s.holdReason
    : undefined
  const samplesReason = value.samples && value.samples === original.samples
    ? s.existing
    : original.constant && value.samples === `0, ${original.constant}`
      ? s.first : undefined

  function changeMode(mode: SignalDraft['mode']) {
    const samples = value.samples || (value.constant ? `0, ${value.constant.replace(',', '.')}` : '')
    edit({ ...value, mode, samples })
  }

  return <div className="conditions-signal">
    <ConditionField id={modeId} label={input(label)} rationale={modeReason}>
      <select id={modeId} value={value.mode} {...prefilled(modeId, modeReason)}
        onChange={event => changeMode(event.target.value as SignalDraft['mode'])}>
        <option value="constant">{s.constant}</option>
        <option value="series">{unit === 'm²/s' ? s.hydrograph : s.series}</option>
      </select>
    </ConditionField>
    {series ? <>
      <ConditionField id={samplesId} label={s.samples(label, unit)} rationale={samplesReason}>
        <textarea id={samplesId} rows={4} spellCheck={false} value={value.samples} {...prefilled(samplesId, samplesReason)}
          aria-describedby={`${samplesId}-help${samplesReason ? ` ${samplesId}-reason` : ''}`}
          onChange={event => edit({ ...value, samples: event.target.value })} />
        <small className="editor-note" id={`${samplesId}-help`}>{s.samplesHelp}</small>
      </ConditionField>
      <SampleFileInput id={`${id}-file`} replaceSamples={samples => edit({ ...value, samples })} />
      <ConditionField id={interpolationId} label={s.interpolation(label)} rationale={interpolationReason}>
        <select id={interpolationId} value={value.interpolation} {...prefilled(interpolationId, interpolationReason)}
          onChange={event => edit({ ...value, interpolation: event.target.value as SignalDraft['interpolation'] })}>
          <option value="linear">{s.linear}</option>
          <option value="hold">{s.hold}</option>
        </select>
        <small className="editor-note">{s.last}</small>
      </ConditionField>
    </> : <ConditionNumber id={`${id}-value`} label={withUnit(label, unit)} value={value.constant}
      rationale={constantReason || undefined} edit={constant => edit({ ...value, constant })} />}
  </div>
}
