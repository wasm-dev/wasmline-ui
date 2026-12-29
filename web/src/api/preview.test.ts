import { describe, expect, it } from 'vitest'
import { previewRequest } from './preview'

describe('static preview API', () => {
  it('serves demo data for page-load endpoints', async () => {
    const status = await (await previewRequest('/api/status')).json()
    expect(status.buildHost).toBe('x86_64-linux')
    expect(status.catalog.profiles).toBe(2)

    const catalog = await (await previewRequest('/api/catalog')).json()
    expect(catalog.matrix).toHaveLength(2)
    expect(catalog.validation.ok).toBe(true)

    const builds = await (await previewRequest('/api/builds')).json()
    expect(builds.jobs.map((job: { id: string }) => job.id)).toContain('demo-job-0001')

    const report = await (await previewRequest(`/api/analysis/${'d1e2f3a4'.repeat(8)}`)).json()
    expect(report.wasm.functionCount).toBeGreaterThan(0)
  })

  it('rejects mutations with a preview notice', async () => {
    const response = await previewRequest('/api/builds', { method: 'POST' })
    expect(response.status).toBe(501)
    const body = await response.json()
    expect(body.error).toMatch(/preview|预览/i)
  })

  it('returns 404 for unknown demo resources', async () => {
    expect((await previewRequest('/api/builds/missing')).status).toBe(404)
    expect((await previewRequest('/api/analysis/missing')).status).toBe(404)
  })
})
