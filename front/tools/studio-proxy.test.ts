import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readApiOrigin, studioProxyAccess, studioProxyPaths } from './studio-proxy.ts'

const authority = '127.0.0.1:5173'
const sameOrigin = { host: [authority], origin: [`http://${authority}`] }
const direct = { host: [authority] }
const proxyPatterns = studioProxyPaths.map(path => new RegExp(path))

test('the proxy target must name the local server with an explicit port', () => {
  assert.equal(readApiOrigin('http://127.0.0.1:49321'), 'http://127.0.0.1:49321')
  for (const invalid of [
    undefined,
    'http://127.0.0.1',
    'http://127.0.0.1:0',
    'http://127.0.0.1:65536',
    'http://127.0.0.1:49321/',
    'https://127.0.0.1:49321',
    'http://localhost:49321',
    'http://127.0.0.1@invalid.example:49321',
    'http://192.0.2.1:49321',
  ]) {
    assert.throws(() => readApiOrigin(invalid), /HYDROFLOW_API_ORIGIN/)
  }
})

const calls = [
  ['POST', '/api/v1/runs/list'],
  ['POST', '/api/v1/drafts'],
  ['POST', '/api/v1/drafts/answer'],
  ['POST', '/api/v1/studies/estimate'],
  ['POST', '/api/v1/runs'],
  ['POST', '/api/v1/runs/place'],
  ['POST', '/api/v1/compare'],
  ['POST', '/api/v1/document'],
  ['POST', '/api/v1/exports'],
  ['GET', '/api/v1/runs/run-1'],
  ['GET', '/api/v1/runs/run-1/monitor'],
  ['POST', '/api/v1/runs/run-1/cancel'],
  ['GET', `/api/v1/runs/run-1/exports/${'a'.repeat(64)}`],
  ['POST', '/api/v1/terrain/upload-chunk'],
  ['POST', '/api/v1/terrain/import'],
  ['POST', '/api/v1/studio/validate'],
  ['POST', '/api/v1/studio/estimate'],
  ['POST', '/api/v1/studio/launch'],
  ['POST', '/api/v1/studio/terrain/domain'],
  ['POST', '/api/v1/studio/terrain/ign'],
  ['GET', '/api/v1/studio/examples'],
  ['GET', '/api/v1/studio/examples/fictional-wave'],
  ['GET', '/api/v1/studio/studies'],
  ['POST', '/api/v1/studio/studies'],
  ['POST', '/api/v1/studio/studies/variant'],
  ['GET', `/api/v1/studio/studies/${'a'.repeat(64)}`],
  ['GET', '/api/v1/studio/runs/run-1'],
  ['GET', '/api/v1/studio/runs/run-1/peaks/depth'],
  ['GET', '/api/v1/studio/runs/run-1/peaks/speed'],
  ['POST', '/api/v1/studio/runs/run-1/series'],
  ['POST', '/api/v1/studio/runs/run-1/profile'],
  ['GET', '/api/v1/studio/runs/run-1/frames/0/depth'],
] as const

test('the dev proxy accepts each allowed method and path from the same origin or direct loopback', () => {
  for (const [method, url] of calls) {
    assert.equal(proxyPatterns.filter(pattern => pattern.test(url)).length, 1, url)
    assert.equal(studioProxyAccess({ method, url, headersDistinct: sameOrigin }, authority), 'allowed', url)
    assert.equal(studioProxyAccess({ method, url, headersDistinct: direct }, authority), 'allowed', url)
  }
})

test('the dev proxy rejects other methods, hosts, and browser origins before forwarding', () => {
  const invalidHeaders = [
    {},
    { host: ['invalid.example:5173'] },
    { host: [authority], origin: ['http://127.0.0.1:5174'] },
    { host: [authority], origin: ['null'] },
    { host: [authority, authority] },
    { host: [authority], origin: [`http://${authority}`, `http://${authority}`] },
  ]
  for (const [method, url] of calls) {
    assert.equal(studioProxyAccess({ method: 'PUT', url, headersDistinct: sameOrigin }, authority), 'denied', url)
    for (const headersDistinct of invalidHeaders) {
      assert.equal(studioProxyAccess({ method, url, headersDistinct }, authority), 'denied', url)
    }
  }
  for (const [method, url] of [
    ['GET', '/api/v1/document'],
    ['GET', '/api/v1/compare'],
    ['GET', '/api/v1/exports'],
    ['POST', `/api/v1/runs/run-1/exports/${'a'.repeat(64)}`],
    ['POST', '/api/v1/runs/run-1'],
    ['GET', '/api/v1/runs/list'],
    ['GET', '/api/v1/runs/run-1/cancel'],
    ['POST', '/api/v1/runs/run-1/monitor'],
    ['GET', '/api/v1/studio/launch'],
    ['GET', '/api/v1/studio/studies/variant'],
    ['GET', '/api/v1/studio/terrain/ign'],
  ]) {
    assert.equal(studioProxyAccess({ method, url, headersDistinct: sameOrigin }, authority), 'denied', url)
  }
})

test('the dev proxy excludes neighbouring operations, suffixes, and malformed IDs', () => {
  for (const url of [
    '/api/v1/document?document=limits',
    '/api/v1/document/limits',
    '/api/v1/document\n',
    '/api/v1/runs/',
    '/api/v1/runs/run-1/events',
    '/api/v1/runs/run-1/resume',
    '/api/v1/exports/series',
    `/api/v1/runs/run-1/exports/${'a'.repeat(63)}`,
    `/api/v1/runs/run-1/exports/${'A'.repeat(64)}`,
    '/api/v1/runs/run--1/monitor',
    '/api/v1/runs/run-1/cancel?force=true',
    '/api/v1/runs/run%2d1',
    '/api/v1/runs/run--1',
    `/api/v1/runs/${'a'.repeat(65)}`,
    '/api/v1/studies/validate',
    '/api/v1/studio/launch/',
    '/api/v1/studio/studies/variant/',
    '/api/v1/studio/terrain/import',
    '/api/v1/studio/terrain/ign?cache=off',
    '/api/v1/terrain/upload',
    '/api/v1/studio/runs/run-1/peaks/velocity_east',
    '/api/v1/studio/runs/run-1/series/other',
    '/api/v1/studio/runs/run-1/frames/00/depth',
    '/api/v1/studio/runs/run-1/frames/0/other',
  ]) {
    assert.equal(proxyPatterns.some(pattern => pattern.test(url)), false, url)
    assert.equal(studioProxyAccess({ method: 'GET', url, headersDistinct: sameOrigin }, authority), 'unproxied', url)
  }
})
