import { describe, expect, it } from 'vitest'
import { createBuildRequest, protocolsFor, type BuildFormValues } from './buildRequest'

function values(): BuildFormValues {
  return { executionModel: 'CORE_WASM', invocationProtocol: 'WASMLINE_SERVICE', exportName: '', generations: ' current, latest ', targets: ['pulley64', 'pulley64'], backends: ['PULLEY'], autoDownload: false, publishRawWasm: true, maxParallel: 2 }
}
describe('build form serialization', () => {
  it('trims generation values and deduplicates targets', () => {
    const request = createBuildRequest(values())
    expect(request.generations).toEqual(['current', 'latest'])
    expect(request.targets).toEqual(['pulley64'])
    expect(request.autoDownload).toBe(false)
  })
  it('keeps empty target/backend sets as server defaults', () => {
    expect(createBuildRequest({ ...values(), generations: '', targets: [], backends: [] }).generations).toEqual(['current'])
    expect(createBuildRequest({ ...values(), targets: [], backends: [] }).targets).toEqual([])
  })
  it('rejects incompatible protocols and noninteger parallelism', () => {
    for (const input of [{ ...values(), executionModel: 'COMPONENT_MODEL' as const, invocationProtocol: 'RAW_EXPORT' as const }, { ...values(), maxParallel: 2.5 }, { ...values(), backends: ['unknown'] }]) {
      let rejected = false
      try { createBuildRequest(input) } catch { rejected = true }
      expect(rejected).toBe(true)
    }
    expect(protocolsFor('COMPONENT_MODEL')).toEqual(['COMPONENT_EXPORT', 'WASMLINE_SERVICE'])
  })
})
