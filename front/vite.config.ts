import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'
import { runListPath } from './src/run-list-path.ts'
import { isAllowedRunListRequest, readApiOrigin } from './tools/run-list-proxy.ts'

const host = '127.0.0.1'

export default defineConfig(({ command, isPreview }) => {
  const ui = { host, port: 5173, strictPort: true }
  if (command === 'build' || isPreview) {
    return { plugins: [vue()], preview: ui }
  }

  const target = readApiOrigin(process.env.HYDROFLOW_API_ORIGIN)
  return {
    plugins: [
      vue(),
      {
        name: 'local-run-list-proxy',
        configureServer(server) {
          const authority = `${host}:${server.config.server.port ?? ui.port}`
          if (target === new URL(`http://${authority}`).origin) {
            throw new Error('The local API and Vite need different ports.')
          }
          server.middlewares.use((request, response, next) => {
            if (request.url === runListPath && !isAllowedRunListRequest(request, authority)) {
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
        [`^${runListPath}$`]: {
          target,
          changeOrigin: true,
          configure(proxy) {
            proxy.on('proxyReq', (outgoing, incoming) => {
              if (incoming.headers.origin !== undefined) {
                outgoing.setHeader('origin', target)
              }
            })
          },
        },
      },
    },
  }
})
