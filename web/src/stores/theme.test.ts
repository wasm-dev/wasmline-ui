import { describe, expect, it } from 'vitest'
import { PRESETS, schemeFor, useThemeStore } from './theme'
import { createPinia, setActivePinia } from 'pinia'

describe('theme schemes', () => {
  it('validates custom seeds and applies their scheme', () => {
    const previous = Object.getOwnPropertyDescriptor(window, 'matchMedia')
    Object.defineProperty(window, 'matchMedia', { configurable: true, value: () => ({ matches: true }) })
    Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: { getItem: () => null, setItem: () => {}, removeItem: () => {} } })
    setActivePinia(createPinia())
    try {
      const theme = useThemeStore()
      expect(theme.setCustomSeeds(['#123456', '#654321', '#456789'])).toBe(true)
      expect(theme.palette).toBe('custom')
      expect(theme.customSeeds).toEqual([0x123456, 0x654321, 0x456789])
      expect(theme.scheme.primary).toMatch(/^#[0-9A-F]{6}$/)
      const seeds = [...theme.customSeeds]
      expect(theme.setCustomSeeds(['#invalid', '#654321', '#456789'])).toBe(false)
      expect(theme.customSeeds).toEqual(seeds)
    } finally { if (previous) Object.defineProperty(window, 'matchMedia', previous) }
  })

  it('does not commit unknown palette names', () => {
    setActivePinia(createPinia())
    const theme = useThemeStore()
    const original = theme.palette
    theme.setAppearance('unknown', 'dark')
    expect(theme.palette).toBe(original)
  })

  it('defaults to teal palette and lists teal first', () => {
    setActivePinia(createPinia())
    const theme = useThemeStore()
    expect(PRESETS[0].id).toBe('teal')
    expect(theme.palette).toBe('teal')
  })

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
