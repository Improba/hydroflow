import type { IncomingMessage } from 'node:http'
import { runListPath } from '../src/run-list-path.ts'

const studioRoot = '/api/v1/studio'
const runId = '(?=[a-z0-9-]{1,64}(?:/|$))[a-z0-9]+(?:-[a-z0-9]+)*'
const sliceField = 'depth|velocity_east|velocity_north|dummy_signal|dummy_east_component|dummy_north_component'
const routes = [
  { path: `${studioRoot}/runs/${runId}/(?:series|profile)`, methods: ['POST'] },
  { path: `${studioRoot}/runs/${runId}/peaks/(?:depth|speed)`, methods: ['GET'] },
  { path: '/api/v1/drafts(?:/(?:answer|read|finish))?', methods: ['POST'] },
  { path: '/api/v1/studies/estimate', methods: ['POST'] },
  { path: '/api/v1/runs(?:/place)?', methods: ['POST'] },
  { path: runListPath, methods: ['POST'] },
  { path: '/api/v1/compare', methods: ['POST'] },
  { path: '/api/v1/document', methods: ['POST'] },
  { path: '/api/v1/exports', methods: ['POST'] },
  { path: '/api/v1/terrain/(?:upload-chunk|import)', methods: ['POST'] },
  { path: `/api/v1/runs/(?!(?:list|place)$)${runId}`, methods: ['GET'] },
  { path: `/api/v1/runs/${runId}/monitor`, methods: ['GET'] },
  { path: `/api/v1/runs/${runId}/cancel`, methods: ['POST'] },
  { path: `/api/v1/runs/${runId}/exports/[a-f0-9]{64}`, methods: ['GET'] },
  { path: `${studioRoot}/studies`, methods: ['GET', 'POST'] },
  { path: `${studioRoot}/studies/variant`, methods: ['POST'] },
  { path: `${studioRoot}/(?:validate|estimate|launch|terrain/(?:domain|ign))`, methods: ['POST'] },
  {
    path: `${studioRoot}/(?:examples(?:/(?:fictional-wave|lake-at-rest|dummy-signal))?|studies/[a-f0-9]{64}|runs/${runId}(?:/frames/(?:0|[1-9][0-9]*)/(?:${sliceField}))?)`,
    methods: ['GET'],
  },
].map(({ path, methods }) => ({ path: new RegExp(`^${path}(?![\\s\\S])`), methods }))

export const studioProxyPaths = routes.map(route => route.path.source)

export function readApiOrigin(value: string | undefined): string {
  const port = /^http:\/\/127\.0\.0\.1:([1-9][0-9]{0,4})$/.exec(value ?? '')?.[1]
  if (port === undefined || Number(port) > 65535) {
    throw new Error('Set HYDROFLOW_API_ORIGIN to http://127.0.0.1:<server-port>.')
  }
  return new URL(`http://127.0.0.1:${port}`).origin
}

type ProxyRequest = Pick<IncomingMessage, 'url' | 'method' | 'headersDistinct'>

export function studioProxyAccess(request: ProxyRequest, authority: string): 'allowed' | 'denied' | 'unproxied' {
  const url = request.url ?? ''
  const route = routes.find(({ path }) => path.test(url))
  if (!route) return 'unproxied'
  const { host, origin } = request.headersDistinct
  const originMatches = origin === undefined || (origin.length === 1 && origin[0] === `http://${authority}`)
  const hostMatches = host?.length === 1 && host[0] === authority
  return hostMatches && originMatches && request.method && route.methods.includes(request.method) ? 'allowed' : 'denied'
}
