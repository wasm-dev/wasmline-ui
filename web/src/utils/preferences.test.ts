import { describe, expect, it } from 'vitest'
import { readUiPreferences } from './preferences'
import { validateGitHubUrl } from '../features/github/validateUrl'

describe('stored UI preferences', () => {
  it('retains supported strings, arrays and false values', () => {
    expect(readUiPreferences({ defaultGenerations: ['current'], defaultTargets: 'pulley64', autoDownload: false })).toEqual({ defaultGenerations: ['current'], defaultTargets: 'pulley64', autoDownload: false })
  })
  it('ignores malformed historical JSON fields', () => {
    for (const value of [null, 3, [], 'text']) expect(readUiPreferences(value)).toEqual({})
    const result = readUiPreferences({ defaultTargets: 4, defaultGenerations: ['current', 2], autoDownload: 'false' })
    expect(result.defaultTargets).toBe(undefined); expect(result.defaultGenerations).toBe(undefined); expect(result.autoDownload).toBe(undefined)
  })
})
describe('GitHub URL input', () => {
  it('accepts only supported HTTPS resources', () => {
    expect(validateGitHubUrl(' https://github.com/example/repository ')).toBe('https://github.com/example/repository')
    expect(validateGitHubUrl('https://raw.githubusercontent.com/example/repository/main/manifest.wlm')).toContain('raw.githubusercontent.com')
  })
  it('rejects credentials, other hosts, custom ports and empty input', () => {
    for (const value of ['', 'http://github.com/example/repository', 'https://example.test/', 'https://account:fixed@github.com/example/repository', 'https://:fixed@github.com/example/repository', 'https://github.com:8080/example/repository']) {
      let rejected = false
      try { validateGitHubUrl(value) } catch { rejected = true }
      expect(rejected).toBe(true)
    }
  })
})
