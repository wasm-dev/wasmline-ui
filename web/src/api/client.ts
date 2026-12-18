export function authHeaders(): Record<string, string> {
  try {
    const token = localStorage.getItem('wasmline_ui_token')
    return token ? { Authorization: `Bearer ${token}` } : {}
  } catch (_) {
    return {}
  }
}

async function parseError(response: Response): Promise<string> {
  try {
    const data = await response.json()
    if (data && typeof data.error === 'string') return data.error
    return JSON.stringify(data)
  } catch (_) {
    return `${response.status} ${response.statusText}`
  }
}

export async function getJson<T = any>(url: string): Promise<T> {
  const response = await fetch(url, { headers: { ...authHeaders() } })
  if (!response.ok) throw new Error(await parseError(response))
  return response.json() as Promise<T>
}

export async function sendJson<T = any>(url: string, method: string, body?: unknown): Promise<T> {
  const response = await fetch(url, {
    method,
    headers: { 'Content-Type': 'application/json', ...authHeaders() },
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  if (!response.ok) throw new Error(await parseError(response))
  return response.json() as Promise<T>
}

export async function postJson<T = any>(url: string, body?: unknown): Promise<T> {
  return sendJson<T>(url, 'POST', body)
}

export async function putJson<T = any>(url: string, body: unknown): Promise<T> {
  return sendJson<T>(url, 'PUT', body)
}

export async function deleteJson<T = any>(url: string): Promise<T> {
  const response = await fetch(url, { method: 'DELETE', headers: { ...authHeaders() } })
  if (!response.ok) throw new Error(await parseError(response))
  return response.json() as Promise<T>
}

export async function uploadForm<T = any>(url: string, form: FormData, method = 'POST'): Promise<T> {
  const response = await fetch(url, { method, body: form, headers: { ...authHeaders() } })
  if (!response.ok) throw new Error(await parseError(response))
  return response.json() as Promise<T>
}

export async function downloadBlob(url: string): Promise<Blob> {
  const response = await fetch(url, { headers: { ...authHeaders() } })
  if (!response.ok) throw new Error(await parseError(response))
  return response.blob()
}

export async function streamBuildLogs(
  jobId: string,
  onLine: (line: string) => void,
  signal: AbortSignal,
): Promise<void> {
  const response = await fetch(`/api/builds/${jobId}/logs/stream`, { headers: { ...authHeaders() }, signal })
  if (!response.ok || !response.body) throw new Error(await parseError(response))
  const reader = response.body.getReader()
  const decoder = new TextDecoder()
  let buffer = ''
  while (true) {
    const { done, value } = await reader.read()
    if (done) break
    buffer += decoder.decode(value, { stream: true })
    const lines = buffer.split('\n')
    buffer = lines.pop() || ''
    for (const raw of lines) {
      const line = raw.trimEnd()
      if (line.startsWith('data:')) onLine(line.slice(5).trimStart())
    }
  }
}
