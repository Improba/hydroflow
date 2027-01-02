const study = 'F-STU-002 F-STU-008 F-STU-010'

export const screenFeatures = {
  home: 'F-STU-001 F-DIS-001 F-DIS-002 F-PRJ-003',
  study,
  results: `${study} F-STU-004 F-STU-005 F-STU-006 F-STU-007 F-STU-009 F-2D-001 F-QUA-003 F-QUA-004 F-QUA-005 F-QUA-006 F-QUA-007`,
  runs: 'F-STU-002 F-EXE-002 F-API-001',
  draft: 'F-PRJ-016 F-PRJ-002 F-PRJ-004 F-PRJ-006 F-EXE-001 F-EXE-002 F-STU-009',
  compare: 'F-CMP-002 F-STU-005 F-STU-008 F-QUA-006 F-QUA-007',
} as const

export type Route = { page: 'home' | 'runs' }
  | { page: 'draft'; id?: string; step?: string; run?: string }
  | { page: 'study' | 'example'; id: string }
  | { page: 'run'; id: string; view?: 'diagnostics' }
  | { page: 'compare'; left: string }

export function routeFromHash(hash: string): Route {
  const [path = '', query] = hash.replace(/^#\/?/, '').split('?')
  const [page, encoded, ...remainder] = path.split('/')
  if (path === 'compare') return { page: 'compare', left: new URLSearchParams(query).get('left') ?? '' }
  if (page === 'runs' && encoded === undefined) return { page }
  if (page === 'draft') {
    const [step, run] = remainder
    return { page, id: encoded, step, run }
  }
  if ((page === 'study' || page === 'run' || page === 'example') && encoded && remainder.length === 0) {
    try {
      const id = decodeURIComponent(encoded)
      if (page === 'run' && new URLSearchParams(query).get('view') === 'diagnostics') {
        return { page, id, view: 'diagnostics' }
      }
      return { page, id }
    } catch { /* A damaged link returns to the start screen. */ }
  }
  return { page: 'home' }
}

/** The draft, its step and its run stay in the address, so a reload opens the same place. */
export function draftHref(...parts: string[]) {
  return ['#/draft', ...parts].join('/')
}

/** The browser only remembers which draft was open last, and at which step. The answers stay on the server. */
export function lastDraft(id?: string) {
  if (id) localStorage.setItem('hydroflow-draft', id)
  return localStorage.getItem('hydroflow-draft')
}

export function routeHref(page: 'study' | 'run' | 'example', id: string) {
  return `#/${page}/${encodeURIComponent(id)}`
}

export function runDiagnosticsHref(id: string) {
  return `${routeHref('run', id)}?view=diagnostics`
}

export function comparisonHref(left?: string) {
  return left ? `#/compare?${new URLSearchParams({ left })}` : '#/compare'
}
