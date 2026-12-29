import type { IncomingMessage } from 'node:http'

export function readApiOrigin(value: string | undefined): string {
  const port = /^http:\/\/127\.0\.0\.1:([1-9][0-9]{0,4})$/.exec(value ?? '')?.[1]
  if (port === undefined || Number(port) > 65535) {
    throw new Error('Set HYDROFLOW_API_ORIGIN to http://127.0.0.1:<server-port>.')
  }
  return new URL(`http://127.0.0.1:${port}`).origin
}

type Request = Pick<IncomingMessage, 'method' | 'headersDistinct'>

export function isAllowedRunListRequest(request: Request, authority: string): boolean {
  const { host, origin } = request.headersDistinct
  return request.method === 'POST'
    && host?.length === 1
    && host[0] === authority
    && (origin === undefined || (origin.length === 1 && origin[0] === `http://${authority}`))
}
