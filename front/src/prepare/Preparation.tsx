import { useEffect, useState } from 'react'
import type { ComponentType } from 'react'
import type { MapCell } from '../map/StudioMap.tsx'
import type { MapBounds } from '../map/geometry-overlay.ts'
import type { Study } from '../studio/api.ts'
import { errorMessage, saveStudy } from '../studio/api.ts'
import { Icon } from '../studio/Icon.tsx'
import { routeHref } from '../studio/screens.ts'
import { ConditionsEditor } from './ConditionsEditor.tsx'
import { GeometryEditor } from './GeometryEditor.tsx'
import { RunEditor } from './RunEditor.tsx'
import { SettingsEditor } from './SettingsEditor.tsx'
import { TerrainEditor } from './TerrainEditor.tsx'
import './prepare.css'

const steps = [
  { title: 'Terrain & bed', icon: 'layers' },
  { title: 'Domain & probes', icon: 'grid' },
  { title: 'Flow conditions', icon: 'droplet' },
  { title: 'Run settings', icon: 'sliders' },
  { title: 'Check & run', icon: 'bolt' },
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
      if (!confirm('Leave preparation and discard unsaved changes?')) event.preventDefault()
    }
    window.addEventListener('beforeunload', warn)
    document.addEventListener('click', click, true)
    return () => {
      window.removeEventListener('beforeunload', warn)
      document.removeEventListener('click', click, true)
    }
  }, [dirty])
}

export function Preparation({ original, close, Map, fromTerrain = false }: {
  fromTerrain?: boolean
  original: Study; close: () => void; Map: ComponentType<DraftMap>
}) {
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
  const empty = fromTerrain && study === original
  const blocked = empty || pending || busy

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
    if (!dirty || confirm('Discard unsaved changes and leave preparation?')) close()
  }
  const editor = { study, change, locked: busy, onPendingChange: setPending }

  return <main className="study-page prepare-page" id="main"
    data-catalogue="F-STU-003 F-PRJ-004 F-PRJ-005 F-PRJ-006 F-PRJ-007 F-PRJ-008 F-EXE-005 F-EXE-001 F-EXE-002 F-2D-002 F-2D-003">
    <div className="study-heading">
      <div className="breadcrumbs">
        <button type="button" className="back-to-inputs" onClick={exit} disabled={busy}>
          <Icon name="back" /> {fromTerrain ? 'Back to studies' : 'Back to original'}
        </button>
        <Icon name="chevron" /> Prepare study
      </div>
      <div className="study-title-row">
        <div><h1>{study.name}</h1>
          <p>Depth-averaged flow · Research model · {fromTerrain ? 'Review inherited settings before launch' : 'The original stays unchanged'}</p>
        </div>
        <div className="draft-actions">
          <span role="status">{pending ? 'Edits awaiting review' : savedHere
            ? <a href={routeHref('study', saved.id)}>Saved locally <Icon name="arrow" /></a>
            : dirty ? 'Unsaved changes' : 'Working copy'}</span>
          <button type="button" className="button" disabled={blocked || savedHere} onClick={() => void save()}>
            <Icon name="file" /> {saving ? 'Saving…' : 'Save as new study'}
          </button>
        </div>
      </div>
      {issue && <p role="alert" className="editor-error">{issue}</p>}
    </div>
    <div className="instrument prepare-grid">
      <aside className="study-tree">
        <div className="pane-heading"><Icon name="sliders" /><h2>Preparation</h2></div>
        <nav className="prep-steps" aria-label="Preparation steps">
          {steps.map(({ title, icon }, index) => <button key={title} className="tree-item" type="button"
            aria-current={index === step ? 'step' : undefined} disabled={blocked && index !== step}
            onClick={() => setStep(index)}>
            <Icon name={icon} />{title}
          </button>)}
        </nav>
        <div className="tree-footer"><a href="#/runs"><Icon name="archive" /> Local run history <Icon name="chevron" /></a></div>
      </aside>
      {empty ? <section className="empty-terrain" aria-label="Empty terrain map">
        <Icon name="map" />
        <h2>No terrain yet</h2>
        <p>Import an elevation grid or use the IGN catalogue. Check the source and describe the riverbed to start.</p>
        <p>New grids start dry with closed edges. Run settings and the initial friction value come from the
          Lake at rest example. Review them for your site.</p>
      </section> : <Map study={study} selection={{ selected, pick, crop }} />}
      <aside className="inspector preparation" aria-labelledby="editor-title">
        <div className="pane-heading"><Icon name={current.icon} /><h2 id="editor-title">{current.title}</h2>
          <span>{step + 1} / {steps.length}</span>
        </div>
        {step < 4 && <div className="editor-scroll" key={step}>
          {step === 0 && <TerrainEditor {...editor} empty={empty} />}
          {step === 1 && <GeometryEditor {...editor} selected={selected} onCropPreview={setCrop} />}
          {step === 2 && <ConditionsEditor {...editor} />}
          {step === 3 && <SettingsEditor {...editor} />}
        </div>}
        <div className="editor-scroll" hidden={step !== 4}>
          {!empty && <RunEditor {...editor} setLocked={setLocked} />}
        </div>
        {step < steps.length - 1 && <div className="prep-next">
          {pending && <span role="status">Apply or discard edits before continuing.</span>}
          <button type="button" className="button primary" disabled={blocked} onClick={() => setStep(step + 1)}>
            Next · {steps[step + 1]!.title} <Icon name="arrow" />
          </button>
        </div>}
      </aside>
    </div>
  </main>
}
