import { useRef, useState } from 'react'
import type { ChangeEvent } from 'react'
import { say, t } from '../lang/index.ts'
import { Contours } from './Contours.tsx'
import { Icon } from './Icon.tsx'
import type { IconName } from './Icon.tsx'
import { ApiError, examples, savedStudies, saveStudy, errorMessage } from './api.ts'
import type { Example } from './api.ts'
import { bridgeExample, readReyranFile } from './example-studies.ts'
import { draftHref, lastDraft, routeHref, screenFeatures } from './screens.ts'
import { Message } from './ui.tsx'
import { useResource } from './useResource.ts'

const exampleArt: Record<string, { icon: IconName; variant: 'valley' | 'channel' }> = {
  [bridgeExample.id]: { icon: 'wave', variant: 'channel' },
  'fictional-wave': { icon: 'wave', variant: 'valley' },
  'lake-at-rest': { icon: 'droplet', variant: 'channel' },
  'dummy-signal': { icon: 'grid', variant: 'channel' },
}
const exampleOrder = Object.keys(exampleArt)

function ExampleCard({ item }: { item: Example }) {
  const art = exampleArt[item.id]
  const s = t().home
  const { title, description } = s.examples[item.id as keyof typeof s.examples] ?? { title: item.name, description: item.description }
  return (
    <a className="example-card" href={routeHref('example', item.id)}>
      <div className={`example-art ${item.id === 'dummy-signal' ? 'software-art' : ''}`}>
        <Contours variant={art?.variant} />
        <span className="art-icon"><Icon name={art?.icon ?? 'layers'} /></span>
      </div>
      <div className="example-copy">
        <div className="example-kind"><Icon name={item.model === 'dummy' ? 'grid' : 'wave'} />
          {item.model === 'dummy' ? s.softwareTest : s.synthetic}</div>
        <h3>{title}</h3>
        <p>{description}</p>
        <span className="example-action">{s.openExample} <Icon name="arrow" /></span>
      </div>
    </a>
  )
}

export function Home() {
  const s = t().home
  const { retry, models } = t().common
  const exampleList = useResource(examples)
  const saved = useResource(savedStudies)
  const begun = lastDraft()
  const [importing, setImporting] = useState(false)
  const [importProblem, setImportProblem] = useState<{
    file: string; reason: string; wrongFile: boolean; preparedReyran: boolean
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
      const wrongFile = error instanceof ApiError && error.status === 400
      setImportProblem({ file: file.name, reason: errorMessage(error), wrongFile, preparedReyran })
    } finally {
      setImporting(false)
    }
  }
  const importError = importProblem && <div role="alert" className="import-error">
    <p className="inline-error"><strong>{s.notOpened(importProblem.file)}</strong> {say(importProblem.reason)}</p>
    {importProblem.wrongFile && <p>{s.wrongFile}</p>}
  </div>

  return (
    <main id="main" className="wide-frame home" data-catalogue={screenFeatures.home}>
      <section className="home-hero" aria-labelledby="home-title">
        <div className="hero-content">
          <h1 id="home-title">{s.title}</h1>
          <p>{s.intro}</p>
          <div className="hero-actions">
            <a className="button primary" href={draftHref()}><Icon name="plus" /> {s.create}</a>
            {begun && <a className="button" href={draftHref(begun)}>{t().draft.page.resume}</a>}
            <button type="button" className="button" disabled={importing} onClick={() => picker.current?.click()}>
              <Icon name="folder" /> {importing ? s.opening : s.open}
            </button>
            <input ref={picker} type="file" accept=".json,application/json" hidden onChange={event => void openFile(event)} />
          </div>
          {!importProblem?.preparedReyran && importError}
        </div>
        <div className="hero-map"><Contours /></div>
      </section>

      <section className="home-section" aria-labelledby="example-heading">
        <div className="section-heading">
          <div><h2 id="example-heading">{s.examplesTitle}</h2><p>{s.examplesIntro}</p></div>
          <span className="text-chip"><Icon name="lock" /> {s.offline}</span>
        </div>
        {exampleList.resource.kind === 'loading' && <Message title={s.loadingExamples} loading />}
        {exampleList.resource.kind === 'error' && <Message title={s.examplesFailed} error>
          <p>{say(exampleList.resource.message)}</p><button className="button" onClick={exampleList.refresh}>{retry}</button>
        </Message>}
        <div className="example-grid">{items.map(item => <ExampleCard key={item.id} item={item} />)}</div>
        <article className="surface reyran-example" aria-labelledby="reyran-example-title">
          <div>
            <h3 id="reyran-example-title">{s.reyranTitle}</h3>
            <p>{s.reyranIntro}</p>
          </div>
          <button type="button" className="button" disabled={importing} onClick={() => reyranPicker.current?.click()}>
            <Icon name="folder" /> {s.reyranOpen}
          </button>
          <input ref={reyranPicker} type="file" accept=".json,application/json" hidden
            data-testid="reyran-study-file" onChange={event => void openFile(event, true)} />
          {importProblem?.preparedReyran && importError}
        </article>
      </section>

      <section className="home-section" aria-labelledby="saved-heading">
        <div className="section-heading">
          <div><h2 id="saved-heading">{s.savedTitle}</h2><p>{s.savedIntro}</p></div>
          <a className="button" href="#/runs"><Icon name="archive" /> {t().shell.history}</a>
        </div>
        <div className="surface saved-studies">
          {saved.resource.kind === 'loading' && <Message title={s.loadingSaved} loading />}
          {saved.resource.kind === 'error' && <Message title={s.savedFailed} error>
            <p>{say(saved.resource.message)}</p><button className="button" onClick={saved.refresh}>{retry}</button>
          </Message>}
          {saved.resource.kind === 'ready' && (saved.resource.value.length ? (
            <ul>{saved.resource.value.map(item => <li key={item.id}>
              <a className="saved-row" href={routeHref('study', item.id)}>
                <span className="file-icon"><Icon name="file" /></span>
                <span><strong>{item.name}</strong><small>{models[item.model]}</small></span>
                <Icon name="chevron" />
              </a>
            </li>)}</ul>
          ) : <Message title={s.savedNone} icon="folder"><p>{s.savedNoneHint}</p></Message>)}
        </div>
      </section>
    </main>
  )
}
