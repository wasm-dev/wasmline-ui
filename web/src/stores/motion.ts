import { defineStore } from 'pinia'
import { reactive, watch } from 'vue'
import { readStored, STORAGE_KEYS, writeStored } from '../utils/storage'

export type MotionPace = 'minimal' | 'crisp' | 'smooth' | 'graceful' | 'cinematic' | 'custom'

export type TextMotionStyle =
  | 'wipe'
  | 'dot-matrix'
  | 'blur-morph'
  | 'slide-roll'
  | 'type-decode'
  | 'wave-split'
  | 'flip-3d'
  | 'elastic-pop'
  | 'glitch-shift'
  | 'fade'
  | 'none'

export type GlobalTextMotionStyle = TextMotionStyle | 'custom'
export type TextMotionKind = 'locale' | 'content' | 'number'

export type LayoutMotionStyle = 'smooth' | 'spring' | 'glide' | 'snappy' | 'none'

export type PageMotionStyle = 'slide-up' | 'slide-left' | 'scale' | 'blur' | 'flip' | 'clip-wipe' | 'fade' | 'none'

export type IconMotionStyle = 'rotate-scale' | 'bounce' | 'flip' | 'blur' | 'slide-up' | 'fade' | 'none'

export type ThemeMotionStyle =
  | 'circle-reveal'
  | 'diamond-reveal'
  | 'curtain-wipe'
  | 'diagonal-sweep'
  | 'blur-dissolve'
  | 'crossfade'
  | 'none'

export type UiMotionStyle = 'slide-fade' | 'scale-pop' | 'blur-rise' | 'fade' | 'none'

export interface MotionDurations {
  textDuration: number
  layoutDuration: number
  pageDuration: number
  iconDuration: number
  themeDuration: number
  uiDuration: number
}

export const MOTION_PACE_PRESETS: Record<Exclude<MotionPace, 'custom'>, MotionDurations> = {
  minimal: { textDuration: 150, layoutDuration: 130, pageDuration: 140, iconDuration: 110, themeDuration: 220, uiDuration: 130 },
  crisp: { textDuration: 230, layoutDuration: 180, pageDuration: 190, iconDuration: 150, themeDuration: 320, uiDuration: 180 },
  smooth: { textDuration: 360, layoutDuration: 260, pageDuration: 280, iconDuration: 200, themeDuration: 450, uiDuration: 240 },
  graceful: { textDuration: 520, layoutDuration: 380, pageDuration: 400, iconDuration: 280, themeDuration: 620, uiDuration: 340 },
  cinematic: { textDuration: 720, layoutDuration: 500, pageDuration: 520, iconDuration: 360, themeDuration: 780, uiDuration: 440 },
}

export const LAYOUT_EASINGS: Record<LayoutMotionStyle, string> = {
  smooth: 'cubic-bezier(0.22, 1, 0.36, 1)',
  spring: 'cubic-bezier(0.34, 1.38, 0.64, 1)',
  glide: 'cubic-bezier(0.16, 1, 0.3, 1)',
  snappy: 'cubic-bezier(0.2, 0, 0, 1)',
  none: 'linear',
}

export interface MotionSettings extends MotionDurations {
  pace: MotionPace
  globalTextStyle: GlobalTextMotionStyle
  localeTextStyle: TextMotionStyle
  contentTextStyle: TextMotionStyle
  numberTextStyle: TextMotionStyle
  /** Legacy alias kept in sync with globalTextStyle / localeTextStyle */
  textStyle: TextMotionStyle
  textApplyToLocale: boolean
  textApplyToContent: boolean
  textApplyToNumber: boolean
  layoutStyle: LayoutMotionStyle
  layoutEnabled: boolean
  pageStyle: PageMotionStyle
  iconStyle: IconMotionStyle
  themeStyle: ThemeMotionStyle
  uiStyle: UiMotionStyle
}

export const DEFAULT_MOTION_SETTINGS: MotionSettings = {
  pace: 'smooth',
  globalTextStyle: 'custom',
  localeTextStyle: 'wipe',
  contentTextStyle: 'blur-morph',
  numberTextStyle: 'slide-roll',
  textStyle: 'wipe',
  textDuration: MOTION_PACE_PRESETS.smooth.textDuration,
  textApplyToLocale: true,
  textApplyToContent: true,
  textApplyToNumber: true,
  layoutStyle: 'smooth',
  layoutEnabled: true,
  layoutDuration: MOTION_PACE_PRESETS.smooth.layoutDuration,
  pageStyle: 'slide-up',
  pageDuration: MOTION_PACE_PRESETS.smooth.pageDuration,
  iconStyle: 'rotate-scale',
  iconDuration: MOTION_PACE_PRESETS.smooth.iconDuration,
  themeStyle: 'circle-reveal',
  themeDuration: MOTION_PACE_PRESETS.smooth.themeDuration,
  uiStyle: 'slide-fade',
  uiDuration: MOTION_PACE_PRESETS.smooth.uiDuration,
}

const VALID_PACES: MotionPace[] = ['minimal', 'crisp', 'smooth', 'graceful', 'cinematic', 'custom']
const VALID_TEXT_STYLES: TextMotionStyle[] = [
  'wipe', 'dot-matrix', 'blur-morph', 'slide-roll', 'type-decode',
  'wave-split', 'flip-3d', 'elastic-pop', 'glitch-shift', 'fade', 'none',
]
const VALID_GLOBAL_TEXT_STYLES: GlobalTextMotionStyle[] = ['custom', ...VALID_TEXT_STYLES]
const VALID_LAYOUT_STYLES: LayoutMotionStyle[] = ['smooth', 'spring', 'glide', 'snappy', 'none']
const VALID_PAGE_STYLES: PageMotionStyle[] = ['slide-up', 'slide-left', 'scale', 'blur', 'flip', 'clip-wipe', 'fade', 'none']
const VALID_ICON_STYLES: IconMotionStyle[] = ['rotate-scale', 'bounce', 'flip', 'blur', 'slide-up', 'fade', 'none']
const VALID_THEME_STYLES: ThemeMotionStyle[] = ['circle-reveal', 'diamond-reveal', 'curtain-wipe', 'diagonal-sweep', 'blur-dissolve', 'crossfade', 'none']
const VALID_UI_STYLES: UiMotionStyle[] = ['slide-fade', 'scale-pop', 'blur-rise', 'fade', 'none']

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
    const legacyTextStyle = VALID_TEXT_STYLES.includes(parsed.textStyle as TextMotionStyle)
      ? (parsed.textStyle as TextMotionStyle)
      : DEFAULT_MOTION_SETTINGS.textStyle
    const globalTextStyle = VALID_GLOBAL_TEXT_STYLES.includes(parsed.globalTextStyle as GlobalTextMotionStyle)
      ? (parsed.globalTextStyle as GlobalTextMotionStyle)
      : DEFAULT_MOTION_SETTINGS.globalTextStyle
    const localeTextStyle = VALID_TEXT_STYLES.includes(parsed.localeTextStyle as TextMotionStyle)
      ? (parsed.localeTextStyle as TextMotionStyle)
      : legacyTextStyle
    const contentTextStyle = VALID_TEXT_STYLES.includes(parsed.contentTextStyle as TextMotionStyle)
      ? (parsed.contentTextStyle as TextMotionStyle)
      : DEFAULT_MOTION_SETTINGS.contentTextStyle
    const numberTextStyle = VALID_TEXT_STYLES.includes(parsed.numberTextStyle as TextMotionStyle)
      ? (parsed.numberTextStyle as TextMotionStyle)
      : DEFAULT_MOTION_SETTINGS.numberTextStyle
    const layoutEnabled = typeof parsed.layoutEnabled === 'boolean'
      ? parsed.layoutEnabled
      : DEFAULT_MOTION_SETTINGS.layoutEnabled
    const layoutStyle = VALID_LAYOUT_STYLES.includes(parsed.layoutStyle as LayoutMotionStyle)
      ? (parsed.layoutStyle as LayoutMotionStyle)
      : (layoutEnabled ? DEFAULT_MOTION_SETTINGS.layoutStyle : 'none')

    return {
      pace: VALID_PACES.includes(parsed.pace as MotionPace) ? (parsed.pace as MotionPace) : DEFAULT_MOTION_SETTINGS.pace,
      globalTextStyle,
      localeTextStyle,
      contentTextStyle,
      numberTextStyle,
      textStyle: globalTextStyle !== 'custom' ? globalTextStyle : localeTextStyle,
      textDuration: clamp(parsed.textDuration, 120, 960, DEFAULT_MOTION_SETTINGS.textDuration),
      textApplyToLocale: typeof parsed.textApplyToLocale === 'boolean' ? parsed.textApplyToLocale : true,
      textApplyToContent: typeof parsed.textApplyToContent === 'boolean' ? parsed.textApplyToContent : true,
      textApplyToNumber: typeof parsed.textApplyToNumber === 'boolean' ? parsed.textApplyToNumber : true,
      layoutStyle,
      layoutEnabled: layoutStyle !== 'none',
      layoutDuration: clamp(parsed.layoutDuration, 110, 640, DEFAULT_MOTION_SETTINGS.layoutDuration),
      pageStyle: VALID_PAGE_STYLES.includes(parsed.pageStyle as PageMotionStyle)
        ? (parsed.pageStyle as PageMotionStyle)
        : DEFAULT_MOTION_SETTINGS.pageStyle,
      pageDuration: clamp(parsed.pageDuration, 110, 640, DEFAULT_MOTION_SETTINGS.pageDuration),
      iconStyle: VALID_ICON_STYLES.includes(parsed.iconStyle as IconMotionStyle)
        ? (parsed.iconStyle as IconMotionStyle)
        : DEFAULT_MOTION_SETTINGS.iconStyle,
      iconDuration: clamp(parsed.iconDuration, 90, 480, DEFAULT_MOTION_SETTINGS.iconDuration),
      themeStyle: VALID_THEME_STYLES.includes(parsed.themeStyle as ThemeMotionStyle)
        ? (parsed.themeStyle as ThemeMotionStyle)
        : DEFAULT_MOTION_SETTINGS.themeStyle,
      themeDuration: clamp(parsed.themeDuration, 160, 960, DEFAULT_MOTION_SETTINGS.themeDuration),
      uiStyle: VALID_UI_STYLES.includes(parsed.uiStyle as UiMotionStyle)
        ? (parsed.uiStyle as UiMotionStyle)
        : DEFAULT_MOTION_SETTINGS.uiStyle,
      uiDuration: clamp(parsed.uiDuration, 100, 560, DEFAULT_MOTION_SETTINGS.uiDuration),
    }
  } catch {
    return { ...DEFAULT_MOTION_SETTINGS }
  }
}

const currentMotion: MotionSettings = reactive(loadMotionSettings())

export function resolveTextMotionStyle(kind: TextMotionKind, settings: MotionSettings = currentMotion): TextMotionStyle {
  if (kind === 'locale' && !settings.textApplyToLocale) return 'none'
  if (kind === 'content' && !settings.textApplyToContent) return 'none'
  if (kind === 'number' && !settings.textApplyToNumber) return 'none'
  if (settings.globalTextStyle !== 'custom') return settings.globalTextStyle
  if (kind === 'locale') return settings.localeTextStyle
  if (kind === 'number') return settings.numberTextStyle
  return settings.contentTextStyle
}

export function getLayoutEasing(settings: MotionSettings = currentMotion): string {
  return LAYOUT_EASINGS[settings.layoutStyle] || LAYOUT_EASINGS.smooth
}

export function applyMotionCssVars(settings: MotionSettings = currentMotion) {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const layoutMs = settings.layoutEnabled && settings.layoutStyle !== 'none' ? settings.layoutDuration : 1
  const pageEnterMs = settings.pageStyle === 'none' ? 1 : settings.pageDuration
  const pageLeaveMs = settings.pageStyle === 'none' ? 1 : Math.max(80, Math.round(settings.pageDuration * 0.6))
  const iconMs = settings.iconStyle === 'none' ? 1 : settings.iconDuration
  const themeMs = settings.themeStyle === 'none' ? 1 : settings.themeDuration
  const uiMs = settings.uiStyle === 'none' ? 1 : settings.uiDuration

  root.style.setProperty('--wl-dur-sidebar', `${layoutMs}ms`)
  root.style.setProperty('--wl-dur-layout', `${layoutMs}ms`)
  root.style.setProperty('--wl-ease-layout', getLayoutEasing(settings))
  root.style.setProperty('--wl-dur-page-enter', `${pageEnterMs}ms`)
  root.style.setProperty('--wl-dur-page-leave', `${pageLeaveMs}ms`)
  root.style.setProperty('--wl-dur-icon', `${iconMs}ms`)
  root.style.setProperty('--wl-dur-theme-reveal', `${themeMs}ms`)
  root.style.setProperty('--wl-dur-theme-disc', `${Math.round(themeMs * 1.35)}ms`)
  root.style.setProperty('--wl-dur-ui', `${uiMs}ms`)

  root.dataset.pageMotion = settings.pageStyle
  root.dataset.layoutMotion = settings.layoutStyle
  root.dataset.iconMotion = settings.iconStyle
  root.dataset.themeMotion = settings.themeStyle
  root.dataset.uiMotion = settings.uiStyle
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

  function applyPace(pace: Exclude<MotionPace, 'custom'>) {
    const preset = MOTION_PACE_PRESETS[pace]
    if (!preset) return
    currentMotion.pace = pace
    currentMotion.textDuration = preset.textDuration
    currentMotion.layoutDuration = preset.layoutDuration
    currentMotion.pageDuration = preset.pageDuration
    currentMotion.iconDuration = preset.iconDuration
    currentMotion.themeDuration = preset.themeDuration
    currentMotion.uiDuration = preset.uiDuration
  }

  function update(patch: Partial<MotionSettings>) {
    let touchedDuration = false
    if (patch.pace && VALID_PACES.includes(patch.pace)) {
      if (patch.pace !== 'custom') {
        applyPace(patch.pace)
      } else {
        currentMotion.pace = 'custom'
      }
    }
    if (patch.globalTextStyle && VALID_GLOBAL_TEXT_STYLES.includes(patch.globalTextStyle)) {
      currentMotion.globalTextStyle = patch.globalTextStyle
      currentMotion.textStyle = patch.globalTextStyle !== 'custom' ? patch.globalTextStyle : currentMotion.localeTextStyle
    }
    if (patch.localeTextStyle && VALID_TEXT_STYLES.includes(patch.localeTextStyle)) {
      currentMotion.localeTextStyle = patch.localeTextStyle
      if (currentMotion.globalTextStyle === 'custom') currentMotion.textStyle = patch.localeTextStyle
    }
    if (patch.contentTextStyle && VALID_TEXT_STYLES.includes(patch.contentTextStyle)) {
      currentMotion.contentTextStyle = patch.contentTextStyle
    }
    if (patch.numberTextStyle && VALID_TEXT_STYLES.includes(patch.numberTextStyle)) {
      currentMotion.numberTextStyle = patch.numberTextStyle
    }
    // Backwards-compatible legacy textStyle setter updates localeTextStyle (or global if locked)
    if (patch.textStyle && VALID_TEXT_STYLES.includes(patch.textStyle)) {
      currentMotion.textStyle = patch.textStyle
      if (currentMotion.globalTextStyle !== 'custom') {
        currentMotion.globalTextStyle = patch.textStyle
      } else {
        currentMotion.localeTextStyle = patch.textStyle
      }
    }
    if (patch.textDuration !== undefined) {
      currentMotion.textDuration = clamp(patch.textDuration, 120, 960, currentMotion.textDuration)
      touchedDuration = true
    }
    if (typeof patch.textApplyToLocale === 'boolean') currentMotion.textApplyToLocale = patch.textApplyToLocale
    if (typeof patch.textApplyToContent === 'boolean') currentMotion.textApplyToContent = patch.textApplyToContent
    if (typeof patch.textApplyToNumber === 'boolean') currentMotion.textApplyToNumber = patch.textApplyToNumber

    if (patch.layoutStyle && VALID_LAYOUT_STYLES.includes(patch.layoutStyle)) {
      currentMotion.layoutStyle = patch.layoutStyle
      currentMotion.layoutEnabled = patch.layoutStyle !== 'none'
    } else if (typeof patch.layoutEnabled === 'boolean') {
      currentMotion.layoutEnabled = patch.layoutEnabled
      if (!patch.layoutEnabled) currentMotion.layoutStyle = 'none'
      else if (currentMotion.layoutStyle === 'none') currentMotion.layoutStyle = 'smooth'
    }
    if (patch.layoutDuration !== undefined) {
      currentMotion.layoutDuration = clamp(patch.layoutDuration, 110, 640, currentMotion.layoutDuration)
      touchedDuration = true
    }

    if (patch.pageStyle && VALID_PAGE_STYLES.includes(patch.pageStyle)) currentMotion.pageStyle = patch.pageStyle
    if (patch.pageDuration !== undefined) {
      currentMotion.pageDuration = clamp(patch.pageDuration, 110, 640, currentMotion.pageDuration)
      touchedDuration = true
    }

    if (patch.iconStyle && VALID_ICON_STYLES.includes(patch.iconStyle)) currentMotion.iconStyle = patch.iconStyle
    if (patch.iconDuration !== undefined) {
      currentMotion.iconDuration = clamp(patch.iconDuration, 90, 480, currentMotion.iconDuration)
      touchedDuration = true
    }

    if (patch.themeStyle && VALID_THEME_STYLES.includes(patch.themeStyle)) currentMotion.themeStyle = patch.themeStyle
    if (patch.themeDuration !== undefined) {
      currentMotion.themeDuration = clamp(patch.themeDuration, 160, 960, currentMotion.themeDuration)
      touchedDuration = true
    }

    if (patch.uiStyle && VALID_UI_STYLES.includes(patch.uiStyle)) currentMotion.uiStyle = patch.uiStyle
    if (patch.uiDuration !== undefined) {
      currentMotion.uiDuration = clamp(patch.uiDuration, 100, 560, currentMotion.uiDuration)
      touchedDuration = true
    }

    if (touchedDuration && !patch.pace) {
      currentMotion.pace = 'custom'
    }
  }

  function reset() {
    resetMotionSettings()
  }

  return {
    settings: currentMotion,
    applyPace,
    update,
    reset,
    defaults: DEFAULT_MOTION_SETTINGS,
  }
})
