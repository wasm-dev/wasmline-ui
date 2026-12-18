import { describe, expect, it } from 'vitest'
import { PRESETS, schemeFor } from './theme'

describe('theme schemes', () => {
  it('computes light and dark accent roles for every preset', () => {
    for (const preset of PRESETS) {
      const light = schemeFor(preset.id, false)
      const dark = schemeFor(preset.id, true)
      expect(light.primary).toMatch(/^#[0-9A-F]{6}$/)
      expect(dark.primary).toMatch(/^#[0-9A-F]{6}$/)
      expect(light.surface).not.toBe(dark.surface)
    }
  })
})
