import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

export const raster = { columns: 32, rows: 24, cell: 2, west: 650000, north: 7000000 }
export const elevation = (row, column) => 40 + row / 8 + column / 16
const source = 'Studio synthetic GeoTIFF'
const licence = 'Project test fixture'
const date = '2026-01-01'
const bed = 'Exercise terrain used as bed, with no supplied bathymetry.'

function fixtureTiff(gap = false) {
  // A baseline little-endian Float32 GeoTIFF, held in memory so the check can run offline.
  const pixels = Buffer.alloc(raster.columns * raster.rows * 4)
  for (let row = 0; row < raster.rows; row++) {
    for (let column = 0; column < raster.columns; column++) {
      const sample = gap && row === 0 && column === 0 ? -9999 : elevation(row, column)
      pixels.writeFloatLE(sample, 4 * (row * raster.columns + column))
    }
  }
  const keys = [[1024, 1], [1025, 1], [3072, 2154], [3076, 9001], [4096, 5720], [4099, 9001]]
  const tags = [
    [256, 3, [raster.columns]], [257, 3, [raster.rows]], [258, 3, [32]], [259, 3, [1]],
    [262, 3, [1]], [273, 4, [0]], [277, 3, [1]], [278, 4, [raster.rows]], [279, 4, [pixels.length]],
    [339, 3, [3]], [33550, 12, [raster.cell, raster.cell, 0]],
    [33922, 12, [0, 0, 0, raster.west, raster.north, 0]],
    [34735, 3, [1, 1, 0, keys.length, ...keys.flatMap(([key, value]) => [key, 0, 1, value])]],
    [42113, 2, [...Buffer.from('-9999\0')]],
  ]
  const header = Buffer.alloc(8 + 2 + tags.length * 12 + 4)
  header.write('II')
  header.writeUInt16LE(42, 2)
  header.writeUInt32LE(8, 4)
  header.writeUInt16LE(tags.length, 8)
  const encodings = new Map([
    [2, [1, 'writeUInt8']], [3, [2, 'writeUInt16LE']], [4, [4, 'writeUInt32LE']], [12, [8, 'writeDoubleLE']],
  ])
  const blocks = []
  let offset = header.length
  for (const [i, [tag, type, values]] of tags.entries()) {
    const entry = 10 + i * 12
    header.writeUInt16LE(tag, entry)
    header.writeUInt16LE(type, entry + 2)
    header.writeUInt32LE(values.length, entry + 4)
    const [size, write] = encodings.get(type)
    const data = Buffer.alloc(size * values.length)
    values.forEach((value, j) => data[write](value, j * size))
    if (data.length <= 4) {
      data.copy(header, entry + 8)
    } else {
      header.writeUInt32LE(offset, entry + 8)
      offset += data.length
      blocks.push(data)
    }
  }
  header.writeUInt32LE(offset, 10 + tags.findIndex(([tag]) => tag === 273) * 12 + 8)
  return Buffer.concat([header, ...blocks, pixels])
}

export async function checkExistingGrid({ button, page, capture, post }, original) {
  const bed = page.getByRole('region', { name: 'Current bed declaration', exact: true })
  const replace = page.getByRole('region', { name: 'Replace terrain', exact: true })
  await bed.waitFor()
  const declare = button('Declare bed')
  assert.ok(await declare.isVisible())
  assert.equal(await bed.locator('.bed-effect').count(), 1, 'Explain whether the grid changes before editing')
  assert.equal(await declare.getAttribute('aria-describedby'), await bed.locator('.bed-effect').getAttribute('id'))
  const effect = 'A declaration keeps the current elevations. To load a new grid, use Replace terrain.'
  assert.equal(await bed.locator('.bed-effect').innerText(), effect)
  await capture('terrain-choices', declare)
  await declare.click()
  const paused = replace.getByRole('status')
  assert.equal(await paused.innerText(), 'Save or discard the bed edits before importing terrain.')
  await replace.getByText('Import local terrain', { exact: true }).click()
  const file = replace.getByLabel(/^Elevation file/)
  assert.ok(await file.isDisabled())
  const assumption = bed.getByRole('textbox', { name: 'Bed assumption' })
  await assumption.fill('Discard this explanation')
  await button('Discard bed edits').click()
  assert.equal(await paused.count(), 0)
  assert.ok(await file.isEnabled())
  await replace.getByText('Import local terrain', { exact: true }).click()

  await declare.click()
  assert.equal(await assumption.inputValue(), '')
  const description = 'Treat the existing elevations as the channel bed.'
  await assumption.fill(description)
  await button('Save bed declaration').click()
  await bed.getByText(description, { exact: true }).waitFor()
  await button('Check & run').click()
  const validated = post('/api/v1/studio/validate', 200)
  const estimated = post('/api/v1/studio/estimate', 200)
  await button('Validate and estimate').click()
  const [validation, estimate] = await Promise.all([validated, estimated])
  const domain = structuredClone(original.domain)
  domain.terrain_metadata = { ...domain.terrain_metadata, bed: { kind: 'assumption', description } }
  assert.deepEqual(validation.request.domain, domain)
  assert.deepEqual(estimate.request.domain, domain)
  await page.getByTestId('run-estimate').waitFor()
  await button('Terrain & bed').click()
  await button('Edit bed declaration').waitFor()
}

export async function importTerrain({ button, page, capture, checkDefaults, post, root, sha }) {
  const openImport = () => page.getByText('Import local terrain', { exact: true }).click()
  await openImport()
  const file = page.getByLabel(/^Elevation file/)
  const inspect = button('Inspect terrain file')
  const alert = page.getByRole('alert')
  const bedField = page.getByRole('textbox', { name: 'Bed assumption', exact: true })
  const digestLine = name => page.locator('dt').filter({ hasText: name }).locator('+ dd').filter({ visible: true })
  assert.equal(await file.inputValue(), '')
  await capture('terrain-empty')

  async function inspectFile(name, bytes, status, showLoading = false) {
    await file.setInputFiles({ name, mimeType: 'image/tiff', buffer: bytes })
    await page.getByLabel('Terrain source', { exact: true }).fill(source)
    await page.getByLabel('Licence', { exact: true }).fill(licence)
    const edition = page.getByLabel(/^Source edition date/)
    if (name === 'rejected.tif') {
      for (const invalid of ['2026-02-29', '01/02/2026']) {
        await edition.fill(invalid)
        await inspect.click()
        await alert.filter({ hasText: 'Enter a real source edition date in YYYY-MM-DD format.' }).waitFor()
      }
    }
    await edition.fill(date)
    let release
    if (showLoading) {
      const gate = new Promise(resolve => { release = resolve })
      await page.route('**/api/v1/terrain/import', async route => {
        await gate
        await route.continue()
      }, { times: 1 })
    }
    const upload = post('/api/v1/terrain/upload-chunk', 200)
    const imported = post('/api/v1/terrain/import', status)
    try {
      await inspect.click()
      const { request } = await upload
      assert.deepEqual(request, {
        input_sha256: sha(bytes), size_bytes: bytes.length, offset_bytes: 0,
        data_base64: bytes.toString('base64'),
      })
      if (showLoading) {
        const decoding = page.getByRole('status').filter({ hasText: 'Decoding the verified terrain file…' })
        await decoding.waitFor()
        assert.ok(await inspect.isDisabled(), 'The current import must finish before selecting another file')
        assert.equal(await page.getByRole('heading', { name: 'Inspected file', exact: true }).count(), 0)
        await capture('terrain-import-loading', decoding)
      }
    } finally {
      release?.()
    }
    const result = (await imported).reply
    if (status === 200) {
      const heading = page.getByRole('heading', { name: 'Inspected file', exact: true })
      await heading.waitFor()
      await page.locator('.terrain-inspected').getByText(name, { exact: true }).waitFor()
      assert.ok(await heading.evaluate(node => {
        const rect = node.getBoundingClientRect()
        return node.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2))
      }), 'The inspection result must be visible after upload')
    }
    return result
  }

  await inspectFile('rejected.tif', Buffer.from('This is not a TIFF file.'), 400)
  await capture('terrain-invalid-file', alert.filter({ hasText: /TIFF/i }))

  const gaps = await inspectFile('gap.tif', fixtureTiff(true), 200)
  assert.equal(gaps.report.quality.missing_cells, 1)
  await page.getByText(/^1 across 1 rows?$/).waitFor()
  await bedField.fill(bed)
  await button('Prepare replacement grid').click()
  await alert.filter({ hasText: /contains missing elevations/ }).waitFor()
  assert.equal(await button('Replace study terrain').count(), 0)
  await capture('terrain-missing-cells', alert)
  await button('Discard replacement').click()

  await page.getByText('Get IGN terrain', { exact: true }).click()
  await button('Use Reyran sample extent').click()
  await checkDefaults('terrain-ign')
  await bedField.fill(bed)
  const cached = post('/api/v1/studio/terrain/ign', 409)
  await button('Use verified cache').click()
  assert.equal((await cached).request.allow_network, false)
  await capture('terrain-cache-miss', alert.filter({ hasText: /cache .*absent/i }))
  await button('Discard replacement').click()
  await openImport()

  const bytes = fixtureTiff()
  const imported = await inspectFile('registered.tif', bytes, 200, true)
  const { provenance, quality } = imported.report
  assert.equal(provenance.source, source)
  assert.equal(provenance.licence, licence)
  assert.equal(provenance.source_date, date)
  assert.equal(provenance.input_sha256, sha(bytes))
  assert.equal(quality.missing_cells, 0)
  assert.equal(quality.valid_cells, raster.columns * raster.rows)
  assert.equal(quality.min_elevation_m, elevation(0, 0))
  assert.equal(quality.max_elevation_m, elevation(raster.rows - 1, raster.columns - 1))
  assert.deepEqual([imported.report.horizontal_epsg, imported.report.vertical_epsg], [2154, 5720])
  assert.equal(imported.artefact_path, 'terrain-imports/' + imported.artefact_sha256 + '.json')
  const artefact = await readFile(join(root, imported.artefact_path))
  assert.equal(sha(artefact), imported.artefact_sha256)
  assert.deepEqual(JSON.parse(artefact).report, imported.report)
  await page.getByText('Source evidence', { exact: true }).click()
  assert.equal(await digestLine(/^Input SHA-256$/).innerText(), provenance.input_sha256)
  await checkDefaults('terrain-import')
  const crop = page.getByRole('checkbox', { name: 'Select a smaller area', exact: true })
  await crop.check()
  await checkDefaults('terrain-import-extent', [], { edited: ['input[name="crop"]'] })
  await crop.uncheck()
  await bedField.fill(bed)
  const domainResponse = post('/api/v1/studio/terrain/domain', 200)
  await button('Prepare replacement grid').click()
  const { reply } = await domainResponse
  const metadata = { bed: { kind: 'assumption', description: bed }, provenance: [provenance], artefact_sha256: imported.artefact_sha256 }
  assert.deepEqual(reply.domain.terrain_metadata, metadata)
  await page.getByRole('button', { name: 'Replace study terrain', exact: true }).waitFor()
  await page.getByText('Source evidence', { exact: true }).filter({ visible: true }).click()
  assert.equal(await digestLine(/^Import SHA-256$/).innerText(), imported.artefact_sha256)
  await capture('terrain-provenance', digestLine(/^Input SHA-256$/))
  await button('Replace study terrain').click()
  return metadata
}
