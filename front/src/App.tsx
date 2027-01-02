import { lazy, Suspense, useEffect, useState } from 'react'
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

  const page = route.page
  const routeId = 'id' in route ? route.id ?? '' : ''
  const routeView = page === 'run' ? route.view : undefined
  useEffect(() => {
    const title = page === 'runs' ? 'Local runs' : page === 'home' ? 'Studies' : page === 'compare' ? 'Compare variants' : page === 'draft' ? 'New study' : 'Studio'
    document.title = `${title} | HydroFlow`
  }, [page])
  useEffect(() => { window.scrollTo(0, 0) }, [page, routeId, routeView])

  return <>
    <a className="skip-link" href="#main" onClick={event => {
      event.preventDefault()
      const main = document.querySelector<HTMLElement>('main')
      main?.setAttribute('tabindex', '-1')
      main?.focus()
    }}>Skip to content</a>
    <header className="studio-bar">
      <a href="#/" className="wordmark" aria-label="HydroFlow Studio home">
        <span className="brand-mark"><Icon name="wave" /></span>
        <span>HydroFlow</span><span className="brand-studio">Studio</span>
      </a>
      <nav className="app-nav" aria-label="Studio navigation">
        <a href="#/" aria-current={page === 'home' ? 'page' : page === 'study' || page === 'example' || page === 'draft' ? 'location' : undefined}><Icon name="folder" /> Studies</a>
        <a href="#/runs" aria-current={page === 'runs' ? 'page' : page === 'run' ? 'location' : undefined}><Icon name="archive" /> Run history</a>
        <a href={comparisonHref()} aria-current={page === 'compare' ? 'page' : undefined}><Icon name="layers" /> Compare</a>
      </nav>
      <span className="local-status"><span aria-hidden="true" /> Local workspace</span>
    </header>
    {page === 'draft' ? <Suspense fallback={<main id="main" data-catalogue={screenFeatures.draft}><Message title="Opening your study…" loading /></main>}>
      <StudyDraft {...route} />
    </Suspense> : page === 'home' ? <Home /> : page === 'runs' ? <RunHistory /> :
      page === 'compare' ? <Suspense fallback={<main id="main" data-catalogue={screenFeatures.compare}><Message title="Opening comparison…" loading /></main>}>
        <Comparison key={route.left} initialLeft={route.left} />
      </Suspense> :
      <Workspace key={`${page}/${routeId}/${routeView ?? ''}`} source={{ kind: page, id: routeId, view: routeView }} />}
  </>
}
