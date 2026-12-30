import { spawn } from 'node:child_process'
import { appendFileSync, openSync, closeSync } from 'node:fs'
import { mkdtemp, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { once } from 'node:events'
import { setTimeout as delay } from 'node:timers/promises'

export const viewport = { width: 1280, height: 900 }
const CDP_TIMEOUT = 8000

export function loopback(value) {
  const url = new URL(value)
  if (url.protocol !== 'http:' || url.hostname !== '127.0.0.1' || !url.port
      || url.username || url.password) {
    throw new Error('The application must use a dedicated HTTP port on 127.0.0.1')
  }
  return url
}

class Cdp {
  buffer = ''
  nextId = 0
  pending = new Map()
  session = null

  constructor(child, event) {
    this.child = child
    this.writer = child.stdio[3]
    this.writer.on('error', error => this.fail(error))
    child.stdio[4].setEncoding('utf8').on('data', data => {
      this.buffer += data
      const messages = this.buffer.split('\0')
      this.buffer = messages.pop()
      for (const raw of messages) {
        const message = JSON.parse(raw)
        const reply = this.pending.get(message.id)
        if (reply) {
          this.pending.delete(message.id)
          clearTimeout(reply.timer)
          if (message.error) reply.reject(new Error(message.error.message))
          else reply.resolve(message.result)
        } else if (message.method) {
          event(message)
        }
      }
    })
    child.on('error', error => this.fail(error))
    child.on('exit', () => this.fail(new Error('Chrome exited')))
  }

  fail(error) {
    this.error ??= error
    for (const { reject, timer } of this.pending.values()) {
      clearTimeout(timer)
      reject(error)
    }
    this.pending.clear()
  }

  call(method, params = {}, sessionId = this.session) {
    if (this.error) return Promise.reject(this.error)
    const id = ++this.nextId
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id)
        reject(new Error(`Chrome timed out in ${method}`))
      }, CDP_TIMEOUT)
      this.pending.set(id, { resolve, reject, timer })
      this.writer.write(JSON.stringify({ id, method, params, sessionId: sessionId ?? undefined }) + '\0')
    })
  }
}

function timestamped(path, value) {
  appendFileSync(path, JSON.stringify({ at: new Date().toISOString(), ...value }) + '\n')
}

export async function openBrowser(url, directory) {
  const origin = loopback(url).origin
  const profile = await mkdtemp(join(tmpdir(), 'hydroflow-usage-chrome-'))
  const stderr = openSync(join(directory, 'chrome.log'), 'a')
  let child
  try {
    child = spawn(process.env.HYDROFLOW_USAGE_CHROME || 'google-chrome', [
      '--headless=new', '--remote-debugging-pipe', `--user-data-dir=${profile}`, '--no-first-run',
      '--no-default-browser-check', '--disable-background-networking', '--disable-component-update',
      // A frame captured mid-scroll can show a target that moves before the next gesture.
      '--disable-smooth-scrolling', '--disable-sync', '--disable-extensions',
      '--proxy-server=http://127.0.0.1:1', `--proxy-bypass-list=<-loopback>;${origin}`,
      '--disable-quic', '--no-pings', '--disable-features=MediaRouter,OptimizationHints,Translate',
      'about:blank',
    ], {
      stdio: ['ignore', 'ignore', stderr, 'pipe', 'pipe'],
      env: {
        PATH: process.env.PATH,
        HOME: profile,
        XDG_CONFIG_HOME: profile,
        XDG_CACHE_HOME: profile,
        LANG: 'C.UTF-8',
      },
    })
  } finally {
    closeSync(stderr)
  }
  let consoleErrors = 0
  let chooser = null
  const failed = new Set()
  const consolePath = join(directory, 'console.jsonl')
  const networkPath = join(directory, 'network.jsonl')
  const cdp = new Cdp(child, ({ method, params }) => {
    if (method === 'Fetch.requestPaused') {
      const requested = new URL(params.request.url)
      const allowed = requested.origin === origin || ['blob:', 'data:'].includes(requested.protocol)
      const command = allowed ? 'Fetch.continueRequest' : 'Fetch.failRequest'
      const requestId = params.requestId
      if (!allowed) timestamped(networkPath, { method: 'requestBlocked', url: requested.href })
      cdp.call(command, { requestId, ...(!allowed && { errorReason: 'BlockedByClient' }) })
        .catch(error => cdp.fail(error))
    }
    if (method === 'Page.fileChooserOpened') chooser = params.backendNodeId
    if (method === 'Page.frameNavigated' && !params.frame.parentId) chooser = null
    if (method === 'Runtime.exceptionThrown' || method === 'Runtime.consoleAPICalled'
        || method === 'Log.entryAdded') {
      if (method === 'Runtime.exceptionThrown') consoleErrors++
      timestamped(consolePath, { method, params })
    }
    if (method.startsWith('Network.webSocket')) {
      if (method === 'Network.webSocketFrameError') failed.add(params.requestId)
      if (!['Network.webSocketFrameReceived', 'Network.webSocketFrameSent'].includes(method)) {
        timestamped(networkPath, { method, params })
      }
    }
    if (['Network.requestWillBeSent', 'Network.responseReceived', 'Network.loadingFailed',
      'Network.loadingFinished'].includes(method)) {
      if ((method === 'Network.loadingFailed' && !params.canceled) || params.response?.status >= 400) {
        failed.add(params.requestId)
      }
      timestamped(networkPath, { method, params })
    }
  })
  async function close() {
    if (child.pid && child.exitCode === null && child.signalCode === null) {
      const ended = once(child, 'exit')
      const fallback = setTimeout(() => child.kill('SIGKILL'), 1500)
      child.kill('SIGTERM')
      await ended
      clearTimeout(fallback)
    }
    await rm(profile, { recursive: true, force: true, maxRetries: 5 })
  }
  try {
    const browser = await cdp.call('Browser.getVersion')
    const gpu = await cdp.call('SystemInfo.getInfo')
    const { targetId } = await cdp.call('Target.createTarget', { url: 'about:blank' })
    const { sessionId } = await cdp.call('Target.attachToTarget', { targetId, flatten: true })
    cdp.session = sessionId
    await Promise.all(['Page', 'Runtime', 'Network', 'Log', 'DOM'].map(name => cdp.call(`${name}.enable`)))
    await cdp.call('Fetch.enable')
    await cdp.call('Page.setInterceptFileChooserDialog', { enabled: true })
    await cdp.call('Emulation.setDeviceMetricsOverride', {
      ...viewport, deviceScaleFactor: 1, mobile: false,
    })
    return {
      versions: {
        browser: browser.product, renderer: browser.revision, user_agent: browser.userAgent,
        gpu: gpu.gpu.devices.map(device => device.deviceString),
      },
      async navigate() {
        const response = await cdp.call('Page.navigate', { url })
        if (response.errorText) timestamped(networkPath, { method: 'navigationFailed', ...response })
      },
      async screenshot() {
        for (let retry = 0; ; retry++) {
          try {
            const { data } = await cdp.call('Page.captureScreenshot', { format: 'png', fromSurface: true })
            return data
          } catch (error) {
            if (retry === 10 || error.message !== 'Not attached to an active page') throw error
            await delay(50)
          }
        }
      },
      async location() {
        const history = await cdp.call('Page.getNavigationHistory')
        return history.entries[history.currentIndex].url
      },
      async evaluate(expression, awaitPromise = false) {
        const response = await cdp.call('Runtime.evaluate', { expression, awaitPromise, returnByValue: true })
        if (response.exceptionDetails) throw new Error('The executor browser observation failed')
        return response.result.value
      },
      async act(action) {
        if (action.kind === 'choose_file') {
          if (!chooser) throw new Error('No file chooser is open')
          await cdp.call('DOM.setFileInputFiles', { backendNodeId: chooser, files: [action.path] })
          chooser = null
        } else {
          await input(cdp, action)
        }
      },
      chooser: () => Boolean(chooser),
      counts: () => ({ console_errors: consoleErrors, failed_requests: failed.size }),
      close,
    }
  } catch (error) {
    await close()
    throw error
  }
}

function pointer(cdp, type, [x, y], button, buttons, clickCount = 0) {
  return cdp.call('Input.dispatchMouseEvent', { type, x, y, button, buttons, clickCount })
}

async function input(cdp, action) {
  if (action.kind === 'type') {
    await cdp.call('Input.insertText', { text: action.text })
  } else if (action.kind === 'key') {
    const { key, modifiers } = action
    const named = {
      Backspace: 8, Tab: 9, Enter: 13, Escape: 27, ' ': 32, PageUp: 33, PageDown: 34,
      End: 35, Home: 36, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40, Delete: 46,
    }
    const keyCode = named[key] ?? key.toUpperCase().charCodeAt(0)
    const params = { key, modifiers, windowsVirtualKeyCode: keyCode }
    await cdp.call('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...params })
    await cdp.call('Input.dispatchKeyEvent', { type: 'keyUp', ...params })
  } else {
    await pointer(cdp, 'mouseMoved', action.from, 'none', 0)
    await pointer(cdp, 'mousePressed', action.from, 'left', 1, 1)
    if (action.kind === 'drag') {
      for (let step = 1; step <= 8; step++) {
        const point = action.from.map((n, axis) => n + (action.to[axis] - n) * step / 8)
        await pointer(cdp, 'mouseMoved', point, 'left', 1)
        await delay(12)
      }
    }
    await pointer(cdp, 'mouseReleased', action.to ?? action.from, 'left', 0, 1)
  }
}
