/* Port of web/src/design/palettes.ts for standalone design-h5 without build step. */

export const PRESETS = [
  { id: 'cobalt', zh: '钴蓝雾灰', en: 'Cobalt Slate', seeds: [0x2b5ce6, 0x52607a, 0xa87b32], curated: true },
  { id: 'teal', zh: '青绿', en: 'Teal', seeds: [0x006a6b, 0x4b6462, 0x795a30], curated: true },
  { id: 'monochrome', zh: '单色', en: 'Monochrome', seeds: [0x505050, 0x5e5e5e, 0x666666], achromatic: true },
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

const BASE_LIGHT = {
  primary: '#2B5CE6', onPrimary: '#FFFFFF',
  primaryContainer: '#DCE6FF', onPrimaryContainer: '#123280',
  secondary: '#52607A', onSecondary: '#FFFFFF',
  secondaryContainer: '#E1E7F3', onSecondaryContainer: '#23304A',
  tertiary: '#A87B32', onTertiary: '#FFFFFF',
  tertiaryContainer: '#F5E7CC', onTertiaryContainer: '#4B3308',
  background: '#E8EDF5', onBackground: '#182030',
  surface: '#FFFFFF', onSurface: '#182030',
  surfaceVariant: '#DCE3F0', onSurfaceVariant: '#56627A',
  surfaceContainerLowest: '#FFFFFF', surfaceContainerLow: '#F4F7FC',
  surfaceContainer: '#ECF0F8', surfaceContainerHigh: '#E2E8F3',
  surfaceContainerHighest: '#D7DFEE',
  outline: '#7B879E', outlineVariant: '#A9B4C7',
  inverseSurface: '#242D40', inverseOnSurface: '#EDF1F9', inversePrimary: '#6D9BFF',
  error: '#D13438', onError: '#FFFFFF',
  errorContainer: '#FDE4E4', onErrorContainer: '#5C1013',
}

const BASE_DARK = {
  primary: '#6D9BFF', onPrimary: '#081D4D',
  primaryContainer: '#1B356B', onPrimaryContainer: '#DAE6FF',
  secondary: '#9FB1CE', onSecondary: '#1B273D',
  secondaryContainer: '#242F45', onSecondaryContainer: '#DCE5F5',
  tertiary: '#E5BE78', onTertiary: '#412D08',
  tertiaryContainer: '#4B3814', onTertiaryContainer: '#FAEBCD',
  background: '#0E131E', onBackground: '#E8EEF8',
  surface: '#171E2E', onSurface: '#E8EEF8',
  surfaceVariant: '#273248', onSurfaceVariant: '#9AA7BF',
  surfaceContainerLowest: '#0B0F18', surfaceContainerLow: '#1B2335',
  surfaceContainer: '#212B40', surfaceContainerHigh: '#29354E',
  surfaceContainerHighest: '#32405C',
  outline: '#6B7A96', outlineVariant: '#364561',
  inverseSurface: '#E8EEF8', inverseOnSurface: '#182030', inversePrimary: '#2B5CE6',
  error: '#FF8A8E', onError: '#540B10',
  errorContainer: '#69151B', onErrorContainer: '#FFDAD9',
}

const TEAL_LIGHT = {
  primary: '#0E7471', onPrimary: '#FFFFFF',
  primaryContainer: '#DCF2EF', onPrimaryContainer: '#155452',
  secondary: '#4B6462', onSecondary: '#FFFFFF',
  secondaryContainer: '#DFECE9', onSecondaryContainer: '#2A433F',
  tertiary: '#795A30', onTertiary: '#FFFFFF',
  tertiaryContainer: '#F7DEB2', onTertiaryContainer: '#48330F',
  background: '#E7F0EE', onBackground: '#192522',
  surface: '#FFFFFF', onSurface: '#192522',
  surfaceVariant: '#DCE7E4', onSurfaceVariant: '#51625C',
  surfaceContainerLowest: '#FFFFFF', surfaceContainerLow: '#F1F6F5',
  surfaceContainer: '#E9F0EE', surfaceContainerHigh: '#E0E9E6',
  surfaceContainerHighest: '#D5E1DD',
  outline: '#74847D', outlineVariant: '#AABCB5',
  inverseSurface: '#293632', inverseOnSurface: '#F0F5F3', inversePrimary: '#7FD1CA',
  error: '#BA1A1A', onError: '#FFFFFF',
  errorContainer: '#FFDAD6', onErrorContainer: '#410002',
}

const TEAL_DARK = {
  primary: '#7FD1CA', onPrimary: '#0B3A38',
  primaryContainer: '#1B4341', onPrimaryContainer: '#C5EFEA',
  secondary: '#B4CDC4', onSecondary: '#20352E',
  secondaryContainer: '#374B43', onSecondaryContainer: '#D6E7E3',
  tertiary: '#E8C188', onTertiary: '#432C0B',
  tertiaryContainer: '#5D431F', onTertiaryContainer: '#F7DEB2',
  background: '#0F1615', onBackground: '#E1ECE7',
  surface: '#151E1C', onSurface: '#E1ECE7',
  surfaceVariant: '#2A3C36', onSurfaceVariant: '#B6C8BF',
  surfaceContainerLowest: '#0B110F', surfaceContainerLow: '#19231F',
  surfaceContainer: '#1E2924', surfaceContainerHigh: '#28342E',
  surfaceContainerHighest: '#334039',
  outline: '#7F9288', outlineVariant: '#344A40',
  inverseSurface: '#E1ECE7', inverseOnSurface: '#293632', inversePrimary: '#0E7471',
  error: '#FFB4AB', onError: '#690005',
  errorContainer: '#93000A', onErrorContainer: '#FFDAD6',
}

export const CSS_VARS = {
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

export const FONT_STACKS = {
  chillround: '"ChillRound", ui-rounded, system-ui, -apple-system, "PingFang SC", "Noto Sans SC", sans-serif',
  system: 'system-ui, -apple-system, "Segoe UI", "PingFang SC", "Microsoft YaHei", "Noto Sans SC", sans-serif',
  rounded: 'ui-rounded, "Hiragino Maru Gothic ProN", "ChillRound", "PingFang SC", "Noto Sans SC", sans-serif',
  mono: 'ui-monospace, "JetBrains Mono", "Fira Code", "Cascadia Code", "SFMono-Regular", monospace',
}

export function buildFontStack(preset, customName = '') {
  if (preset === 'custom') {
    const cleaned = String(customName)
      .trim()
      .replace(/[;{}<>]/g, '')
      .split(',')
      .map((part) => part.trim().replace(/^['"]|['"]$/g, ''))
      .filter(Boolean)
      .map((part) => (/\s/.test(part) ? `"${part}"` : part))
    if (cleaned.length) {
      return `${cleaned.join(', ')}, "ChillRound", system-ui, sans-serif`
    }
  }
  return FONT_STACKS[preset === 'custom' ? 'chillround' : preset] || FONT_STACKS.chillround
}

export function schemeFor(paletteId, dark, customSeeds) {
  const defaultScheme = dark ? BASE_DARK : BASE_LIGHT
  if (paletteId === 'cobalt') return { ...defaultScheme }
  if (paletteId === 'teal') return { ...(dark ? TEAL_DARK : TEAL_LIGHT) }
  const preset = paletteId === 'custom' && Array.isArray(customSeeds) && customSeeds.length === 3
    ? { id: 'custom', zh: '自定义', en: 'Custom', seeds: customSeeds }
    : PRESETS.find((item) => item.id === paletteId) || PRESETS[0]
  const seeds = preset.seeds
  const intToRgb = (value) => [
    ((value >> 16) & 255) / 255,
    ((value >> 8) & 255) / 255,
    (value & 255) / 255,
  ]
  const hexToRgb = (hex) => intToRgb(parseInt(hex.replace('#', ''), 16))
  const rgbToHex = (rgb) =>
    `#${rgb
      .map((channel) => Math.max(0, Math.min(255, Math.round(channel * 255))).toString(16).padStart(2, '0'))
      .join('')
      .toUpperCase()}`
  const lerpRgb = (a, b, t) => a.map((value, index) => value + (b[index] - value) * t)
  const luminance = (rgb) => {
    const [r, g, b] = rgb.map((value) => (value <= 0.04045 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b
  }
  const contrast = (a, b) => {
    const la = luminance(a)
    const lb = luminance(b)
    return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05)
  }
  const foreground = (rgb) => (contrast(rgb, [1, 1, 1]) >= contrast(rgb, [0, 0, 0]) ? '#FFFFFF' : '#000000')
  const tint = intToRgb(seeds[0])
  const neutral = (tone) => {
    const mixed = lerpRgb([tone, tone, tone], tint, preset.achromatic ? 0 : 0.035)
    return rgbToHex(mixed)
  }
  const base = {
    ...defaultScheme,
    background: neutral(dark ? 0.06 : 0.925),
    surface: neutral(dark ? 0.09 : 1.0),
    surfaceContainerLowest: neutral(dark ? 0.05 : 1.0),
    surfaceContainerLow: neutral(dark ? 0.11 : 0.96),
    surfaceContainer: neutral(dark ? 0.14 : 0.935),
    surfaceContainerHigh: neutral(dark ? 0.17 : 0.90),
    surfaceContainerHighest: neutral(dark ? 0.21 : 0.865),
    onSurface: neutral(dark ? 0.92 : 0.12),
    onBackground: neutral(dark ? 0.92 : 0.12),
    onSurfaceVariant: neutral(dark ? 0.77 : 0.35),
    outline: neutral(dark ? 0.54 : 0.50),
    outlineVariant: neutral(dark ? 0.26 : 0.73),
    inverseSurface: neutral(dark ? 0.92 : 0.18),
    inverseOnSurface: neutral(dark ? 0.18 : 0.96),
  }
  const accent = (seed) => {
    const seedRgb = intToRgb(seed)
    const target = dark ? [1, 1, 1] : [0, 0, 0]
    const fg = dark ? [0, 0, 0] : [1, 1, 1]
    const surfaces = [
      base.background, base.surface, base.surfaceContainerLowest, base.surfaceContainerLow,
      base.surfaceContainer, base.surfaceContainerHigh, base.surfaceContainerHighest,
    ].map(hexToRgb)
    let result = seedRgb
    for (let step = 0; step <= 20; step++) {
      result = lerpRgb(seedRgb, target, step / 20)
      if (contrast(result, fg) >= 4.5 && surfaces.every((surface) => contrast(result, surface) >= 4.5)) break
    }
    return result
  }
  const container = (seed) => lerpRgb(dark ? [0, 0, 0] : [1, 1, 1], intToRgb(seed), dark ? 0.32 : 0.20)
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

export function intToHex(num) {
  return `#${(num & 0xffffff).toString(16).padStart(6, '0').toUpperCase()}`
}
