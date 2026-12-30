import { createHash } from 'node:crypto'
import { appendFile } from 'node:fs/promises'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'

// This read-only function executes in the page, immediately beside a tester screenshot.
async function screenFacts() {
  const one = selector => document.querySelector(selector)
  const shown = element => {
    if (!element?.checkVisibility({ visibilityProperty: true, opacityProperty: true })) return false
    const box = element.getBoundingClientRect()
    const left = Math.max(box.left, 0), right = Math.min(box.right, window.innerWidth)
    const top = Math.max(box.top, 0), bottom = Math.min(box.bottom, window.innerHeight)
    if (right <= left || bottom <= top) return false
    return [0.2, 0.5, 0.8].some(fraction =>
      element.contains(document.elementFromPoint((left + right) / 2, top + fraction * (bottom - top))))
  }
  const visibleText = element => shown(element) ? element.innerText.trim() : null
  const hash = location.hash
  const run = /^#\/run\/([^?]+)/.exec(hash)?.[1]
  const code = one('.study-title-row code, .archive-page .page-heading code')
  const opened = run && [run, 'Run ' + run].includes(code?.textContent) ? run : null
  const status = one('.study-title-row .run-state, .manifest-only .run-state')
  const quality = one('.reading-quality strong')
  const warnings = [...document.querySelectorAll('.warning-list li span')].map(visibleText).filter(Boolean)
  const picker = one('.terrain-replace input[type=file][name=file]')
  const file = picker?.files?.[0]
  const bytes = file && await crypto.subtle.digest('SHA-256', await file.arrayBuffer())
  const inspected = one('.terrain-inspected')
  const inputDigest = [...(inspected?.querySelectorAll('dt') ?? [])]
    .find(term => term.textContent === 'Input SHA-256')?.nextElementSibling
  const monitor = one('.run-monitor')
  const monitorState = monitor?.querySelector('.run-state')
  const monitorId = monitor?.querySelector('.run-identifier code')
  return {
    hash, home: !!one('main.home'),
    bridge_card: !!one('.example-grid a[href="#/example/bridge"]'),
    opened_run: opened, opened_state: visibleText(status) ? status.dataset.state : null,
    opened_visible: !!opened && (shown(code) || shown(one('.study-title-row h1, .archive-page .page-heading h1'))),
    quality: visibleText(quality), warnings,
    selected_file: file?.name ?? null,
    selected_sha256: bytes ? Array.from(new Uint8Array(bytes), x => x.toString(16).padStart(2, '0')).join('') : null,
    rejection: visibleText(one('.terrain-replace [role=alert]')),
    inspected_input_sha256: (shown(inspected?.querySelector('h4')) || shown(inputDigest) ||
      shown(inspected?.querySelector('.terrain-facts'))) ? inputDigest?.textContent?.trim() ?? null : null,
    monitor_id: monitor && (shown(monitorState) || shown(monitorId)) ? monitorId?.textContent ?? null : null,
    monitor_state: visibleText(monitorState) ? monitorState.dataset.state : null,
  }
}

export function witness(directory, fixture, network) {
  const events = []
  let exposed
  return {
    async observe({ browser, frame, snapshot }) {
      if (frame === 'start') {
        // Page.navigate can resolve on the previous blank document. Wait only
        // for the first painted assignment surface, including product errors.
        const end = performance.now() + 2000
        while (performance.now() < end &&
            !await browser.evaluate('Boolean(document.querySelector("main h1, main [role=alert]")?.innerText.trim())')) await delay(25)
      }
      // A route may finish loading while Chrome captures pixels. Only credit
      // facts that bracket the exact screenshot delivered to the tester.
      const facts = () => browser.evaluate('(' + screenFacts.toString() + ')()', true)
      let row = await facts()
      let observed_at_ms, frame_sha256, recorded, samples = 0
      for (;;) {
        recorded = structuredClone(network)
        observed_at_ms = performance.now()
        const image = await snapshot()
        samples++
        const after = await facts()
        if (JSON.stringify(row) === JSON.stringify(after) &&
            JSON.stringify(recorded) === JSON.stringify(network)) {
          frame_sha256 = createHash('sha256').update(Buffer.from(image, 'base64')).digest('hex')
          break
        }
        if (samples === 5) throw new Error('Unstable screen evidence during capture')
        row = after
      }
      const archiveRead = row.opened_run && recorded.archive_reads?.find(item =>
        item.id === row.opened_run && item.at_ms <= observed_at_ms)
      if (row.home) exposed = Boolean(exposed || row.bridge_card)
      if (archiveRead && row.opened_run === fixture.reference.runs.original?.id) {
        if (row.opened_visible && !events.includes('run_opened')) events.push('run_opened')
        // The quality badge or diagnostic warning must actually be on screen.
        if (events.includes('run_opened') && !events.includes('quality_viewed') &&
            (row.quality === 'Unconverged' || row.warnings.some(w => /converg|step limit|step budget|stop time not reached after \d+ steps/i.test(w)))) {
          events.push('quality_viewed')
        }
      }
      await appendFile(join(directory, 'browser-observations.jsonl'),
        JSON.stringify({ frame, observed_at_ms, frame_sha256, samples, ...row, ...recorded }) + '\n', { mode: 0o600 })
    },
    results(mission) {
      if (mission === 'review-quality') return { events }
      if (mission === 'first-study' && exposed !== undefined) return { example_exposed: exposed }
      return {}
    },
  }
}
