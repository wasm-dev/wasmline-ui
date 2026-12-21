import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { CSS_VARS, PRESETS, schemeFor } from '../design/palettes'
import { getMotionSettings } from './motion'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'

export { PRESETS, schemeFor } from '../design/palettes'
export type { PalettePreset } from '../design/palettes'
interface Origin { x: number; y: number }
interface TransitionDocument {
  startViewTransition?: (update: () => void) => { finished: Promise<void> }
}

export const useThemeStore = defineStore('theme', () => {
  const savedPalette = readStored(STORAGE_KEYS.palette, 'teal')
  const palette = ref(savedPalette === 'custom' || PRESETS.some((item) => item.id === savedPalette) ? savedPalette : 'teal')
  const tone = ref<'light' | 'dark'>(readStored(STORAGE_KEYS.tone) === 'dark' ? 'dark' : 'light')
  const customSeeds = ref([0x006a6b, 0x4b6462, 0x795a30])
  try {
    const value: unknown = JSON.parse(readStored(STORAGE_KEYS.customSeeds, 'null'))
    if (Array.isArray(value) && value.length === 3 && value.every((item) => Number.isInteger(item) && item >= 0 && item <= 0xffffff)) customSeeds.value = value
  } catch { /* Invalid browser storage does not prevent application startup. */ }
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

  function revealTransition(commit: () => void, origin?: Origin, direction: 'expand' | 'contract' = 'expand') {
    const reduced = typeof window.matchMedia === 'function' && window.matchMedia('(prefers-reduced-motion: reduce)').matches
    const motion = getMotionSettings()
    const style = motion.themeStyle
    const doc = document as TransitionDocument
    if (reduced || style === 'none') { commit(); return }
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
  return { palette, tone, scheme, customSeeds, setCustomSeeds, setAppearance, toggleTone, paletteMeta, PRESETS }
})
