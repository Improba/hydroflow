import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { gunzipSync, gzipSync } from 'node:zlib';
import { chromium } from 'playwright';

const origin = 'http://127.0.0.1:4196';
const probe = [1003942.25, 6274452.75];
const browser = await chromium.launch({
  channel: 'chrome',
  args: ['--disable-background-networking', '--disable-sync'],
});
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 980 } });
  const unexpected = [];
  await context.route('**/*', async route => {
    if (new URL(route.request().url()).origin === origin) await route.continue();
    else { unexpected.push(route.request().url()); await route.abort(); }
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto(origin);
  await page.locator('[data-ready=true]').waitFor();
  const hit = await page.evaluate(() => {
    const trial = window.giroTrial;
    const points = [
      [1003250, 6273125.5], [1004199.5, 6273125.5], [1003250, 6275325], [1004199.5, 6275325],
      [1003249.5, 6274000], [1004200, 6274000], [1003700, 6273125], [1003700, 6275325.5],
    ];
    return points.map(([e, n]) => {
      const p = trial.project(e, n, 0);
      return trial.pick(p.x, p.y);
    });
  });
  assert.deepEqual(hit.map(result => result && [result.cell.row, result.cell.column]), [
    [25, 50], [25, 239], [464, 50], [464, 239], null, null, null, null,
  ]);
  const coords = await page.evaluate(([e, n]) => window.giroTrial.project(e, n, 0), probe);
  const canvas = page.locator('canvas');
  await canvas.click({ position: { x: coords.x, y: coords.y } });
  const sample = page.getByTestId('sample');
  assert.equal(await sample.getAttribute('data-row'), '290');
  assert.equal(await sample.getAttribute('data-column'), '188');
  assert.equal(await sample.getAttribute('data-depth'), '8.35192584991455');
  await page.getByRole('button', { name: 'Relief', exact: true }).click();
  assert.equal(await sample.getAttribute('data-depth'), '8.35192584991455');
  await page.getByRole('button', { name: '0 s', exact: true }).click();
  assert.equal(await sample.getAttribute('data-state'), 'dry');
  await page.getByRole('button', { name: '1800 s', exact: true }).click();
  await page.getByRole('button', { name: 'Plan', exact: true }).click();
  const before = await page.evaluate(([e, n]) => window.giroTrial.project(e, n, 0), probe);
  await canvas.focus();
  await page.keyboard.press('ArrowLeft');
  await page.waitForTimeout(100);
  const after = await page.evaluate(([e, n]) => window.giroTrial.project(e, n, 0), probe);
  assert.ok(after.x > before.x);
  await page.getByRole('button', { name: 'Reset view' }).click();
  await page.waitForTimeout(100);
  const reset = await page.evaluate(([e, n]) => window.giroTrial.project(e, n, 0), probe);
  assert.ok(Math.abs(reset.x - before.x) < 1e-6);
  await page.screenshot({ path: 'plan-1800.png' });
  await page.evaluate(() => window.unmountGiroTrial());
  await canvas.waitFor({ state: 'detached' });

  const compressed = await readFile(new URL('../../docs/design/mockups/field/extract/150.f32.gz', import.meta.url));
  const modified = gunzipSync(compressed);
  modified.writeFloatLE(NaN, ((417 - 25) * 190 + 167 - 50) * 4);
  await context.route(`${origin}/150.f32.gz`, route => route.fulfill({
    body: gzipSync(modified), contentType: 'application/gzip',
  }));
  await page.reload();
  await page.locator('[data-ready=true]').waitFor();
  assert.equal(await sample.getAttribute('data-state'), 'missing');
  const missing = await page.evaluate(() => window.giroTrial.overlayAt(1003837.25, 6275087.75));
  assert.match(missing, /^#(?:efb16c|694131|6a4132|694132|6a4131)$/);
  await page.getByRole('button', { name: 'Relief', exact: true }).click();
  assert.equal(await sample.getAttribute('data-state'), 'missing');
  assert.deepEqual(errors, []);
  assert.deepEqual(unexpected, []);
  console.log(JSON.stringify({ planEdgeChecks: 8, exactPlanClick: true, modePreservesSample: true,
    planPanAndReset: true, dryAndMissing: true, missing, teardown: true, requestsOutsideLoopback: unexpected }));
} finally { await browser.close(); }
