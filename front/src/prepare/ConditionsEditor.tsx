import { useEffect, useState } from 'react'
import type { Study } from '../studio/api.ts'
import { ConditionsBoundaries } from './ConditionsBoundaries.tsx'
import { ConditionsInitial } from './ConditionsInitial.tsx'
import { ConditionsRoughness } from './ConditionsRoughness.tsx'
import './conditions.css'

export function ConditionsEditor({ study, change, locked, onPendingChange }: {
  study: Study
  change: (next: Study) => void
  locked: boolean
  onPendingChange?: (pending: boolean) => void
}) {
  const [pending, setPending] = useState({ initial: false, boundaries: false, friction: false })
  const hasPending = Object.values(pending).some(Boolean)
  useEffect(() => onPendingChange?.(hasPending), [hasPending, onPendingChange])
  const hydraulic = study.model === 'swe_2d'

  return <fieldset className="conditions-editor" disabled={locked} aria-label="Flow inputs">
    {hydraulic && <ConditionsInitial study={study} change={change}
      onPending={initial => setPending(previous => ({ ...previous, initial }))} />}
    {!hydraulic && <p className="editor-note">The software diagnostic uses wall and open boundary metadata. Initial water and friction apply to hydraulic studies.</p>}
    <ConditionsBoundaries study={study} change={change}
      onPending={boundaries => setPending(previous => ({ ...previous, boundaries }))} />
    {hydraulic && <ConditionsRoughness study={study} change={change}
      onPending={friction => setPending(previous => ({ ...previous, friction }))} />}
  </fieldset>
}
