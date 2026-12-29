import { chromium } from 'playwright';
import { preview } from 'vite';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import assert from 'node:assert/strict';

const base = '../../docs/design/mockups/field/extract/';
const read = name => readFileSync(base + name);
const hash = data => createHash('sha256').update(data).digest('hex');
const manifest = JSON.parse(read('manifest.json'));
const probes = JSON.parse(read('probes.json')).sondes;
const rasters = {};
for (const [key, file] of Object.entries(manifest.archivedFiles)) {
  const compressed = read(file.file);
  assert.equal(hash(compressed), file.gzipSha256);
  const buffer = gunzipSync(compressed);
  assert.equal(hash(buffer), file.sha256);
  rasters[key] = buffer;
}
const { column, row, nx, ny, dx } = manifest.grid;
const { xmin, ymin } = manifest.sourceGrid.emprise_m;
const bounds = { xmin: xmin + dx * column, xmax: xmin + dx * (column + nx),
  ymin: ymin + dx * row, ymax: ymin + dx * (row + ny) };
const report = { manifest: hash(read('manifest.json')), bounds, probes: [], captures: {},
  offsite: [], problems: [], checks: [] };
const server = await preview({ preview: { host: '127.0.0.1', port: 4196, strictPort: true } });
let browser;
try {
  const origin = 'http://127.0.0.1:4196';
  const hardware = process.env.HYDROFLOW_NVIDIA === '1';
  const args = ['--disable-background-networking'];
  if (hardware) args.push('--enable-gpu', '--use-gl=angle', '--use-angle=gl');
  browser = await chromium.launch({ channel: 'chrome', args });
  report.browser = browser.version();
  const page = await browser.newPage({ viewport: { width: 1440, height: 980 }, serviceWorkers: 'block' });
  await page.route('**/*', route => {
    const url = new URL(route.request().url());
    if (url.origin === origin) return route.continue();
    report.offsite.push(url.origin);
    return route.abort();
  });
  page.on('pageerror', err => report.problems.push(err.message));
  page.on('response', r => { if (!r.ok()) report.problems.push([r.status(), r.url()]); });
  await page.goto(origin);
  const button = name => page.getByRole('button', { name, exact: true });
  const inspect = () => page.evaluate(() => window.giroTrial.inspect());
  const settle = async (mode, time) => {
    await page.waitForFunction(([expected, t]) => {
      const current = window.giroTrial?.inspect();
      return current?.mode === expected && current.time === t && !current.loading;
    }, [mode, time]);
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    const info = await inspect();
    assert.equal(info.terrainEnabled, mode === 'relief');
    assert.deepEqual(info.bounds, bounds);
    assert.ok(info.renderer.triangles > 0);
    return info;
  };
  await page.locator('[data-ready=true]').waitFor({ timeout: 15000 });
  report.initial = await settle('plan', 150);
  assert.equal(report.initial.crs, 'EPSG:2154');
  report.webgl = await page.evaluate(() => {
    const gl = document.querySelector('.map canvas').getContext('webgl2');
    const debug = gl.getExtension('WEBGL_debug_renderer_info');
    return debug ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
  });
  if (hardware) assert.match(report.webgl, /NVIDIA.*RTX 4070/);
  for (const [i, probe] of probes.entries()) {
    const { ligne: r, colonne: c, nom } = probe;
    const offset = ((r - row) * nx + c - column) * 4;
    assert.equal(Math.floor((probe.x_m - xmin) / dx), c);
    assert.equal(Math.floor((probe.y_m - ymin) / dx), r);
    const e = xmin + (c + 0.5) * dx;
    const n = ymin + (r + 0.5) * dx;
    const z = rasters.terrain.readFloatLE(offset);
    assert.equal(manifest.independentProbeDepthsAt150SecondsMetres[nom], rasters[150].readFloatLE(offset));
    report.probes.push({ nom, r, c, e, n, z });
    await page.getByLabel('Archive probe').selectOption(String(i));
    for (const time of [150, 0, 420, 1800]) {
      await button(time + ' s').click();
      const depth = rasters[time].readFloatLE(offset);
      for (const mode of ['plan', 'relief']) {
        await button(mode === 'plan' ? 'Plan' : 'Relief').click();
        await settle(mode, time);
        const sample = await page.getByTestId('sample').evaluate(el => ({ ...el.dataset }));
        assert.equal(Number(sample.row), r);
        assert.equal(Number(sample.column), c);
        assert.equal(Number(sample.depth), depth);
        assert.equal(sample.state, depth === 0 ? 'dry' : 'wet');
        const result = await page.evaluate(([e, n, z, mode]) => {
          const trial = window.giroTrial;
          const point = trial.project(e, n, mode === 'plan' ? 0 : z);
          const hit = trial.pick(point.x, point.y);
          const gpu = trial.gpuPick(point.x, point.y);
          return { picked: hit?.cell ?? null, gpu: gpu?.cell ?? null, elevation: trial.terrainAt(e, n), overlay: trial.overlayAt(e, n) };
        }, [e, n, z, mode]);
        const expected = depth === 0 ? null : depth < 1 ? [157,237,199]
          : depth < 5 ? [74,213,189] : depth < 15 ? [37,163,189] : [52,110,198];
        if (!expected) assert.equal(result.overlay, null);
        else {
          const rgb = Buffer.from(result.overlay.slice(1), 'hex');
          assert.equal(rgb.length, 3);
          assert.ok(expected.every((target, channel) => Math.abs(rgb[channel] - target) <= 1));
        }
        report.checks.push({ i, time, mode, depth, ...result,
          exactGpu: result.gpu?.row === r && result.gpu.column === c,
          exactPick: result.picked?.row === r && result.picked.column === c });
        if (time === 150 && i === 1) {
          const path = mode + '.png';
          report.captures[mode] = hash(await page.screenshot({path, fullPage:true}));
        }
      }
    }
  }
  await page.setViewportSize({ width: 390, height: 844 });
  await button('Plan').click();
  await settle('plan', 1800);
  report.mobileOverflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  await page.evaluate(() => window.unmountGiroTrial());
  report.remainingCanvases = await page.locator('canvas').count();
  assert.equal(report.checks.length, 24);
  assert.equal(report.remainingCanvases, 0);
  assert.deepEqual(report.problems, []);
  assert.deepEqual(report.offsite, []);
  report.exactPicks = report.checks.filter(row => row.exactPick).length;
  report.exactGpu = report.checks.filter(row => row.exactGpu).length;
  const lines = report.checks.map(entry => '    ' + JSON.stringify(entry)).join(',\n');
  const json = JSON.stringify({ ...report, checks: [] }, null, 2);
  writeFileSync('report.json', json.replace('"checks": []', '"checks": [\n' + lines + '\n  ]') + '\n');
  assert.equal(report.exactPicks, report.checks.length);
  assert.equal(report.mobileOverflow, 0);
  await browser.close();
  await import('./controls.mjs');
  console.log('Samples', report.checks.length, 'exact projected picks', report.exactPicks, report.webgl);
} finally {
  await browser?.close();
  await server.close();
}
