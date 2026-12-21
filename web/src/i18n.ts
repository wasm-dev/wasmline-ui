import { nextTick, ref } from 'vue'
import { getMotionSettings, resolveTextMotionStyle } from './stores/motion'
import {
  animateLayoutFlip,
  captureLayoutSnapshot,
  hasVisibleBox,
  playTextTransitionBatch,
  prefersReducedMotion,
  type TextTransitionItem,
} from './utils/motionEffects'
import { readStored, STORAGE_KEYS, writeStored } from './utils/storage'

export type Locale = 'zh' | 'en'

interface TextSnapshot {
  node: Text
  parent: HTMLElement
  oldText: string
  oldParentText: string
  rect: DOMRect
  style: CSSStyleDeclaration
}

export function detectSystemLocale(languages?: readonly string[]): Locale {
  const candidates: string[] = []
  if (Array.isArray(languages)) {
    candidates.push(...languages)
  } else if (typeof navigator !== 'undefined') {
    if (Array.isArray(navigator.languages)) candidates.push(...navigator.languages)
    if (navigator.language) candidates.push(navigator.language)
  }
  const normalized = candidates.map((item) => String(item || '').trim().toLowerCase()).filter(Boolean)
  if (normalized.length) {
    return normalized[0].startsWith('zh') ? 'zh' : 'en'
  }
  try {
    const resolved = Intl.DateTimeFormat().resolvedOptions().locale
    if (resolved) return resolved.toLowerCase().startsWith('zh') ? 'zh' : 'en'
  } catch { /* ignore */ }
  return 'zh'
}

function detectInitialLocale(): Locale {
  const stored = readStored(STORAGE_KEYS.locale)
  if (stored === 'zh' || stored === 'en') return stored
  return detectSystemLocale()
}

export const locale = ref<Locale>(detectInitialLocale())
let localeTransitionRevision = 0
let activeCancelBatch: (() => void) | null = null
let activeFlipAnimations: Animation[] = []
let cleanupTimer: number | undefined

// Inline dictionary helper: callers pass the Chinese and English copy together,
// so both languages stay next to the markup that renders them.
export function t(zh: string, en: string): string {
  return locale.value === 'en' ? en : zh
}

export function syncDocumentLang() {
  if (typeof document !== 'undefined') document.documentElement.lang = locale.value === 'en' ? 'en' : 'zh-CN'
}

function commitLocale(next: Locale) {
  locale.value = next
  writeStored(STORAGE_KEYS.locale, next)
  syncDocumentLang()
}

function clearLocaleTransition() {
  if (cleanupTimer !== undefined && typeof window !== 'undefined') {
    window.clearTimeout(cleanupTimer)
    cleanupTimer = undefined
  }
  for (const animation of activeFlipAnimations) {
    try { animation.cancel() } catch { /* ignore finished animations */ }
  }
  activeFlipAnimations = []
  activeCancelBatch?.()
  activeCancelBatch = null
  if (typeof document !== 'undefined') delete document.documentElement.dataset.localeTransitioning
}

function isSkippedElement(el: HTMLElement): boolean {
  const tag = el.tagName
  if (tag === 'SCRIPT' || tag === 'STYLE' || tag === 'NOSCRIPT' || tag === 'TEXTAREA' || tag === 'TITLE') return true
  if (el.closest('svg, [hidden], .wl-locale-popover, .wl-palette-popover, .wl-sidebar-tooltip, .wl-tooltip-float, .wl-locale-ghost-layer')) return true
  return false
}

function snapshotVisibleTextNodes(): TextSnapshot[] {
  if (typeof document === 'undefined' || typeof window === 'undefined') return []
  const root = document.getElementById('app') || document.body
  if (!root || typeof document.createTreeWalker !== 'function' || typeof document.createRange !== 'function') return []

  const snapshots: TextSnapshot[] = []
  const range = document.createRange()
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  const vw = window.innerWidth || 0
  const vh = window.innerHeight || 0

  let current = walker.nextNode()
  while (current) {
    const node = current as Text
    const text = node.data
    const parent = node.parentElement
    if (text.trim() && parent && !isSkippedElement(parent)) {
      range.selectNodeContents(node)
      const rect = typeof range.getBoundingClientRect === 'function'
        ? range.getBoundingClientRect()
        : parent.getBoundingClientRect()
      if (rect.width >= 1 && rect.height >= 1 && rect.bottom >= 0 && rect.top <= vh && rect.right >= 0 && rect.left <= vw) {
        const style = window.getComputedStyle(parent)
        if (style.visibility !== 'hidden' && parseFloat(style.opacity || '1') > 0.05) {
          snapshots.push({
            node,
            parent,
            oldText: text,
            oldParentText: parent.textContent || '',
            rect,
            style,
          })
        }
      }
    }
    current = walker.nextNode()
  }
  return snapshots
}

function measureEntryRect(entry: TextSnapshot): DOMRect {
  if (entry.node.isConnected && typeof document.createRange === 'function') {
    const range = document.createRange()
    range.selectNodeContents(entry.node)
    if (typeof range.getBoundingClientRect === 'function') {
      const rect = range.getBoundingClientRect()
      if (rect.width >= 1 && rect.height >= 1) return rect
    }
  }
  return entry.parent.isConnected ? entry.parent.getBoundingClientRect() : entry.rect
}

async function animateLocaleTextTransition(next: Locale) {
  const revision = ++localeTransitionRevision
  clearLocaleTransition()
  const motion = getMotionSettings()
  const localeStyle = resolveTextMotionStyle('locale', motion)
  const runText = localeStyle !== 'none'
  const snapshots = runText ? snapshotVisibleTextNodes() : []
  const layoutBefore = motion.layoutEnabled && motion.layoutStyle !== 'none' ? captureLayoutSnapshot() : new Map<HTMLElement, DOMRect>()

  if (typeof document !== 'undefined') {
    document.documentElement.dataset.localeTransitioning = 'true'
  }

  commitLocale(next)
  await nextTick()
  if (revision !== localeTransitionRevision || typeof document === 'undefined' || typeof window === 'undefined') return

  // Measure target rects BEFORE starting FLIP transforms so particles and ghosts land at exact final positions.
  const textItems: TextTransitionItem[] = []
  if (runText && snapshots.length) {
    const changed = snapshots.filter((entry) => {
      if (entry.node.isConnected) return entry.node.data !== entry.oldText
      return entry.parent.isConnected && (entry.parent.textContent || '') !== entry.oldParentText
    })
    const limited = changed.slice(0, 120)
    for (const entry of limited) {
      const newText = entry.node.isConnected ? entry.node.data : (entry.parent.textContent || '')
      const newRect = measureEntryRect(entry)
      const delay = Math.round(Math.min(Math.max(0, entry.rect.top) * 0.05, 85))
      textItems.push({
        el: entry.parent,
        oldText: entry.oldText,
        newText,
        oldRect: entry.rect,
        newRect,
        style: entry.style,
        delay,
        hasBox: hasVisibleBox(entry.style),
      })
    }
  }

  let maxEnd = 0

  // 1) Smooth FLIP position + box-size transition for elements shifted by locale copy length/wrapping changes.
  if (motion.layoutEnabled && layoutBefore.size > 0) {
    const flipAnims = animateLayoutFlip(layoutBefore, motion.layoutDuration)
    if (flipAnims.length) {
      activeFlipAnimations = flipAnims
      maxEnd = Math.max(maxEnd, motion.layoutDuration)
    }
  }

  // 2) Per-text transition according to configured text motion style.
  if (textItems.length && runText) {
    const runner = playTextTransitionBatch(textItems, localeStyle, motion.textDuration, { fixed: true })
    activeCancelBatch = runner.cancel
    maxEnd = Math.max(maxEnd, runner.maxEnd)
  }

  if (!activeFlipAnimations.length && !activeCancelBatch) {
    delete document.documentElement.dataset.localeTransitioning
    return
  }

  cleanupTimer = window.setTimeout(() => {
    if (revision === localeTransitionRevision) clearLocaleTransition()
  }, maxEnd + 90)
}

export function setLocale(next: Locale, options?: { animate?: boolean }) {
  if (next !== 'zh' && next !== 'en') return
  if (next === locale.value) return
  const shouldAnimate = options?.animate ?? false
  const motion = getMotionSettings()
  const hasAnyAnimation = resolveTextMotionStyle('locale', motion) !== 'none' || (motion.layoutEnabled && motion.layoutStyle !== 'none')
  if (!shouldAnimate || !hasAnyAnimation || prefersReducedMotion() || typeof document === 'undefined' || typeof HTMLElement === 'undefined' || typeof HTMLElement.prototype.animate !== 'function') {
    clearLocaleTransition()
    commitLocale(next)
    return
  }
  void animateLocaleTextTransition(next)
}

export function toggleLocale(options?: { animate?: boolean }) {
  setLocale(locale.value === 'en' ? 'zh' : 'en', options)
}

syncDocumentLang()
