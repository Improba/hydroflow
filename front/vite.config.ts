import { defineConfig } from 'vite'
import { runListPath } from './src/run-list-path.ts'
import { isAllowedRunListRequest, readApiOrigin } from './tools/run-list-proxy.ts'

const host = '127.0.0.1'
const studioRoot = '/api/v1/studio'
const studioStudies = `${studioRoot}/studies`
const runId = '[a-z0-9]+(?:-[a-z0-9]+)*'
const sliceField = 'depth|velocity_east|velocity_north|dummy_signal|dummy_east_component|dummy_north_component'
const studioPath = `^${studioRoot}/(?:examples(?:/(?:fictional-wave|lake-at-rest|dummy-signal))?|studies(?:/[a-f0-9]{64})?|runs/${runId}(?:/frames/(?:0|[1-9][0-9]*)/(?:${sliceField}))?)$`
const isStudioPath = new RegExp(studioPath)

export default defineConfig(({ command, isPreview }) => {
  const ui = { host, port: 5173, strictPort: true }
  if (command === 'build' || isPreview) {
    return { preview: ui, build: { license: { fileName: 'THIRD-PARTY-NOTICES.md' } } }
  }

  const target = readApiOrigin(process.env.HYDROFLOW_API_ORIGIN)
  const localProxy = {
    target,
    changeOrigin: true,
    configure(proxy) {
      proxy.on('proxyReq', (outgoing, incoming) => {
        if (incoming.headers.origin !== undefined) outgoing.setHeader('origin', target)
      })
    },
  } satisfies import('vite').ProxyOptions
  return {
    plugins: [
      {
        name: 'local-studio-proxy',
        configureServer(server) {
          const authority = `${host}:${server.config.server.port ?? ui.port}`
          if (target === new URL(`http://${authority}`).origin) {
            throw new Error('The local API and Vite need different ports.')
          }
          server.middlewares.use((request, response, next) => {
            const path = request.url ?? ''
            const validRunList = path !== runListPath || isAllowedRunListRequest(request, authority)
            const { host: hosts, origin } = request.headersDistinct
            const sameOrigin = hosts?.length === 1 && hosts[0] === authority
              && (origin === undefined || (origin.length === 1 && origin[0] === `http://${authority}`))
            const validStudio = !isStudioPath.test(path) || (sameOrigin
              && (request.method === 'GET' || (request.method === 'POST' && path === studioStudies)))
            if (!(validRunList && validStudio)) {
              response.statusCode = 403
              response.end()
              return
            }
            next()
          })
        },
      },
    ],
    server: {
      ...ui,
      proxy: {
        [`^${runListPath}$`]: localProxy,
        [studioPath]: localProxy,
      },
    },
  }
})
