export const screenFeatures = {
  home: 'F-STU-001 F-DIS-001 F-DIS-002',
  study: 'F-STU-002 F-STU-008 F-STU-010',
  runs: 'F-STU-002 F-EXE-002 F-API-001',
} as const

export type Route = { page: 'home' | 'runs' | 'terrain' } | { page: 'study' | 'run' | 'example'; id: string }

export function routeFromHash(hash: string): Route {
  const [page, encoded, ...remainder] = hash.replace(/^#\/?/, '').split('/')
  if ((page === 'runs' || page === 'terrain') && encoded === undefined) return { page }
  if ((page === 'study' || page === 'run' || page === 'example') && encoded && remainder.length === 0) {
    try {
      return { page, id: decodeURIComponent(encoded) }
    } catch { /* A damaged link returns to the start screen. */ }
  }
  return { page: 'home' }
}

export function routeHref(page: 'study' | 'run' | 'example', id: string) {
  return `#/${page}/${encodeURIComponent(id)}`
}
