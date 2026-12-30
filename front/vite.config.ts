import { fileURLToPath } from 'node:url'
import { defineConfig, searchForWorkspaceRoot } from 'vite'
import { readApiOrigin, studioProxyAccess, studioProxyPaths } from './tools/studio-proxy.ts'

const host = '127.0.0.1'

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
            if (studioProxyAccess(request, authority) === 'denied') {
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
      fs: { allow: [searchForWorkspaceRoot(process.cwd()),
        fileURLToPath(new URL('../data/examples/bridge/', import.meta.url)),
        fileURLToPath(new URL('../data/examples/reyran/manifest.json', import.meta.url))] },
      proxy: Object.fromEntries(studioProxyPaths.map(path => [path, localProxy])),
    },
  }
})
