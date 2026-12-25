import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { CSS_VARS, PRESETS, schemeFor } from '../design/palettes'
import {
  CARD_STYLES,
  DEFAULT_CARD_STYLE,
  OPTICAL_CARD_STYLES,
  cardStyleMeta,
  isCardStyleId,
  type CardStyleId,
  type CardStyleMeta,
} from '../design/cardStyles'
import { getMotionSettings } from './motion'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'

export { PRESETS, schemeFor } from '../design/palettes'
export type { PalettePreset } from '../design/palettes'
export { CARD_STYLES, DEFAULT_CARD_STYLE, OPTICAL_CARD_STYLES, cardStyleMeta, isCardStyleId }
export type { CardStyleId, CardStyleMeta }

export type FontPresetId = 'chillround' | 'system' | 'rounded' | 'mono' | 'custom'

export const FONT_SIZE_MIN = 13
export const FONT_SIZE_MAX = 18
export const DEFAULT_FONT_SIZE = 14

const FONT_STACKS: Record<Exclude<FontPresetId, 'custom'>, string> = {
  chillround: '"ChillRound", ui-rounded, system-ui, -apple-system, "PingFang SC", "Noto Sans SC", sans-serif',
  system: 'system-ui, -apple-system, "Segoe UI", "PingFang SC", "Microsoft YaHei", "Noto Sans SC", sans-serif',
  rounded: 'ui-rounded, "Hiragino Maru Gothic ProN", "ChillRound", "PingFang SC", "Noto Sans SC", sans-serif',
  mono: 'ui-monospace, "JetBrains Mono", "Fira Code", "Cascadia Code", "SFMono-Regular", monospace',
}

const VALID_FONT_PRESETS: FontPresetId[] = ['chillround', 'system', 'rounded', 'mono', 'custom']

function clampFontSize(value: unknown): number {
  const num = typeof value === 'number' ? value : Number(value)
  if (!Number.isFinite(num)) return DEFAULT_FONT_SIZE
  return Math.max(FONT_SIZE_MIN, Math.min(FONT_SIZE_MAX, Math.round(num)))
}

function buildFontStack(preset: FontPresetId, customName: string): string {
  if (preset === 'custom') {
    const cleaned = customName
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
  return FONT_STACKS[preset === 'custom' ? 'chillround' : preset]
}

interface Origin { x: number; y: number }
interface TransitionDocument {
  startViewTransition?: (update: () => void) => { finished: Promise<void> }
}

export const useThemeStore = defineStore('theme', () => {
  const savedPalette = readStored(STORAGE_KEYS.palette, 'cobalt')
  const palette = ref(savedPalette === 'custom' || PRESETS.some((item) => item.id === savedPalette) ? savedPalette : 'cobalt')
  const tone = ref<'light' | 'dark'>(readStored(STORAGE_KEYS.tone) === 'dark' ? 'dark' : 'light')
  const customSeeds = ref([0x2b5ce6, 0x52607a, 0xa87b32])
  try {
    const value: unknown = JSON.parse(readStored(STORAGE_KEYS.customSeeds, 'null'))
    if (Array.isArray(value) && value.length === 3 && value.every((item) => Number.isInteger(item) && item >= 0 && item <= 0xffffff)) customSeeds.value = value
  } catch { /* Invalid browser storage does not prevent application startup. */ }

  const storedFontPreset = readStored(STORAGE_KEYS.fontPreset, 'chillround') as FontPresetId
  const fontPreset = ref<FontPresetId>(VALID_FONT_PRESETS.includes(storedFontPreset) ? storedFontPreset : 'chillround')
  const customFont = ref(readStored(STORAGE_KEYS.customFont, ''))
  const fontSize = ref(clampFontSize(readStored(STORAGE_KEYS.fontSize, String(DEFAULT_FONT_SIZE))))
  const savedCardStyle = readStored(STORAGE_KEYS.cardStyle, 'default')
  const cardStyle = ref<CardStyleId>(isCardStyleId(savedCardStyle) ? savedCardStyle : 'default')

  const scheme = computed(() => schemeFor(palette.value, tone.value === 'dark', customSeeds.value))
  let transitionRevision = 0

  watch(scheme, (value) => {
    const root = document.documentElement
    root.dataset.palette = palette.value
    root.dataset.tone = tone.value
    for (const [key, color] of Object.entries(value)) if (CSS_VARS[key]) root.style.setProperty(CSS_VARS[key], color)
    writeStored(STORAGE_KEYS.palette, palette.value)
    writeStored(STORAGE_KEYS.tone, tone.value)
    writeStored(STORAGE_KEYS.customSeeds, JSON.stringify(customSeeds.value))
  }, { immediate: true })

  watch([fontPreset, customFont, fontSize], () => {
    const root = document.documentElement
    const bodyPx = clampFontSize(fontSize.value)
    const stack = buildFontStack(fontPreset.value, customFont.value)
    root.style.setProperty('--wl-font', stack)
    root.style.setProperty('--wl-text-body', `${bodyPx}px`)
    root.style.setProperty('--wl-text-sm', `${Math.max(12, bodyPx - 1)}px`)
    root.style.setProperty('--wl-text-xs', `${Math.max(11, bodyPx - 2)}px`)
    root.style.setProperty('--wl-text-section', `${bodyPx + 2}px`)
    root.style.setProperty('--wl-text-page', `${Math.min(34, bodyPx * 2)}px`)
    writeStored(STORAGE_KEYS.fontPreset, fontPreset.value)
    writeStored(STORAGE_KEYS.customFont, customFont.value.trim() || null)
    writeStored(STORAGE_KEYS.fontSize, String(bodyPx))
  }, { immediate: true })

  watch(cardStyle, (value) => {
    const root = document.documentElement
    root.dataset.cardStyle = value
    writeStored(STORAGE_KEYS.cardStyle, value)
  }, { immediate: true, flush: 'sync' })

  function clearActiveButtonRipples() {
    if (typeof document === 'undefined') return
    // Prevent half-expanded click ripples from being frozen into View Transition snapshots.
    document.querySelectorAll('.wl-btn-ripple').forEach((el) => el.remove())
  }

  function revealTransition(commit: () => void, origin?: Origin, direction: 'expand' | 'contract' = 'expand') {
    const reduced = typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
    const motion = getMotionSettings()
    const style = motion.themeStyle
    const doc = document as TransitionDocument
    if (reduced || style === 'none') { commit(); return }
    clearActiveButtonRipples()
    const point = origin || { x: window.innerWidth - 40, y: 28 }
    const radius = Math.hypot(Math.max(point.x, window.innerWidth - point.x), Math.max(point.y, window.innerHeight - point.y))
    if (!doc.startViewTransition) {
      commit()
      document.querySelectorAll('.wl-theme-disc').forEach((disc) => disc.remove())
      const disc = document.createElement('div')
      disc.className = `wl-theme-disc is-${style}`
      disc.setAttribute('aria-hidden', 'true')
      disc.style.setProperty('--disc-x', `${point.x}px`)
      disc.style.setProperty('--disc-y', `${point.y}px`)
      disc.style.setProperty('--disc-r', `${radius}px`)
      const timer = window.setTimeout(() => disc.remove(), Math.max(800, motion.themeDuration + 400))
      disc.addEventListener('animationend', () => { clearTimeout(timer); disc.remove() }, { once: true })
      document.body.appendChild(disc)
      return
    }
    const current = ++transitionRevision
    const root = document.documentElement
    root.style.setProperty('--wl-vt-x', `${point.x}px`)
    root.style.setProperty('--wl-vt-y', `${point.y}px`)
    root.style.setProperty('--wl-vt-cover', `${radius / 0.6}px`)
    root.dataset.vt = style === 'circle-reveal' ? direction : style
    function cleanup() {
      if (current !== transitionRevision) return
      delete root.dataset.vt
      for (const name of ['--wl-vt-x', '--wl-vt-y', '--wl-vt-cover']) root.style.removeProperty(name)
    }
    try {
      doc.startViewTransition(() => { if (current === transitionRevision) commit() }).finished.catch(() => {}).finally(cleanup)
    } catch { commit(); cleanup() }
  }

  function setAppearance(nextPalette: string, nextTone: 'light' | 'dark', origin?: Origin) {
    if (nextPalette !== 'custom' && !PRESETS.some((item) => item.id === nextPalette)) return
    if (nextPalette === palette.value && nextTone === tone.value) return
    const direction = nextPalette !== palette.value || nextTone === 'dark' ? 'expand' : 'contract'
    revealTransition(() => { palette.value = nextPalette; tone.value = nextTone }, origin, direction)
  }
  function setCustomSeeds(hexColors: string[]): boolean {
    if (hexColors.length !== 3 || hexColors.some((value) => !/^#[0-9a-f]{6}$/i.test(value))) return false
    customSeeds.value = hexColors.map((value) => parseInt(value.slice(1), 16))
    setAppearance('custom', tone.value)
    return true
  }
  function toggleTone(origin?: Origin) { setAppearance(palette.value, tone.value === 'dark' ? 'light' : 'dark', origin) }
  function paletteMeta(id: string) { return id === 'custom' ? { zh: '自定义', en: 'Custom' } : PRESETS.find((item) => item.id === id) || PRESETS[0] }
  function setFontPreset(preset: FontPresetId) {
    if (VALID_FONT_PRESETS.includes(preset)) fontPreset.value = preset
  }
  function setCustomFont(name: string) {
    customFont.value = name
  }
  function setFontSize(px: number) {
    fontSize.value = clampFontSize(px)
  }
  function resetTypography() {
    fontPreset.value = 'chillround'
    customFont.value = ''
    fontSize.value = DEFAULT_FONT_SIZE
  }
  function setCardStyle(next: CardStyleId, origin?: Origin) {
    if (!isCardStyleId(next)) return
    if (next === cardStyle.value) return
    const direction = next === 'default' ? 'contract' : 'expand'
    if (origin) {
      revealTransition(() => { cardStyle.value = next }, origin, direction)
    } else {
      cardStyle.value = next
    }
  }
  function resetCardStyle(origin?: Origin) {
    setCardStyle('default', origin)
  }

  return {
    palette, tone, scheme, customSeeds,
    fontPreset, customFont, fontSize,
    cardStyle,
    setCustomSeeds, setAppearance, toggleTone, paletteMeta,
    setFontPreset, setCustomFont, setFontSize, resetTypography,
    setCardStyle, resetCardStyle, cardStyleMeta,
    PRESETS, CARD_STYLES, OPTICAL_CARD_STYLES,
  }
})
