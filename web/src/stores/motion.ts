import { defineStore } from 'pinia'
import { reactive, watch } from 'vue'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'

export type TextMotionStyle =
  | 'wipe'
  | 'dot-matrix'
  | 'blur-morph'
  | 'slide-roll'
  | 'type-decode'
  | 'wave-split'
  | 'fade'
  | 'none'

export type PageMotionStyle = 'slide-up' | 'fade' | 'scale' | 'blur' | 'none'

export interface MotionSettings {
  textStyle: TextMotionStyle
  textDuration: number
  textApplyToLocale: boolean
  textApplyToContent: boolean
  layoutEnabled: boolean
  layoutDuration: number
  pageStyle: PageMotionStyle
  pageDuration: number
}

export const DEFAULT_MOTION_SETTINGS: MotionSettings = {
  textStyle: 'wipe',
  textDuration: 380,
  textApplyToLocale: true,
  textApplyToContent: true,
  layoutEnabled: true,
  layoutDuration: 280,
  pageStyle: 'slide-up',
  pageDuration: 280,
}

const VALID_TEXT_STYLES: TextMotionStyle[] = [
  'wipe',
  'dot-matrix',
  'blur-morph',
  'slide-roll',
  'type-decode',
  'wave-split',
  'fade',
  'none',
]
const VALID_PAGE_STYLES: PageMotionStyle[] = ['slide-up', 'fade', 'scale', 'blur', 'none']

function clamp(value: unknown, min: number, max: number, fallback: number): number {
  const num = typeof value === 'number' ? value : Number(value)
  if (!Number.isFinite(num)) return fallback
  return Math.max(min, Math.min(max, Math.round(num)))
}

function loadMotionSettings(): MotionSettings {
  try {
    const raw = readStored(STORAGE_KEYS.motion, '')
    if (!raw) return { ...DEFAULT_MOTION_SETTINGS }
    const parsed = JSON.parse(raw) as Partial<MotionSettings>
    return {
      textStyle: VALID_TEXT_STYLES.includes(parsed.textStyle as TextMotionStyle)
        ? (parsed.textStyle as TextMotionStyle)
        : DEFAULT_MOTION_SETTINGS.textStyle,
      textDuration: clamp(parsed.textDuration, 140, 960, DEFAULT_MOTION_SETTINGS.textDuration),
      textApplyToLocale: typeof parsed.textApplyToLocale === 'boolean'
        ? parsed.textApplyToLocale
        : DEFAULT_MOTION_SETTINGS.textApplyToLocale,
      textApplyToContent: typeof parsed.textApplyToContent === 'boolean'
        ? parsed.textApplyToContent
        : DEFAULT_MOTION_SETTINGS.textApplyToContent,
      layoutEnabled: typeof parsed.layoutEnabled === 'boolean'
        ? parsed.layoutEnabled
        : DEFAULT_MOTION_SETTINGS.layoutEnabled,
      layoutDuration: clamp(parsed.layoutDuration, 120, 600, DEFAULT_MOTION_SETTINGS.layoutDuration),
      pageStyle: VALID_PAGE_STYLES.includes(parsed.pageStyle as PageMotionStyle)
        ? (parsed.pageStyle as PageMotionStyle)
        : DEFAULT_MOTION_SETTINGS.pageStyle,
      pageDuration: clamp(parsed.pageDuration, 120, 600, DEFAULT_MOTION_SETTINGS.pageDuration),
    }
  } catch {
    return { ...DEFAULT_MOTION_SETTINGS }
  }
}

const currentMotion: MotionSettings = reactive(loadMotionSettings())

export function applyMotionCssVars(settings: MotionSettings = currentMotion) {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const layoutMs = settings.layoutEnabled ? settings.layoutDuration : 1
  const pageEnterMs = settings.pageStyle === 'none' ? 1 : settings.pageDuration
  const pageLeaveMs = settings.pageStyle === 'none' ? 1 : Math.max(80, Math.round(settings.pageDuration * 0.6))
  root.style.setProperty('--wl-dur-sidebar', `${layoutMs}ms`)
  root.style.setProperty('--wl-dur-layout', `${layoutMs}ms`)
  root.style.setProperty('--wl-dur-page-enter', `${pageEnterMs}ms`)
  root.style.setProperty('--wl-dur-page-leave', `${pageLeaveMs}ms`)
  root.dataset.pageMotion = settings.pageStyle
  root.dataset.layoutMotion = settings.layoutEnabled ? 'on' : 'off'
}

export function getMotionSettings(): MotionSettings {
  return currentMotion
}

export function resetMotionSettings() {
  Object.assign(currentMotion, DEFAULT_MOTION_SETTINGS)
  applyMotionCssVars(currentMotion)
  writeStored(STORAGE_KEYS.motion, JSON.stringify(currentMotion))
}

applyMotionCssVars(currentMotion)

export const useMotionStore = defineStore('motion', () => {
  watch(
    () => ({ ...currentMotion }),
    (next) => {
      applyMotionCssVars(next)
      writeStored(STORAGE_KEYS.motion, JSON.stringify(next))
    },
    { immediate: true, deep: true },
  )

  function update(patch: Partial<MotionSettings>) {
    if (patch.textStyle && VALID_TEXT_STYLES.includes(patch.textStyle)) currentMotion.textStyle = patch.textStyle
    if (patch.textDuration !== undefined) currentMotion.textDuration = clamp(patch.textDuration, 140, 960, currentMotion.textDuration)
    if (typeof patch.textApplyToLocale === 'boolean') currentMotion.textApplyToLocale = patch.textApplyToLocale
    if (typeof patch.textApplyToContent === 'boolean') currentMotion.textApplyToContent = patch.textApplyToContent
    if (typeof patch.layoutEnabled === 'boolean') currentMotion.layoutEnabled = patch.layoutEnabled
    if (patch.layoutDuration !== undefined) currentMotion.layoutDuration = clamp(patch.layoutDuration, 120, 600, currentMotion.layoutDuration)
    if (patch.pageStyle && VALID_PAGE_STYLES.includes(patch.pageStyle)) currentMotion.pageStyle = patch.pageStyle
    if (patch.pageDuration !== undefined) currentMotion.pageDuration = clamp(patch.pageDuration, 120, 600, currentMotion.pageDuration)
  }

  function reset() {
    resetMotionSettings()
  }

  return {
    settings: currentMotion,
    update,
    reset,
    defaults: DEFAULT_MOTION_SETTINGS,
  }
})
