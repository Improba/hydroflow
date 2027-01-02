import { lazy, Suspense, useEffect, useState, useSyncExternalStore } from 'react'
import { chooseLanguage, currentLanguage, languages, subscribe, t } from './lang/index.ts'
import { Home } from './studio/Home.tsx'
import { Icon } from './studio/Icon.tsx'
import { RunHistory } from './studio/RunHistory.tsx'
import { Workspace } from './studio/Workspace.tsx'
import { comparisonHref, routeFromHash, screenFeatures } from './studio/screens.ts'
import { Message } from './studio/ui.tsx'

const StudyDraft = lazy(() => import('./draft/StudyDraft.tsx').then(module => ({ default: module.StudyDraft })))
const Comparison = lazy(() => import('./comparison/Comparison.tsx').then(module => ({ default: module.Comparison })))

export default function App() {
  const [route, setRoute] = useState(() => routeFromHash(window.location.hash))
  useEffect(() => {
    function navigate() {
      setRoute(routeFromHash(window.location.hash))
    }
    window.addEventListener('hashchange', navigate)
    return () => window.removeEventListener('hashchange', navigate)
  }, [])

  // Each screen is drawn again in the new language and keeps its state.
  const language = useSyncExternalStore(subscribe, currentLanguage)
  const text = t().shell
  const page = route.page
  const routeId = 'id' in route ? route.id ?? '' : ''
  const routeView = page === 'run' ? route.view : undefined
  useEffect(() => {
    const { titles } = t().shell
    document.title = `${page === 'study' || page === 'example' || page === 'run' ? titles.other : titles[page]} | HydroFlow`
  }, [page, language])
  useEffect(() => { window.scrollTo(0, 0) }, [page, routeId, routeView])

  return <>
    <a className="skip-link" href="#main" onClick={event => {
      event.preventDefault()
      const main = document.querySelector<HTMLElement>('main')
      main?.setAttribute('tabindex', '-1')
      main?.focus()
    }}>{text.skip}</a>
    <header className="studio-bar">
      <a href="#/" className="wordmark" aria-label={text.home}>
        <span className="brand-mark"><Icon name="wave" /></span>
        <span>HydroFlow</span><span className="brand-studio">Studio</span>
      </a>
      <nav className="app-nav" aria-label={text.navigation}>
        <a href="#/" aria-current={page === 'home' ? 'page' : page === 'study' || page === 'example' || page === 'draft' ? 'location' : undefined}><Icon name="folder" /> {text.studies}</a>
        <a href="#/runs" aria-current={page === 'runs' ? 'page' : page === 'run' ? 'location' : undefined}><Icon name="archive" /> {text.history}</a>
        <a href={comparisonHref()} aria-current={page === 'compare' ? 'page' : undefined}><Icon name="layers" /> {text.compare}</a>
      </nav>
      <div className="bar-end">
        <span className="local-status"><span aria-hidden="true" /> {text.local}</span>
        {/* The box in progress keeps the focus: leaving it would save it. */}
        <div className="language-choice" role="group" aria-label={text.language}>
          {languages.toReversed().map(name => <button key={name} type="button" lang={name} aria-pressed={name === language}
            onMouseDown={event => event.preventDefault()} onClick={() => chooseLanguage(name)}>{name.toUpperCase()}</button>)}
        </div>
      </div>
    </header>
    {page === 'draft' ? <Suspense fallback={<main id="main" data-catalogue={screenFeatures.draft}><Message title={text.openingStudy} loading /></main>}>
      <StudyDraft {...route} />
    </Suspense> : page === 'home' ? <Home /> : page === 'runs' ? <RunHistory /> :
      page === 'compare' ? <Suspense fallback={<main id="main" data-catalogue={screenFeatures.compare}><Message title={text.openingComparison} loading /></main>}>
        <Comparison key={route.left} initialLeft={route.left} />
      </Suspense> :
      <Workspace key={`${page}/${routeId}/${routeView ?? ''}`} source={{ kind: page, id: routeId, view: routeView }} />}
  </>
}
