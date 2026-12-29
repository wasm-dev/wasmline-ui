import { createEventParser } from './sse'
import { readStored, STORAGE_KEYS } from '../utils/storage'
import { t } from '../i18n'
import { IS_PREVIEW } from '../preview'

export interface RequestOptions { signal?: AbortSignal }

export class ApiError extends Error {
  constructor(readonly status: number, message: string) {
    super(message)
    this.name = 'ApiError'
  }
}

export function errorMessage(error: unknown): string {
  if (error instanceof ApiError && (error.status === 401 || error.status === 403)) {
    return t(`${error.message}。请检查设置中的 API token 与服务端配置。`, `${error.message}. Check the API token and server configuration in Settings.`)
  }
  return error instanceof Error ? error.message : String(error)
}

export function joinErrorMessages(...messages: string[]): string {
  return [...new Set(messages.filter(Boolean))].join('\n')
}

export function isAbortError(error: unknown): boolean {
  return error instanceof Error && error.name === 'AbortError'
}

export function authHeaders(): Record<string, string> {
  const token = readStored(STORAGE_KEYS.token).trim()
  return token ? { Authorization: `Bearer ${token}` } : {}
}

export async function responseError(response: Response): Promise<ApiError> {
  const text = await response.text()
  let message = `${response.status} ${response.statusText}`.trim()
  try {
    const value: unknown = JSON.parse(text)
    if (value && typeof value === 'object' && 'error' in value && typeof value.error === 'string') message = value.error
  } catch {
    // Preserve Axum's plain-text extractor errors without displaying proxy HTML.
    if (text.trim() && !text.trimStart().startsWith('<')) message = text.trim().slice(0, 4096)
  }
  return new ApiError(response.status, message)
}

async function request(url: string, init: RequestInit = {}): Promise<Response> {
  let response: Response
  if (IS_PREVIEW && url.startsWith('/api/')) {
    const { previewRequest } = await import('./preview')
    response = await previewRequest(url, init)
  } else {
    response = await fetch(url, {
      ...init,
      headers: { ...authHeaders(), ...init.headers },
    })
  }
  if (!response.ok) throw await responseError(response)
  return response
}

async function json<T>(url: string, init: RequestInit): Promise<T> {
  const response = await request(url, init)
  if (response.status === 204) return undefined as T
  return response.json() as Promise<T>
}

export function getJson<T = unknown>(url: string, options: RequestOptions = {}): Promise<T> {
  return json<T>(url, options)
}

export function sendJson<T = unknown>(url: string, method: string, body?: unknown, options: RequestOptions = {}): Promise<T> {
  return json<T>(url, {
    ...options, method, headers: { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  })
}

export function postJson<T = unknown>(url: string, body?: unknown, options: RequestOptions = {}): Promise<T> {
  return sendJson<T>(url, 'POST', body, options)
}

export function putJson<T = unknown>(url: string, body: unknown, options: RequestOptions = {}): Promise<T> {
  return sendJson<T>(url, 'PUT', body, options)
}

export function deleteJson<T = unknown>(url: string, options: RequestOptions = {}): Promise<T> {
  return json<T>(url, { ...options, method: 'DELETE' })
}

export function uploadForm<T = unknown>(url: string, form: FormData, method = 'POST', options: RequestOptions = {}): Promise<T> {
  return json<T>(url, { ...options, method, body: form })
}

export async function downloadBlob(url: string, options: RequestOptions = {}): Promise<Blob> {
  return (await request(url, options)).blob()
}

export async function streamBuildLogs(
  jobId: string,
  onLine: (line: string, id?: string) => void,
  signal: AbortSignal,
  options?: { lastEventId?: string; onDone?: (status: string) => void },
): Promise<void> {
  const headers: Record<string, string> = { Accept: 'text/event-stream' }
  if (options?.lastEventId) headers['Last-Event-ID'] = options.lastEventId
  const response = await request(`/api/builds/${encodeURIComponent(jobId)}/logs/stream`, {
    signal, headers,
  })
  if (!response.body) throw new ApiError(response.status, t('服务端未返回日志流', 'The server did not return a log stream'))
  const reader = response.body.getReader()
  const decoder = new TextDecoder()
  const parser = createEventParser((event) => {
    if (event.event === 'log' || event.event === 'message') onLine(event.data, event.id)
    else if (event.event === 'done') options?.onDone?.(event.data)
  })
  try {
    while (true) {
      const { done, value } = await reader.read()
      if (done) break
      parser.feed(decoder.decode(value, { stream: true }))
    }
    parser.feed(decoder.decode())
    parser.finish()
  } finally {
    await reader.cancel().catch(() => {})
    reader.releaseLock()
  }
}
