import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { gunzipSync } from 'node:zlib';
import assert from 'node:assert/strict';

const here = path.dirname(fileURLToPath(import.meta.url));
const packages = process.env.HYDROFLOW_FIELD_NODE_MODULES ?? path.resolve(here, '../../../../.work/field-view/node_modules');
const input = path.join(here, 'extract');
const route = '/mockups/field/';
const pins = {
  esbuild: '0.28.2', 'maplibre-gl': '6.23.1', '@deck.gl/core': '10.0.0', '@deck.gl/layers': '10.0.0',
  three: '0.188.0', uplot: '1.6.32', 'playwright-core': '1.66.1'
};
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const assets = new Map();
for (const [name, version] of Object.entries(pins)) {
  const pkg = JSON.parse(await readFile(path.join(packages, name, 'package.json')));
  assert.equal(pkg.version, version, name + ' version');
}
const { build } = await import(path.join(packages, 'esbuild/lib/main.js'));
const bundle = await build({
  entryPoints: [path.join(here, 'field.mjs')], nodePaths: [packages], bundle: true,
  format: 'esm', platform: 'browser', write: false, minify: true, legalComments: 'inline'
});
assets.set(route + 'field.js', bundle.outputFiles[0].contents);
for (const [name, file] of Object.entries({
  '': path.join(here, 'index.html'), 'field.css': path.join(here, 'field.css'),
  'uplot.css': path.join(packages, 'uplot/dist/uPlot.min.css'),
  'maplibre.css': path.join(packages, 'maplibre-gl/dist/maplibre-gl.css'),
  'maplibre-gl-worker.mjs': path.join(packages, 'maplibre-gl/dist/maplibre-gl-worker.mjs'),
  'maplibre-gl-shared.mjs': path.join(packages, 'maplibre-gl/dist/maplibre-gl-shared.mjs')
})) assets.set(route + name, await readFile(file));
for (const file of ['index.html', 'checks.html', 'compare.html', 'evidence.html', 'local.html', 'plan.html',
  'queue.html', 'results.html', 'terrain.html', 'structure.css', 'structure.js', 'mask-demo.js']) {
  assets.set('/mockups/' + file, await readFile(path.join(here, '..', file)));
}
const manifest = JSON.parse(await readFile(path.join(input, 'manifest.json')));
const probeBytes = await readFile(path.join(input, 'probes.json'));
assert.equal(sha(probeBytes), manifest.sourceSha256['sondes.json']);
const probes = JSON.parse(probeBytes);
const { grid, timesSeconds: frames, sourceSha256: sourceHashes } = manifest;
const extractedHashes = {};
for (const name of ['terrain', ...frames]) {
  const packed = await readFile(path.join(input, name + '.f32.gz'));
  const entry = manifest.archivedFiles[name];
  assert.equal(sha(packed), entry.gzipSha256);
  const bytes = gunzipSync(packed);
  assert.equal(bytes.length, grid.nx * grid.ny * 4);
  assert.equal(sha(bytes), entry.sha256);
  assets.set(route + name + '.f32', bytes);
  extractedHashes[name + '.f32'] = sha(bytes);
}
assets.set(route + 'extract.json', Buffer.from(JSON.stringify({ grid, probes, frames })));
const server = http.createServer((request, response) => {
  const url = new URL(request.url, 'http://127.0.0.1').pathname;
  const body = request.method === 'GET' ? assets.get(url) : null;
  if (!body) return response.writeHead(404).end();
  const type = url === route ? 'text/html' : ({
    '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.mjs': 'text/javascript', '.json': 'application/json'
  })[path.extname(url)] ?? 'application/octet-stream';
  response.setHeader('Content-Security-Policy', "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; worker-src 'self'; base-uri 'none'; form-action 'none'");
  response.setHeader('X-Content-Type-Options', 'nosniff');
  response.writeHead(200, { 'Content-Type': type });
  response.end(body);
});
await new Promise((resolve, reject) => {
  server.once('error', reject);
  server.listen(0, '127.0.0.1', resolve);
});
const url = 'http://127.0.0.1:' + server.address().port + route;
console.log(url);
if (!process.argv[2]) {
  process.on('SIGINT', () => server.close());
} else {
  try {
    await verify(process.argv[2]);
  } finally {
    server.close();
  }
}

async function verify(output) {
  const { chromium } = await import(path.join(packages, 'playwright-core/index.mjs'));
  const angle = process.env.HYDROFLOW_CHROME_ANGLE ?? 'gl-egl';
  const browser = await chromium.launch({
    executablePath: process.env.HYDROFLOW_CHROME ?? '/usr/bin/google-chrome',
    args: ['--ignore-gpu-blocklist', '--enable-gpu', '--use-gl=angle', '--use-angle=' + angle, '--ozone-platform=headless']
  });
  const errors = [];
  const blocked = [];
  const evidence = { chrome: browser.version(), pins, sourceHashes, extractedHashes, grid, frames, viewports: [] };
  await mkdir(output, { recursive: true });
  try {
    for (const [width, height] of [[1440, 900], [390, 844]]) {
      const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
      await page.route('**/*', request => {
        if (new URL(request.request().url()).origin === new URL(url).origin) return request.continue();
        blocked.push(request.request().url());
        return request.abort();
      });
      page.on('pageerror', error => errors.push(error.message));
      page.on('console', message => { if (message.type() === 'error') errors.push(message.text()); });
      await page.goto(url);
      await page.waitForFunction(() => document.querySelector('#status').hidden ||
        document.querySelector('#status').textContent.startsWith('Could not'));
      assert(await page.locator('#status').isHidden(), await page.locator('#status').textContent());
      await page.locator('#clock').focus();
      await page.locator('#clock').press('End');
      assert.equal(await page.locator('#reading-time').textContent(), '1800');
      assert.equal(await page.locator('#cell-time').textContent(), '1800');
      const chart = page.locator('#depth .u-over');
      const bounds = await chart.boundingBox();
      if (width >= 800) {
        await chart.click({ position: { x: bounds.width * 155 / 1800, y: bounds.height / 2 } });
        await chart.hover({ position: { x: bounds.width * 425 / 1800, y: bounds.height / 2 } });
        assert.equal(await page.locator('#hover-time').textContent(), '425');
      } else {
        await chart.click({ position: { x: 1, y: bounds.height / 2 } });
        assert(Number(await page.locator('#clock').inputValue()) <= 10);
        await page.locator('#clock').focus();
        await page.locator('#clock').press('Home');
        for (let i = 0; i < 31; i++) await page.locator('#clock').press('ArrowRight');
      }
      assert.equal(await page.locator('#clock').inputValue(), '155');
      assert.equal(await page.locator('#reading-time').textContent(), '155');
      assert.equal(await page.locator('#cell-time').textContent(), '150');
      await page.locator('#probe').selectOption('1');
      const probe = probes.sondes[1];
      assert.equal(await page.locator('#reading-depth').textContent(), String(probe.h_m[31]));
      assert.equal(await page.locator('#reading-speed').textContent(), String(probe.vitesse_m_s[31]));
      const expected = manifest.independentProbeDepthsAt150SecondsMetres[probe.nom];
      assert.equal(await page.locator('#cell-depth').textContent(), String(expected));
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), width);
      const plan = await inspectView(page, output, width, 'plan');
      const relief = await inspectView(page, output, width, 'relief');
      assert.notEqual(plan.mapSha256, relief.mapSha256);
      await page.locator('#plan').click();
      assert.equal(await page.locator('#plan').getAttribute('aria-pressed'), 'true');
      assert.equal(await page.locator('#clock').inputValue(), '155');
      assert.equal(await page.locator('#cell-depth').textContent(), String(expected));
      const probeApplicability = [];
      for (const view of ['plan', 'relief']) {
        await page.locator('#' + view).click();
        for (const [index, sensor] of probes.sondes.entries()) {
          await page.locator('#probe').selectOption(String(index));
          assert.equal(await page.locator('#reading-depth').textContent(), String(sensor.h_m[31]));
          assert.equal(await page.locator('#reading-speed').textContent(), String(sensor.vitesse_m_s[31]));
          assert.equal(await page.locator('#cell-depth').textContent(),
            String(manifest.independentProbeDepthsAt150SecondsMetres[sensor.nom]));
          probeApplicability.push({ view, probe: sensor.nom, ...await inspectApplicability(page) });
        }
      }
      evidence.viewports.push({ width, height, selectedSeconds: 155, mapSeconds: 150, previewSeconds: width >= 800 ? 425 : null,
        observedDepthMetres: probe.h_m[31], observedSpeedMetresPerSecond: probe.vitesse_m_s[31],
        archivedCellDepthMetres: expected, plan, relief, probeApplicability });
      await page.close();
    }
    assert.deepEqual(blocked, []);
    assert.deepEqual(errors, []);
    evidence.externalRequests = blocked;
    evidence.browserErrors = errors;
    await writeFile(path.join(output, 'witnesses.json'), JSON.stringify(evidence, null, 2) + '\n');
  } finally {
    await browser.close();
  }
}

async function inspectApplicability(page) {
  const map = page.locator('#map-probe-status');
  const results = page.locator('#probe-title').locator('../..').locator('p.applicability');
  assert(await map.isVisible());
  assert(await results.isVisible());
  assert.match(await map.innerText(), /unverified.*Exclusion mask unavailable/);
  assert.match(await results.innerText(), /unverified.*Do not use these readings for engineering decisions/);
  const readouts = await page.locator('tbody th .applicability:visible').allTextContents();
  assert.deepEqual(readouts, ['Unverified', 'Unverified', 'Unverified']);
  assert.match(await page.locator('#depth-title').innerText(), /^Unverified/);
  assert.match(await page.locator('#speed-title').innerText(), /^Unverified/);
  return { map: await map.innerText(), results: await results.innerText(), readouts };
}

async function inspectView(page, output, width, name) {
  const button = page.locator('#' + name);
  await button.click();
  assert.equal(await button.getAttribute('aria-pressed'), 'true');
  assert.equal(await page.locator('#clock').inputValue(), '155');
  assert.equal(await page.locator('#cell-time').textContent(), '150');
  const map = page.locator('#map');
  const pixels = await map.screenshot();
  const screenshot = await page.screenshot(width === 1440 ?
    { path: path.join(output, name + '.png'), fullPage: true } : { fullPage: true });
  return { renderer: await map.getAttribute('data-renderer'), mapSha256: sha(pixels), screenshotSha256: sha(screenshot) };
}
