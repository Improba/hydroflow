import { useId, useRef, useState } from 'react'
import type { SubmitEvent } from 'react'
import { errorMessage } from './api.ts'
import type { Study } from './api.ts'
import { applyExamplePreset, examplePreset } from './example-studies.ts'
import { Icon } from './Icon.tsx'
import { routeHref } from './screens.ts'
import { saveVariant, variantNameIssue } from './study-tools.ts'
import { Dialog } from './ui.tsx'
import './study-tools.css'

export function CopyVariant({ study }: { study: Study }) {
  const [open, setOpen] = useState(false)
  const [busy, setBusy] = useState(false)
  const [name, setName] = useState('')
  const [issue, setIssue] = useState('')
  const [usePreset, setUsePreset] = useState(false)
  const fieldId = useId()
  const statusId = useId()
  const inputRef = useRef<HTMLInputElement>(null)
  const preset = examplePreset(study)
  const defaultName = `${[...study.name.trim()].slice(0, 152).join('')} variant`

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
    }}><Icon name="layers" /> Copy as variant</button>
    {open && <Dialog title="Copy as variant" close={() => setOpen(false)} closeDisabled={busy} initialFocus={inputRef}>
      <form className="dialog-body variant-form" onSubmit={submit}>
        <p>Save a separate copy of <strong>{study.name}</strong> for editing and running in preparation.</p>
        <label htmlFor={fieldId}>Variant name</label>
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
              if (name === defaultName || name === preset.label) setName(checked ? preset.label : defaultName)
              setIssue('')
            }} />
          {preset.label}
          {preset.id === 'reyran-roughness' && <small>Replace the default Manning n of {preset.from} s/m⅓ in the copy.</small>}
          {preset.id === 'reduced-inflow' && preset.changes.map(({ time, from, to }) => <small key={time}>
            At {time} s, west inflow changes from {from} to {to} m²/s.
          </small>)}
        </label>}
        {issue && <p id={statusId} className="inline-error" role="alert">{issue}</p>}
        <div className="dialog-actions">
          <button type="submit" className="button primary" aria-disabled={busy}>
            <Icon name="layers" /> {busy ? 'Creating variant…' : 'Create variant'}
          </button>
        </div>
        {busy && <span className="visually-hidden" role="status">Saving the variant locally.</span>}
      </form>
    </Dialog>}
  </>
}
