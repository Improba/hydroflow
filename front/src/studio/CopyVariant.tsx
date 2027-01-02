import { useId, useRef, useState } from 'react'
import type { SubmitEvent } from 'react'
import { exact, say, t } from '../lang/index.ts'
import { errorMessage } from './api.ts'
import type { Study } from './api.ts'
import { applyExamplePreset, examplePreset } from './example-studies.ts'
import { Icon } from './Icon.tsx'
import { routeHref } from './screens.ts'
import { saveVariant, variantNameIssue } from './study-tools.ts'
import { Dialog } from './ui.tsx'
import './study-tools.css'

export function CopyVariant({ study }: { study: Study }) {
  const s = t().runs.variant
  const [open, setOpen] = useState(false)
  const [busy, setBusy] = useState(false)
  const [name, setName] = useState('')
  const [issue, setIssue] = useState('')
  const [usePreset, setUsePreset] = useState(false)
  const fieldId = useId()
  const statusId = useId()
  const inputRef = useRef<HTMLInputElement>(null)
  const preset = examplePreset(study)
  const defaultName = s.default([...study.name.trim()].slice(0, 150).join(''))
  const presetName = preset ? s.presets[preset.id] : ''

  async function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault()
    if (busy) return
    const invalid = variantNameIssue(name, study.name)
    setIssue(invalid)
    if (invalid) {
      inputRef.current?.focus()
      return
    }
    setBusy(true)
    try {
      const saved = await saveVariant(usePreset ? applyExamplePreset(study) : study, name)
      setOpen(false)
      window.location.hash = routeHref('study', saved.id)
    } catch (error) {
      setIssue(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }

  return <>
    <button className="button" type="button" data-catalogue="F-PRJ-009" onClick={() => {
      setName(defaultName)
      setIssue('')
      setUsePreset(false)
      setOpen(true)
    }}><Icon name="layers" /> {s.open}</button>
    {open && <Dialog title={s.open} close={() => setOpen(false)} closeDisabled={busy} initialFocus={inputRef}>
      <form className="dialog-body variant-form" onSubmit={submit}>
        <p>{s.copyOf}<strong>{study.name}</strong>{s.purpose}</p>
        <label htmlFor={fieldId}>{s.name}</label>
        <input id={fieldId} ref={inputRef} value={name} onChange={event => {
          setName(event.currentTarget.value)
          setIssue('')
        }} readOnly={busy} aria-invalid={Boolean(issue)} aria-describedby={issue ? statusId : undefined}
          onFocus={event => event.currentTarget.select()} />
        {preset && <label className="variant-preset">
          <input type="checkbox" data-testid={`variant-${preset.id}`} checked={usePreset} disabled={busy}
            onChange={event => {
              const checked = event.currentTarget.checked
              setUsePreset(checked)
              if (name === defaultName || name === presetName) setName(checked ? presetName : defaultName)
              setIssue('')
            }} />
          {presetName}
          {preset.id === 'reyran-roughness' && <small>{s.roughness(exact(preset.from))}</small>}
          {preset.id === 'reduced-inflow' && preset.changes.map(({ time, from, to }) => <small key={time}>
            {s.inflow(exact(time), exact(from), exact(to))}
          </small>)}
        </label>}
        {issue && <p id={statusId} className="inline-error" role="alert">{say(issue)}</p>}
        <div className="dialog-actions">
          <button type="submit" className="button primary" aria-disabled={busy}>
            <Icon name="layers" /> {busy ? s.creating : s.create}
          </button>
        </div>
        {busy && <span className="visually-hidden" role="status">{s.saving}</span>}
      </form>
    </Dialog>}
  </>
}
