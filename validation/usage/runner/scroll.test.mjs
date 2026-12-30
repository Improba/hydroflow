import assert from 'node:assert/strict'
import { once } from 'node:events'
import { mkdtemp, rm } from 'node:fs/promises'
import { createServer } from 'node:http'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import test from 'node:test'
import { setTimeout as delay } from 'node:timers/promises'
import { openBrowser } from './browser.mjs'

test('the dispatched PageDown screenshot stays valid for a delayed click', async t => {
  const directory = await mkdtemp(join(tmpdir(), 'hydroflow-scroll-'))
  const host = createServer((_, response) => {
    response.setHeader('content-type', 'text/html')
    response.end('<!doctype html><body style="height:4000px">' +
      '<button style="position:absolute;top:1150px;left:300px" onclick="this.textContent=1">Try</button>')
  })
  let browser
  t.after(async () => {
    await browser?.close()
    host.close()
    await rm(directory, { recursive: true, force: true })
  })
  host.listen(0, '127.0.0.1')
  await once(host, 'listening')
  browser = await openBrowser('http://127.0.0.1:' + host.address().port, directory)
  await browser.navigate()
  const end = performance.now() + 2000
  while (!await browser.evaluate('Boolean(document.querySelector("button"))')) {
    assert.ok(performance.now() < end)
    await delay(20)
  }
  await browser.screenshot()
  await browser.act({ kind: 'key', key: 'PageDown', modifiers: 0 })
  const frame = await browser.screenshot()
  const y = await browser.evaluate('document.querySelector("button").getBoundingClientRect().top')
  assert.ok(y > 0 && y < 880)
  await delay(400)
  const stable = await browser.screenshot()
  assert.ok(frame === stable, 'the image moved while the user was reading it')
  await browser.act({ kind: 'click', from: [310, Math.round(y) + 10] })
  assert.equal(await browser.evaluate('document.querySelector("button").textContent'), '1')
})
