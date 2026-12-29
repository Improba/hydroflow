import { createReadStream } from 'node:fs';
import type { IncomingMessage, ServerResponse } from 'node:http';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

const archive = new URL('../../docs/design/mockups/field/extract/', import.meta.url);
const rasters = new Set(['/terrain.f32.gz', '/0.f32.gz', '/150.f32.gz', '/420.f32.gz', '/1800.f32.gz']);

function serveRaster(request: IncomingMessage, response: ServerResponse, next: () => void) {
  const path = request.url;
  if (!path || !rasters.has(path)) return next();
  // Serve compressed files as bytes so the browser receives the original gzip stream.
  const stream = createReadStream(new URL(path.slice(1), archive));
  stream.on('open', () => {
    response.setHeader('Content-Type', 'application/gzip');
    stream.pipe(response);
  });
  stream.on('error', () => { response.statusCode = 404; response.end(); });
  response.on('close', () => stream.destroy());
}

export default defineConfig({
  publicDir: fileURLToPath(archive),
  server: { hmr: false },
  plugins: [{
    name: 'reyran-archive',
    configureServer(server) { server.middlewares.use(serveRaster); },
    configurePreviewServer(server) { server.middlewares.use(serveRaster); },
  }],
});
