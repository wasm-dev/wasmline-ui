import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'

export interface PalettePreset {
  id: string
  zh: string
  en: string
  seeds: number[]
  achromatic?: boolean
  curated?: boolean
}

export const PRESETS: PalettePreset[] = [
  { id: 'monochrome', zh: '默认', en: 'Default', seeds: [0x505050, 0x5e5e5e, 0x666666], achromatic: true },
  { id: 'teal', zh: '青绿', en: 'Teal', seeds: [0x006a6b, 0x4b6462, 0x795a30], curated: true },
  { id: 'green_apple', zh: '青苹果', en: 'Green Apple', seeds: [0x386a20, 0x53643d, 0x166b70] },
  { id: 'lavender', zh: '薰衣草', en: 'Lavender', seeds: [0x6750a4, 0x775582, 0x9a405d] },
  { id: 'midnight_dusk', zh: '午夜', en: 'Midnight', seeds: [0x475d92, 0x5d537b, 0x98516f] },
  { id: 'ocean', zh: '海洋', en: 'Ocean', seeds: [0x00639a, 0x006d77, 0x7650a0] },
  { id: 'rose', zh: '玫瑰', en: 'Rose', seeds: [0xa33362, 0x80536d, 0x8d571d] },
  { id: 'sunset', zh: '日落', en: 'Sunset', seeds: [0xa94322, 0x96536d, 0x775b00] },
  { id: 'forest', zh: '森林', en: 'Forest', seeds: [0x236847, 0x486b32, 0x90602e] },
  { id: 'amber', zh: '琥珀', en: 'Amber', seeds: [0x895200, 0x6b6428, 0x9a453c] },
  { id: 'arctic', zh: '极地', en: 'Arctic', seeds: [0x006a79, 0x44618c, 0x6c569a] },
  { id: 'plum', zh: '梅紫', en: 'Plum', seeds: [0x853d89, 0x9a445a, 0x4f648e] },
  { id: 'sand', zh: '暖沙', en: 'Sand', seeds: [0x806044, 0x686438, 0x356d70] },
]

const BASE_LIGHT: Record<string, string> = {
  primary: '#006A6B', onPrimary: '#FFFFFF',
  primaryContainer: '#B5F0EC', onPrimaryContainer: '#003E3F',
  secondary: '#4B6462', onSecondary: '#FFFFFF',
  secondaryContainer: '#D6E7E3', onSecondaryContainer: '#233B37',
  tertiary: '#795A30', onTertiary: '#FFFFFF',
  tertiaryContainer: '#F7DEB2', onTertiaryContainer: '#48330F',
  background: '#F7FAF9', onBackground: '#192522',
  surface: '#FFFFFF', onSurface: '#192522',
  surfaceVariant: '#E2EAE7', onSurfaceVariant: '#51625C',
  surfaceContainerLowest: '#FFFFFF', surfaceContainerLow: '#F0F5F3',
  surfaceContainer: '#E9F0EE', surfaceContainerHigh: '#E2EAE7',
  surfaceContainerHighest: '#DCE4E1',
  outline: '#74847D', outlineVariant: '#D6DFD9',
  inverseSurface: '#293632', inverseOnSurface: '#F0F5F3', inversePrimary: '#78D6CF',
  error: '#BA1A1A', onError: '#FFFFFF',
  errorContainer: '#FFDAD6', onErrorContainer: '#410002',
}

const BASE_DARK: Record<string, string> = {
  primary: '#78D6CF', onPrimary: '#003735',
  primaryContainer: '#00514E', onPrimaryContainer: '#A4F0E9',
  secondary: '#B4CDC4', onSecondary: '#20352E',
  secondaryContainer: '#374B43', onSecondaryContainer: '#D6E7E3',
  tertiary: '#E8C188', onTertiary: '#432C0B',
  tertiaryContainer: '#5D431F', onTertiaryContainer: '#F7DEB2',
  background: '#101716', onBackground: '#E1ECE7',
  surface: '#131B19', onSurface: '#E1ECE7',
  surfaceVariant: '#344A40', onSurfaceVariant: '#B6C8BF',
  surfaceContainerLowest: '#0C1210', surfaceContainerLow: '#19231F',
  surfaceContainer: '#1E2924', surfaceContainerHigh: '#28342E',
  surfaceContainerHighest: '#334039',
  outline: '#7F9288', outlineVariant: '#344A40',
  inverseSurface: '#E1ECE7', inverseOnSurface: '#293632', inversePrimary: '#006A6B',
  error: '#FFB4AB', onError: '#690005',
  errorContainer: '#93000A', onErrorContainer: '#FFDAD6',
}

const CSS_VARS: Record<string, string> = {
  primary: '--wl-primary', onPrimary: '--wl-on-primary',
  primaryContainer: '--wl-primary-container', onPrimaryContainer: '--wl-on-primary-container',
  secondary: '--wl-secondary', onSecondary: '--wl-on-secondary',
  secondaryContainer: '--wl-secondary-container', onSecondaryContainer: '--wl-on-secondary-container',
  tertiary: '--wl-tertiary', onTertiary: '--wl-on-tertiary',
  tertiaryContainer: '--wl-tertiary-container', onTertiaryContainer: '--wl-on-tertiary-container',
  background: '--wl-background', onBackground: '--wl-on-background',
  surface: '--wl-surface', onSurface: '--wl-on-surface',
  surfaceVariant: '--wl-surface-variant', onSurfaceVariant: '--wl-on-surface-variant',
  surfaceContainerLowest: '--wl-surface-container-lowest',
  surfaceContainerLow: '--wl-surface-container-low',
  surfaceContainer: '--wl-surface-container',
  surfaceContainerHigh: '--wl-surface-container-high',
  surfaceContainerHighest: '--wl-surface-container-highest',
  outline: '--wl-outline', outlineVariant: '--wl-outline-variant',
  inverseSurface: '--wl-inverse-surface', inverseOnSurface: '--wl-inverse-on-surface',
  inversePrimary: '--wl-inverse-primary',
  error: '--wl-error', onError: '--wl-on-error',
  errorContainer: '--wl-error-container', onErrorContainer: '--wl-on-error-container',
}

export function schemeFor(paletteId: string, dark: boolean): Record<string, string> {
  const defaultScheme = dark ? BASE_DARK : BASE_LIGHT
  if (paletteId === 'teal') return { ...defaultScheme }
  const preset = PRESETS.find((item) => item.id === paletteId) || PRESETS[0]
  const seeds = preset.seeds
  const intToRgb = (value: number): [number, number, number] => [
    ((value >> 16) & 255) / 255,
    ((value >> 8) & 255) / 255,
    (value & 255) / 255,
  ]
  const hexToRgb = (hex: string) => intToRgb(parseInt(hex.replace('#', ''), 16))
  const rgbToHex = (rgb: number[]) =>
    `#${rgb
      .map((channel) => Math.max(0, Math.min(255, Math.round(channel * 255))).toString(16).padStart(2, '0'))
      .join('')
      .toUpperCase()}`
  const lerpRgb = (a: number[], b: number[], t: number) => a.map((value, index) => value + (b[index] - value) * t)
  const luminance = (rgb: number[]) => {
    const [r, g, b] = rgb.map((value) => (value <= 0.04045 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
  }
  const contrast = (a: number[], b: number[]) => {
    const la = luminance(a)
    const lb = luminance(b)
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05)
  }
  const foreground = (rgb: number[]) => (contrast(rgb, [1, 1, 1]) >= contrast(rgb, [0, 0, 0]) ? '#FFFFFF' : '#000000')
  const tint = intToRgb(seeds[0])
  const neutral = (tone: number) => {
    const mixed = lerpRgb([tone, tone, tone], tint, preset.achromatic ? 0 : 0.035)
    return rgbToHex(mixed)
  }
  const base = {
    ...defaultScheme,
    background: neutral(dark ? 0.06 : 0.98),
    surface: neutral(dark ? 0.08 : 1.0),
    surfaceContainerLowest: neutral(dark ? 0.04 : 1.0),
    surfaceContainerLow: neutral(dark ? 0.10 : 0.96),
    surfaceContainer: neutral(dark ? 0.13 : 0.93),
    surfaceContainerHigh: neutral(dark ? 0.17 : 0.90),
    surfaceContainerHighest: neutral(dark ? 0.21 : 0.87),
    onSurface: neutral(dark ? 0.92 : 0.12),
    onBackground: neutral(dark ? 0.92 : 0.12),
    onSurfaceVariant: neutral(dark ? 0.77 : 0.34),
    outline: neutral(dark ? 0.58 : 0.46),
    outlineVariant: neutral(dark ? 0.28 : 0.83),
    inverseSurface: neutral(dark ? 0.92 : 0.18),
    inverseOnSurface: neutral(dark ? 0.18 : 0.96),
  }
  const accent = (seed: number) => {
    const seedRgb = intToRgb(seed)
    const target = dark ? [1, 1, 1] : [0, 0, 0]
    const fg = dark ? [0, 0, 0] : [1, 1, 1]
    const surfaces = [
      base.background, base.surface, base.surfaceContainerLowest, base.surfaceContainerLow,
      base.surfaceContainer, base.surfaceContainerHigh, base.surfaceContainerHighest,
    ].map(hexToRgb)
    let result: number[] = seedRgb
    for (let step = 0; step <= 20; step++) {
      result = lerpRgb(seedRgb, target, step / 20)
      if (contrast(result, fg) >= 4.5 && surfaces.every((surface) => contrast(result, surface) >= 4.5)) break
    }
    return result
  }
  const container = (seed: number) => lerpRgb(dark ? [0, 0, 0] : [1, 1, 1], intToRgb(seed), dark ? 0.32 : 0.20)
  const primary = accent(seeds[0])
  const secondary = accent(seeds[1])
  const tertiary = accent(seeds[2])
  const primaryContainer = container(seeds[0])
  const secondaryContainer = container(seeds[1])
  const tertiaryContainer = container(seeds[2])
  const inversePrimary = accent(seeds[0])
  return {
    ...base,
    primary: rgbToHex(primary), onPrimary: foreground(primary),
    primaryContainer: rgbToHex(primaryContainer), onPrimaryContainer: foreground(primaryContainer),
    secondary: rgbToHex(secondary), onSecondary: foreground(secondary),
    secondaryContainer: rgbToHex(secondaryContainer), onSecondaryContainer: foreground(secondaryContainer),
    tertiary: rgbToHex(tertiary), onTertiary: foreground(tertiary),
    tertiaryContainer: rgbToHex(tertiaryContainer), onTertiaryContainer: foreground(tertiaryContainer),
    inversePrimary: rgbToHex(inversePrimary),
  }
}

export const useThemeStore = defineStore('theme', () => {
  const palette = ref<string>('monochrome')
  const tone = ref<'light' | 'dark'>('light')
  try {
    const savedPalette = localStorage.getItem('wasmline_ui_palette')
    const savedTone = localStorage.getItem('wasmline_ui_tone')
    if (savedPalette && (savedPalette === 'custom' || PRESETS.some((item) => item.id === savedPalette))) palette.value = savedPalette
    if (savedTone === 'dark' || savedTone === 'light') tone.value = savedTone
  } catch (_) {}
  const scheme = computed(() => schemeFor(palette.value, tone.value === 'dark'))

  function applyScheme() {
    const root = document.documentElement
    root.setAttribute('data-palette', palette.value)
    root.setAttribute('data-tone', tone.value)
    Object.entries(scheme.value).forEach(([key, value]) => {
      const cssVar = CSS_VARS[key]
      if (cssVar) root.style.setProperty(cssVar, value)
    })
  }
  watch(scheme, () => {
    applyScheme()
    try {
      localStorage.setItem('wasmline_ui_palette', palette.value)
      localStorage.setItem('wasmline_ui_tone', tone.value)
    } catch (_) {}
  }, { immediate: true })

  function prefersReducedMotion() {
    return typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  }

  function revealTransition(commit: () => void, origin?: { x: number; y: number }, direction: 'expand' | 'contract' = 'expand') {
    if (prefersReducedMotion() || typeof document === 'undefined' || !(document as any).startViewTransition) {
      commit()
      if (typeof document !== 'undefined') {
        const point = origin || { x: window.innerWidth - 40, y: 28 }
        const radius = Math.hypot(Math.max(point.x, window.innerWidth - point.x), Math.max(point.y, window.innerHeight - point.y))
        const disc = document.createElement('div')
        disc.className = 'wl-theme-disc'
        disc.setAttribute('aria-hidden', 'true')
        disc.style.setProperty('--disc-x', `${point.x}px`)
        disc.style.setProperty('--disc-y', `${point.y}px`)
        disc.style.setProperty('--disc-r', `${radius}px`)
        disc.addEventListener('animationend', () => disc.remove(), { once: true })
        window.setTimeout(() => disc.remove(), 1200)
        document.body.appendChild(disc)
      }
      return
    }
    const point = origin || { x: window.innerWidth - 40, y: 28 }
    const radius = Math.hypot(Math.max(point.x, window.innerWidth - point.x), Math.max(point.y, window.innerHeight - point.y))
    const root = document.documentElement
    root.style.setProperty('--wl-vt-x', `${point.x}px`)
    root.style.setProperty('--wl-vt-y', `${point.y}px`)
    root.style.setProperty('--wl-vt-cover', `${radius / 0.6}px`)
    root.dataset.vt = direction
    try {
      const transition = (document as any).startViewTransition(() => commit())
      transition.finished.catch(() => {}).finally(() => {
        delete root.dataset.vt
        root.style.removeProperty('--wl-vt-x')
        root.style.removeProperty('--wl-vt-y')
        root.style.removeProperty('--wl-vt-cover')
      })
    } catch (_) {
      commit()
      delete root.dataset.vt
    }
  }

  function setAppearance(nextPalette: string, nextTone: 'light' | 'dark', origin?: { x: number; y: number }) {
    if (nextPalette === palette.value && nextTone === tone.value) return
    const paletteChanged = nextPalette !== palette.value
    const direction: 'expand' | 'contract' = paletteChanged ? 'expand' : nextTone === 'dark' ? 'expand' : 'contract'
    revealTransition(() => {
      palette.value = nextPalette
      tone.value = nextTone
    }, origin, direction)
  }

  function toggleTone(origin?: { x: number; y: number }) {
    setAppearance(palette.value, tone.value === 'dark' ? 'light' : 'dark', origin)
  }

  function paletteMeta(id: string) {
    if (id === 'custom') return { zh: '自定义', en: 'Custom' }
    return PRESETS.find((item) => item.id === id) || PRESETS[0]
  }

  return { palette, tone, scheme, setAppearance, toggleTone, paletteMeta, PRESETS }
})
