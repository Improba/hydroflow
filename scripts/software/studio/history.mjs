import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'

export async function inspectHistory({ chromium, base, checkCatalogue, evidence, local, study, revision }) {
  const browser = await chromium.launch({ channel: 'chrome', args: ['--disable-background-networking', '--disable-webgl'] })
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 960 } })
    const errors = []
    const screenshots = {}
    page.on('pageerror', error => errors.push(error.message))
    await page.route('**/*', route => {
      if (new URL(route.request().url()).origin === base) return route.continue()
      errors.push('Unexpected external request')
      return route.abort()
    })
    async function record(state) {
      checkCatalogue(await page.locator('main').getAttribute('data-catalogue'))
      const file = 'prepare-history-' + state + '.png'
      const bytes = await page.screenshot({ animations: 'disabled', path: join(evidence, file) })
      screenshots[file] = createHash('sha256').update(bytes).digest('hex')
    }
    await page.goto(base + '/#/runs')
    await page.getByText('No runs yet').waitFor()
    await record('empty')
    const limited = structuredClone(study)
    limited.conditions.duration_s = 4000
    limited.outputs.every_steps = 40
    limited.numerics.max_runtime_ms = 1
    const { run_id: id } = await (await local('/api/v1/runs', {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(limited),
    })).json()
    await (await local('/api/v1/runs/' + id + '/events')).text()
    const { manifest } = await (await local('/api/v1/studio/runs/' + id)).json()
    assert.equal(manifest.state, 'interrupted')
    assert.ok(manifest.warnings.some(reason => reason.includes('Runtime limit reached')))
    await page.reload()
    const row = page.getByRole('row').filter({ hasText: id })
    await row.getByText('Interrupted', { exact: true }).waitFor()
    await row.getByText('Partial results', { exact: true }).waitFor()
    await record('interrupted')

    // A queued local child can start before its first poll. Exercise that rendering deterministically.
    await page.route('**/api/v1/runs/list', async route => {
      const response = await route.fetch()
      const json = await response.json()
      assert.equal(json.runs.length, 1)
      json.runs[0] = { ...json.runs[0], state: 'queued', quality: 'pending' }
      await route.fulfill({ response, json })
    })
    await page.reload()
    await row.getByText('Waiting for local resources').waitFor()
    await row.getByRole('button', { name: 'Monitor run' }).waitFor()
    assert.equal(await row.getByText('Partial results').count(), 0)
    await record('queued-fixture')
    assert.deepEqual(errors, [])
    await writeFile(join(evidence, 'history.json'), JSON.stringify({
      revision, screenshots, interrupted: id, limit_ms: 1, errors,
      queued: 'Injected display state only. The server and archive retain the actual interruption.',
    }, null, 2) + '\n')
  } finally {
    await browser.close()
  }
}
