import assert from 'node:assert/strict'
import { test } from 'node:test'
import { isAllowedRunListRequest, readApiOrigin } from './run-list-proxy.ts'

const authority = '127.0.0.1:5173'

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

test('the run list accepts same-origin browser requests and direct loopback requests', () => {
  assert.equal(isAllowedRunListRequest({
    method: 'POST',
    headersDistinct: { host: [authority], origin: [`http://${authority}`] },
  }, authority), true)
  assert.equal(isAllowedRunListRequest({
    method: 'POST',
    headersDistinct: { host: [authority] },
  }, authority), true)
})

test('the run list rejects other methods, hosts, and browser origins', () => {
  const invalid = [
    { method: 'GET', headersDistinct: { host: [authority] } },
    { method: 'POST', headersDistinct: { host: ['invalid.example:5173'] } },
    { method: 'POST', headersDistinct: { host: [authority], origin: ['http://127.0.0.1:5174'] } },
    { method: 'POST', headersDistinct: { host: [authority], origin: ['null'] } },
    { method: 'POST', headersDistinct: { host: [authority, authority] } },
    {
      method: 'POST',
      headersDistinct: { host: [authority], origin: [`http://${authority}`, `http://${authority}`] },
    },
  ]
  for (const request of invalid) {
    assert.equal(isAllowedRunListRequest(request, authority), false)
  }
})
