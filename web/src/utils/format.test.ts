import { describe, expect, it } from 'vitest'
import { shortHash, formatBytes, formatPercent } from './format'

describe('format helpers', () => {
  it('formats bytes', () => {
    expect(formatBytes(0)).toBe('0 B')
    expect(formatBytes(1024)).toBe('1.0 KiB')
    expect(formatBytes(1024 * 1024)).toBe('1.0 MiB')
  })
  it('shortens hashes', () => {
    expect(shortHash('abcdef0123456789', 8)).toBe('abcdef01…')
    expect(shortHash('abc', 8)).toBe('abc')
  })
  it('formats percentages', () => {
    expect(formatPercent(42.25)).toBe('42.3%')
  })
})
