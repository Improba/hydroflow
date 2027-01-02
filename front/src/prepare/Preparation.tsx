import { useEffect, useState } from 'react'
import type { ComponentType } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import type { MapBounds } from '../map/geometry-overlay.ts'
import type { Study } from '../studio/api.ts'
import { errorMessage, saveStudy } from '../studio/api.ts'
import { say, t } from '../lang/index.ts'
import { Icon } from '../studio/Icon.tsx'
import { routeHref } from '../studio/screens.ts'
import { ConditionsEditor } from './ConditionsEditor.tsx'
import { GeometryEditor } from './GeometryEditor.tsx'
import { RunEditor } from './RunEditor.tsx'
import { SettingsEditor } from './SettingsEditor.tsx'
import { TerrainEditor } from './TerrainEditor.tsx'
import './prepare.css'

const steps = [
  { id: 'terrain', icon: 'layers' },
  { id: 'domain', icon: 'grid' },
  { id: 'flow', icon: 'droplet' },
  { id: 'settings', icon: 'sliders' },
  { id: 'run', icon: 'bolt' },
] as const

export interface DraftMap {
  study: Study
  selection: { selected: MapCell | null; pick: (cell: MapCell) => void; crop: MapBounds | null }
}

function useWarnOnExit(dirty: boolean) {
  useEffect(() => {
    if (!dirty) return
    const warn = (event: BeforeUnloadEvent) => event.preventDefault()
    const click = (event: MouseEvent) => {
      const anchor = event.target instanceof Element && event.target.closest('a')
      if (!anchor || !anchor.hash.startsWith('#/') || event.ctrlKey || event.metaKey || event.shiftKey) return
      if (!confirm(t().prepare.leave)) event.preventDefault()
    }
    window.addEventListener('beforeunload', warn)
    document.addEventListener('click', click, true)
    return () => {
      window.removeEventListener('beforeunload', warn)
      document.removeEventListener('click', click, true)
    }
  }, [dirty])
}

export function Preparation({ original, close, Map }: {
  original: Study; close: () => void; Map: ComponentType<DraftMap>
}) {
  const s = t().prepare
  const [study, setStudy] = useState(original)
  const [step, setStep] = useState<number>(0)
  const [selected, pick] = useState<MapCell | null>(null)
  const [crop, setCrop] = useState<MapBounds | null>(null)
  const [pending, setPending] = useState(false)
  const [locked, setLocked] = useState(false)
  const [saving, setSaving] = useState(false)
  const [saved, setSaved] = useState<{ study: Study; id: string } | null>(null)
  const [issue, setIssue] = useState('')
  const savedHere = saved?.study === study
  const dirty = pending || (study !== original && !savedHere)
  useWarnOnExit(dirty)
  const current = steps[step]!
  const busy = locked || saving
  const blocked = pending || busy

  function change(next: Study) {
    if (study.domain.grid !== next.domain.grid) {
      pick(null)
      setCrop(null)
    }
    setIssue('')
    setStudy(next)
  }
  async function save() {
    setIssue('')
    setSaving(true)
    try {
      const result = await saveStudy(JSON.stringify(study))
      setSaved({ study, id: result.id })
    } catch (error) {
      setIssue(errorMessage(error))
    } finally {
      setSaving(false)
    }
  }
  function exit() {
    if (!dirty || confirm(s.discardAll)) close()
  }
  const editor = { study, change, locked: busy, onPendingChange: setPending }

  return <main className="study-page prepare-page" id="main"
    data-catalogue="F-STU-003 F-PRJ-004 F-PRJ-005 F-PRJ-006 F-PRJ-007 F-PRJ-008 F-EXE-005 F-EXE-001 F-EXE-002 F-2D-002 F-2D-003">
    <div className="study-heading">
      <div className="breadcrumbs">
        <button type="button" className="back-to-inputs" onClick={exit} disabled={busy}>
          <Icon name="back" /> {s.back}
        </button>
        <Icon name="chevron" /> {s.title}
      </div>
      <div className="study-title-row">
        <div><h1>{study.name}</h1>
          <p>{s.about}</p>
        </div>
        <div className="draft-actions">
          <span role="status">{pending ? s.awaiting : savedHere
            ? <a href={routeHref('study', saved.id)}>{s.savedHere} <Icon name="arrow" /></a>
            : dirty ? s.unsaved : s.copy}</span>
          <button type="button" className="button" disabled={blocked || savedHere} onClick={() => void save()}>
            <Icon name="file" /> {saving ? s.saving : s.save}
          </button>
        </div>
      </div>
      {issue && <p role="alert" className="editor-error">{say(issue)}</p>}
    </div>
    <div className="instrument prepare-grid">
      <aside className="study-tree">
        <div className="pane-heading"><Icon name="sliders" /><h2>{s.heading}</h2></div>
        <nav className="prep-steps" aria-label={s.stepList}>
          {steps.map(({ id, icon }, index) => <button key={id} className="tree-item" type="button"
            aria-current={index === step ? 'step' : undefined} disabled={blocked && index !== step}
            onClick={() => setStep(index)}>
            <Icon name={icon} />{s.steps[id]}
          </button>)}
        </nav>
        <div className="tree-footer"><a href="#/runs"><Icon name="archive" /> {t().workspace.localHistory} <Icon name="chevron" /></a></div>
      </aside>
      <Map study={study} selection={{ selected, pick, crop }} />
      <aside className="inspector preparation" aria-labelledby="editor-title">
        <div className="pane-heading"><Icon name={current.icon} /><h2 id="editor-title">{s.steps[current.id]}</h2>
          <span>{step + 1} / {steps.length}</span>
        </div>
        {step < 4 && <div className="editor-scroll" key={step}>
          {step === 0 && <TerrainEditor {...editor} />}
          {step === 1 && <GeometryEditor {...editor} selected={selected} onCropPreview={setCrop} />}
          {step === 2 && <ConditionsEditor {...editor} />}
          {step === 3 && <SettingsEditor {...editor} />}
        </div>}
        <div className="editor-scroll" hidden={step !== 4}>
          <RunEditor {...editor} setLocked={setLocked} />
        </div>
        {step < steps.length - 1 && <div className="prep-next">
          {pending && <span role="status">{s.applyFirst}</span>}
          <button type="button" className="button primary" disabled={blocked} onClick={() => setStep(step + 1)}>
            {s.next(s.steps[steps[step + 1]!.id])} <Icon name="arrow" />
          </button>
        </div>}
      </aside>
    </div>
  </main>
}
