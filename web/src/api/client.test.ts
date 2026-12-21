import { beforeEach, describe, expect, it } from 'vitest'
import { ApiError, downloadBlob, errorMessage, joinErrorMessages, getJson, postJson, streamBuildLogs, uploadForm } from './client'

async function withFetch<T>(fetcher: typeof fetch, run: () => Promise<T>): Promise<T> {
  const previous = globalThis.fetch
  globalThis.fetch = fetcher
  try { return await run() } finally { globalThis.fetch = previous }
}

beforeEach(() => {
  const memory: Record<string, string> = {}
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: {
    getItem: (key: string) => memory[key] ?? null,
    setItem: (key: string, value: string) => { memory[key] = value },
    removeItem: (key: string) => { delete memory[key] },
  } })
})

describe('HTTP client contracts', () => {
  it('carries the current token and signal on reads', async () => {
    localStorage.setItem('wasmline_ui_token', 'fixed-test-token')
    const controller = new AbortController()
    try {
      await withFetch(async (url, init) => {
        expect(String(url)).toBe('/api/status')
        expect((init?.headers as Record<string, string>).Authorization).toBe('Bearer fixed-test-token')
        expect(init?.signal).toBe(controller.signal)
        return new Response('{"ok":true}')
      }, async () => { expect(await getJson<{ ok: boolean }>('/api/status', { signal: controller.signal })).toEqual({ ok: true }) })
    } finally { localStorage.removeItem('wasmline_ui_token') }
  })
  it('deduplicates identical errors without dropping distinct failures', () => {
    expect(joinErrorMessages('unauthorized', 'unauthorized', '', 'offline')).toBe('unauthorized\noffline')
  })

  it('serializes JSON and lets the browser set multipart boundaries', async () => {
    const body = new FormData()
    body.append('file', new File(['input'], 'fixed.wasm'))
    let requests = 0
    await withFetch(async (_url, init) => {
      requests++
      if (requests === 1) {
        expect(init?.body).toBe('{"value":12}')
        expect((init?.headers as Record<string, string>)['Content-Type']).toBe('application/json')
      } else {
        expect(init?.body).toBe(body)
        expect((init?.headers as Record<string, string>)['Content-Type']).toBe(undefined)
      }
      return new Response('{"ok":true}')
    }, async () => { await postJson('/api/settings', { value: 12 }); await uploadForm('/api/builds', body) })
  })
  it('keeps status and server JSON error text', async () => {
    await withFetch(async () => new Response('{"error":"token required"}', { status: 401 }), async () => {
      try { await getJson('/api/status'); throw new Error('Expected an HTTP error') }
      catch (cause) {
        expect(cause instanceof ApiError).toBe(true)
        expect((cause as ApiError).status).toBe(401)
        expect(errorMessage(cause).includes('API token')).toBe(true)
      }
    })
  })
  it('preserves plain extractor errors but does not display proxy HTML', async () => {
    for (const [text, expected] of [['upload too large', 'upload too large'], ['<html>proxy failed</html>', '502']] as const) {
      await withFetch(async () => new Response(text, { status: 502 }), async () => {
        try { await getJson('/api/status'); throw new Error('Expected an HTTP error') }
        catch (cause) { expect((cause as Error).message.includes(expected)).toBe(true); expect((cause as Error).message.includes('<html>')).toBe(false) }
      })
    }
  })
  it('supports empty mutation responses and binary downloads', async () => {
    await withFetch(async () => new Response(null, { status: 204 }), async () => { expect(await postJson('/api/action')).toBe(undefined) })
    await withFetch(async () => new Response(new Uint8Array([1, 2, 3])), async () => { expect((await downloadBlob('/api/file')).size).toBe(3) })
  })
  it('decodes split UTF-8 log chunks and releases the reader', async () => {
    const encoded = new TextEncoder().encode('event: log\ndata: 日志\n\n')
    const chunks = [encoded.slice(0, 19), encoded.slice(19, 21), encoded.slice(21)]
    let index = 0
    let cancelled = 0
    let released = 0
    const reader = {
      read: async () => index < chunks.length ? { done: false, value: chunks[index++] } : { done: true, value: undefined },
      cancel: async () => { cancelled++ }, releaseLock: () => { released++ },
    }
    const response = { ok: true, status: 200, body: { getReader: () => reader } } as unknown as Response
    await withFetch(async () => response, async () => {
      const lines: string[] = []
      await streamBuildLogs('fixed-id', (line) => lines.push(line), new AbortController().signal)
      expect(lines).toEqual(['日志'])
    })
    expect(cancelled).toBe(1); expect(released).toBe(1)
  })
})
