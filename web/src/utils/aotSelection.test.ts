import { describe, expect, it } from 'vitest'
import type { CatalogResponse } from '../api/types'
import { compareWasmlineVersions, resolveAotSelection } from './aotSelection'

const singleGenCatalog: CatalogResponse['catalog'] = {
  currentWasmlineVersion: '1.0.0-beta3',
  minimumSupportedWasmlineVersion: '1.0.0-beta1',
  ranges: [
    {
      aotGeneration: 1,
      fromWasmlineVersion: '1.0.0-beta1',
      wasmtimeDistributionVersion: '42.0.1',
      changedBackends: ['CRANELIFT', 'PULLEY'],
      profileIdsByBackend: {},
    },
  ],
}

const multiGenCatalog: CatalogResponse['catalog'] = {
  currentWasmlineVersion: '1.2.0',
  minimumSupportedWasmlineVersion: '1.0.0-beta1',
  ranges: [
    {
      aotGeneration: 1,
      fromWasmlineVersion: '1.0.0-beta1',
      wasmtimeDistributionVersion: '42.0.1',
      changedBackends: ['CRANELIFT', 'PULLEY'],
      profileIdsByBackend: {},
    },
    {
      aotGeneration: 2,
      fromWasmlineVersion: '1.1.0',
      wasmtimeDistributionVersion: '43.0.0',
      changedBackends: ['CRANELIFT'],
      profileIdsByBackend: {},
    },
  ],
}

describe('aotSelection', () => {
  it('orders alpha, beta, rc, and stable versions consistently with backend', () => {
    expect(compareWasmlineVersions('1.0.0-alpha1', '1.0.0-beta1')).toBe(-1)
    expect(compareWasmlineVersions('1.0.0-beta1', '1.0.0-beta3')).toBe(-1)
    expect(compareWasmlineVersions('1.0.0-beta3', '1.0.0-rc1')).toBe(-1)
    expect(compareWasmlineVersions('1.0.0-rc1', '1.0.0')).toBe(-1)
    expect(compareWasmlineVersions('1.0.0', '1.0.0')).toBe(0)
  })

  it('resolves exact versions, ranges, and window anchors', () => {
    expect(resolveAotSelection(singleGenCatalog, ['1.0.0-beta2'])).toMatchObject({ valid: true, generations: [1] })
    expect(resolveAotSelection(singleGenCatalog, ['1.0.0-beta1..1.0.0-beta3'])).toMatchObject({ valid: true, generations: [1] })
    expect(resolveAotSelection(multiGenCatalog, ['latest:before=1'])).toMatchObject({ valid: true, generations: [1, 2] })
    expect(resolveAotSelection(multiGenCatalog, ['1.0.0-beta1..1.0.0-beta3'])).toMatchObject({ valid: true, generations: [1] })
    expect(resolveAotSelection(multiGenCatalog, ['1.1.0..1.2.0'])).toMatchObject({ valid: true, generations: [2] })
  })

  it('rejects out-of-range, reversed, or malformed expressions', () => {
    expect(resolveAotSelection(singleGenCatalog, ['0.9.0']).valid).toBe(false)
    expect(resolveAotSelection(singleGenCatalog, ['1.0.0-beta3..1.0.0-beta1']).valid).toBe(false)
    expect(resolveAotSelection(singleGenCatalog, ['not-a-version']).valid).toBe(false)
    expect(resolveAotSelection(singleGenCatalog, ['foo:before=1']).valid).toBe(false)
    expect(resolveAotSelection(singleGenCatalog, ['latest:bad=x']).valid).toBe(false)
  })
})
