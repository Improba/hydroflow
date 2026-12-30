// Independent Studio side of the agent comparison. Use a fresh archive per run.
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import { chromium } from 'playwright'

const [target = 'target/ci', output = '.work/agent-pair'] = process.argv.slice(2)
const root = join(output, 'studio')
await mkdir(output, { recursive: true })
await mkdir(root)
const study = JSON.parse(await readFile('crates/hydroflow-server/examples/studio/fictional-valley.json'))
study.numerics.manning.default.n = 0.045
const server = spawn(join(target, 'hydroflow-server'), [
  '--root', root, '--port', '0', '--studio-dir', 'front/dist',
], { stdio: ['ignore', 'pipe', 'inherit'] })
const exited = once(server, 'exit')
const lines = createInterface({ input: server.stdout })
let browser
try {
  const [base] = await once(lines, 'line', { signal: AbortSignal.timeout(8000) })
  assert.match(base, /^http:\/\/127\.0\.0\.1:\d+$/)
  browser = await chromium.launch({
    channel: 'chrome', args: ['--disable-background-networking', '--disable-webgl'],
  })
  const page = await browser.newPage({ viewport: { width: 1440, height: 980 }, serviceWorkers: 'block' })
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  await page.route('**/*', route => {
    if (new URL(route.request().url()).origin === base) return route.continue()
    errors.push('Off-origin request')
    return route.abort()
  })
  const click = name => page.getByRole('button', { name, exact: true }).click()
  const response = path => page.waitForResponse(item =>
    item.url() === base + '/api/v1/studio/' + path && item.request().method() === 'POST')
  await page.goto(base)
  await page.locator('a[href="#/example/fictional-wave"]').click()
  await click('Prepare study')
  await click('Flow conditions')
  await page.locator('#conditions-manning-n').fill('0.045')
  await click('Apply roughness')
  await click('Check & run')
  const estimate = response('estimate')
  await click('Validate and estimate')
  const estimated = await estimate
  assert.equal(estimated.status(), 200)
  assert.deepEqual(estimated.request().postDataJSON(), study)
  const { resolved_study_sha256: digest } = await estimated.json()
  await page.getByText(digest, { exact: true }).waitFor()
  await page.screenshot({ path: join(output, 'estimate.png'), fullPage: true })
  const launch = response('launch')
  await click('Start local run')
  const launched = await launch
  assert.equal(launched.status(), 202)
  assert.deepEqual(launched.request().postDataJSON(), study)
  assert.equal(launched.request().headers()['x-hydroflow-study-sha256'], digest)
  const receipt = await launched.json()
  assert.equal(receipt.resolved_study_sha256, digest)
  await page.locator('[data-testid="run-monitor"][data-state="completed"][data-quality="complete"]').waitFor()
  await page.screenshot({ path: join(output, 'complete.png'), fullPage: true })
  assert.deepEqual(errors, [])
  await writeFile(join(output, 'studio.json'), JSON.stringify({
    browser: browser.version(), receipt, estimate: await estimated.json(), errors,
  }, null, 2) + '\n')
  console.log('Studio run complete', receipt.run_id)
} finally {
  await browser?.close()
  server.kill('SIGTERM')
  await exited
}
