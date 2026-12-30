import { useRef, useState } from 'react'
import type { ChangeEvent, FormEvent } from 'react'
import { modelLabels } from '../runs.ts'
import { Contours } from './Contours.tsx'
import { Icon } from './Icon.tsx'
import type { IconName } from './Icon.tsx'
import { ApiError, examples, savedStudies, saveStudy, errorMessage } from './api.ts'
import type { Example } from './api.ts'
import { bridgeExample, openExample, readReyranFile } from './example-studies.ts'
import { routeHref, screenFeatures } from './screens.ts'
import { Dialog, Message } from './ui.tsx'
import { useResource } from './useResource.ts'

const exampleArt: Record<string, { title: string; icon: IconName; variant: 'valley' | 'channel' }> = {
  [bridgeExample.id]: { title: bridgeExample.name, icon: 'wave', variant: 'channel' },
  'fictional-wave': { title: 'Fictional dam-break wave', icon: 'wave', variant: 'valley' },
  'lake-at-rest': { title: 'Lake at rest', icon: 'droplet', variant: 'channel' },
  'dummy-signal': { title: 'Synthetic grid', icon: 'grid', variant: 'channel' },
}
const exampleOrder = Object.keys(exampleArt)

function exampleTitle(item: Example) {
  return exampleArt[item.id]?.title ?? item.name
}

function ExampleCard({ item }: { item: Example }) {
  const art = exampleArt[item.id]
  return (
    <a className="example-card" href={routeHref('example', item.id)}>
      <div className={`example-art ${item.id === 'dummy-signal' ? 'software-art' : ''}`}>
        <Contours variant={art?.variant} />
        <span className="art-icon"><Icon name={art?.icon ?? 'layers'} /></span>
      </div>
      <div className="example-copy">
        <div className="example-kind"><Icon name={item.model === 'dummy' ? 'grid' : 'wave'} />
          {item.model === 'dummy' ? 'Software test' : 'Synthetic hydraulics'}</div>
        <h3>{exampleTitle(item)}</h3>
        <p>{item.description}</p>
        <span className="example-action">Open example <Icon name="arrow" /></span>
      </div>
    </a>
  )
}

function NewStudy({ items, close }: { items: Example[]; close: () => void }) {
  const [busy, setBusy] = useState(false)
  const [problem, setProblem] = useState('')
  async function create(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = new FormData(event.currentTarget)
    const name = String(form.get('name') ?? '').trim()
    const selected = String(form.get('template') ?? '')
    if (!name || !selected) {
      setProblem('Enter a study name and choose a starting study.')
      return
    }
    setBusy(true)
    setProblem('')
    try {
      const template = await openExample(selected)
      const saved = await saveStudy(JSON.stringify({ ...template, name }))
      window.location.hash = routeHref('study', saved.id)
    } catch (error) {
      setProblem(errorMessage(error))
    } finally {
      setBusy(false)
    }
  }
  return (
    <Dialog title="Create a local study" close={close}>
      <form className="dialog-body create-form" onSubmit={create}>
        <label>Study name<input name="name" autoFocus required maxLength={120} placeholder="e.g. North valley review" /></label>
        <label><span id="starting-study-label">Starting study</span><select name="template" aria-labelledby="starting-study-label" required>
          <option value="">Choose an example</option>
          {items.map(item => <option key={item.id} value={item.id}>{exampleTitle(item)}</option>)}
        </select></label>
        <p className="muted">The new study is saved locally with the grid, inputs and model settings from the example you choose.</p>
        {problem && <p className="inline-error" role="alert">{problem}</p>}
        <div className="dialog-actions">
          <button type="button" className="button" onClick={close}>Cancel</button>
          <button type="submit" className="button primary" disabled={busy}>{busy ? 'Saving…' : 'Create study'}</button>
        </div>
      </form>
    </Dialog>
  )
}

export function Home() {
  const exampleList = useResource(examples)
  const saved = useResource(savedStudies)
  const [dialog, setDialog] = useState(false)
  const [importing, setImporting] = useState(false)
  const [importProblem, setImportProblem] = useState<{
    file: string; message: string; action?: string; preparedReyran: boolean
  } | null>(null)
  const picker = useRef<HTMLInputElement>(null)
  const reyranPicker = useRef<HTMLInputElement>(null)
  const items = exampleList.resource.kind === 'ready'
    ? [bridgeExample, ...exampleList.resource.value.filter(item => item.id !== bridgeExample.id)
      .sort((a, b) => exampleOrder.indexOf(a.id) - exampleOrder.indexOf(b.id))]
    : [bridgeExample]

  async function openFile(event: ChangeEvent<HTMLInputElement>, preparedReyran = false) {
    const file = event.currentTarget.files?.[0]
    event.currentTarget.value = ''
    if (!file) return
    setImporting(true)
    setImportProblem(null)
    try {
      const source = preparedReyran ? await readReyranFile(file) : await file.text()
      const saved = await saveStudy(source)
      window.location.hash = routeHref('study', saved.id)
    } catch (error) {
      const action = error instanceof ApiError && error.status === 400
        ? 'Check that the file is a HydroFlow study JSON. Correct the reported issue or choose another file.'
        : undefined
      setImportProblem({ file: file.name, message: errorMessage(error), action, preparedReyran })
    } finally {
      setImporting(false)
    }
  }
  const importError = importProblem && <div role="alert" className="import-error">
    <p className="inline-error"><strong>Could not open {importProblem.file}.</strong> {importProblem.message}</p>
    {importProblem.action && <p>{importProblem.action}</p>}
  </div>

  return (
    <main id="main" className="wide-frame home" data-catalogue={screenFeatures.home}>
      <section className="home-hero" aria-labelledby="home-title">
        <div className="hero-content">
          <h1 id="home-title">Hydraulic studies</h1>
          <p>Open a local study, explore an example, or inspect a recorded 2D run.</p>
          <div className="hero-actions">
            <button type="button" className="button primary" onClick={() => setDialog(true)}>
              <Icon name="plus" /> New study
            </button>
            <button type="button" className="button" disabled={importing} onClick={() => picker.current?.click()}>
              <Icon name="folder" /> {importing ? 'Opening…' : 'Open study file'}
            </button>
            <button type="button" className="button" onClick={() => { window.location.hash = '#/terrain' }}>
              <Icon name="map" /> Start from terrain
            </button>
            <input ref={picker} type="file" accept=".json,application/json" hidden onChange={event => void openFile(event)} />
          </div>
          {!importProblem?.preparedReyran && importError}
        </div>
        <div className="hero-map"><Contours /></div>
      </section>

      <section className="home-section" aria-labelledby="example-heading">
        <div className="section-heading">
          <div><h2 id="example-heading">Example studies</h2><p>Open any bundled example offline.</p></div>
        </div>
        {exampleList.resource.kind === 'loading' && <Message title="Loading examples…" loading />}
        {exampleList.resource.kind === 'error' && <Message title="Could not load examples" error>
          <p>{exampleList.resource.message}</p><button className="button" onClick={exampleList.refresh}>Retry</button>
        </Message>}
        <div className="example-grid">{items.map(item => <ExampleCard key={item.id} item={item} />)}</div>
        <article className="surface reyran-example" aria-labelledby="reyran-example-title">
          <div>
            <h3 id="reyran-example-title">Fictional Reyran gorge exercise</h3>
            <p>A fictional release over present-day terrain. To prepare it, follow <code>data/examples/reyran/README.md</code> in your
              HydroFlow checkout. Preparation works offline once you have the six IGN terrain tiles.</p>
            <p>When preparation is complete, open <code>baseline.json</code> from the output directory.</p>
          </div>
          <button type="button" className="button" disabled={importing} onClick={() => reyranPicker.current?.click()}>
            <Icon name="folder" /> Open prepared Reyran study
          </button>
          <input ref={reyranPicker} type="file" accept=".json,application/json" hidden
            data-testid="reyran-study-file" onChange={event => void openFile(event, true)} />
          {importProblem?.preparedReyran && importError}
        </article>
      </section>

      <section className="home-section" aria-labelledby="saved-heading">
        <div className="section-heading">
          <div><h2 id="saved-heading">Saved studies</h2><p>Reopen a study saved by this local server.</p></div>
          <a className="button" href="#/runs"><Icon name="archive" /> Run history</a>
        </div>
        <div className="surface saved-studies">
          {saved.resource.kind === 'loading' && <Message title="Loading saved studies…" loading />}
          {saved.resource.kind === 'error' && <Message title="Could not load saved studies" error>
            <p>{saved.resource.message}</p><button className="button" onClick={saved.refresh}>Retry</button>
          </Message>}
          {saved.resource.kind === 'ready' && (saved.resource.value.length ? (
            <ul>{saved.resource.value.map(item => <li key={item.id}>
              <a className="saved-row" href={routeHref('study', item.id)}>
                <span className="file-icon"><Icon name="file" /></span>
                <span><strong>{item.name}</strong><small>{modelLabels[item.model]}</small></span>
                <Icon name="chevron" />
              </a>
            </li>)}</ul>
          ) : <Message title="No saved studies" icon="folder"><p>Create a study or open a JSON study file to add it here.</p></Message>)}
        </div>
      </section>
      {dialog && <NewStudy items={items} close={() => setDialog(false)} />}
    </main>
  )
}
