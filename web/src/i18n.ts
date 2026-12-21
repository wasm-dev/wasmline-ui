import { nextTick, ref } from 'vue'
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

export const locale = ref<Locale>(readStored(STORAGE_KEYS.locale) === 'en' ? 'en' : 'zh')
let localeTransitionRevision = 0
let activeGhostLayer: HTMLDivElement | null = null
let activeAnimations: Animation[] = []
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
  for (const animation of activeAnimations) {
    try { animation.cancel() } catch { /* ignore finished animations */ }
  }
  activeAnimations = []
  activeGhostLayer?.remove()
  activeGhostLayer = null
  if (typeof document !== 'undefined') delete document.documentElement.dataset.localeTransitioning
}

function hasVisibleBox(style: CSSStyleDeclaration): boolean {
  const bg = style.backgroundColor
  if (bg && bg !== 'transparent' && bg !== 'rgba(0, 0, 0, 0)') return true
  const borders = [style.borderTopWidth, style.borderRightWidth, style.borderBottomWidth, style.borderLeftWidth]
  if (borders.some((width) => parseFloat(width) > 0)) return true
  if (style.boxShadow && style.boxShadow !== 'none') return true
  return false
}

function isSkippedElement(el: HTMLElement): boolean {
  const tag = el.tagName
  if (tag === 'SCRIPT' || tag === 'STYLE' || tag === 'NOSCRIPT' || tag === 'TEXTAREA' || tag === 'TITLE') return true
  if (el.closest('svg, [hidden], .wl-locale-popover, .wl-palette-popover, .wl-sidebar-tooltip, .wl-locale-ghost-layer')) return true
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

function createGhostSpan(entry: TextSnapshot): HTMLSpanElement {
  const ghost = document.createElement('span')
  ghost.className = 'wl-locale-ghost'
  ghost.textContent = entry.oldText
  const s = ghost.style
  s.left = `${entry.rect.left}px`
  s.top = `${entry.rect.top}px`
  s.width = `${Math.ceil(entry.rect.width) + 2}px`
  s.height = `${Math.ceil(entry.rect.height) + 2}px`
  s.fontFamily = entry.style.fontFamily
  s.fontSize = entry.style.fontSize
  s.fontWeight = entry.style.fontWeight
  s.fontStyle = entry.style.fontStyle
  s.lineHeight = entry.style.lineHeight
  s.letterSpacing = entry.style.letterSpacing
  s.color = entry.style.color
  s.textTransform = entry.style.textTransform
  s.textAlign = entry.style.textAlign
  s.whiteSpace = entry.style.whiteSpace
  s.direction = entry.style.direction
  return ghost
}

async function animateLocaleTextTransition(next: Locale) {
  const revision = ++localeTransitionRevision
  clearLocaleTransition()
  const snapshots = snapshotVisibleTextNodes()
  commitLocale(next)
  await nextTick()
  if (revision !== localeTransitionRevision || typeof document === 'undefined' || typeof window === 'undefined') return

  const changed = snapshots.filter((entry) => {
    if (entry.node.isConnected) return entry.node.data !== entry.oldText
    return entry.parent.isConnected && (entry.parent.textContent || '') !== entry.oldParentText
  })
  if (!changed.length) return

  const layer = document.createElement('div')
  layer.className = 'wl-locale-ghost-layer'
  layer.setAttribute('aria-hidden', 'true')
  document.body.appendChild(layer)
  activeGhostLayer = layer
  document.documentElement.dataset.localeTransitioning = 'true'

  const animatedParents = new Set<HTMLElement>()
  const animations: Animation[] = []
  let maxEnd = 0

  for (const entry of changed.slice(0, 120)) {
    const delay = Math.round(Math.min(Math.max(0, entry.rect.top) * 0.055, 85))
    const ghost = createGhostSpan(entry)
    layer.appendChild(ghost)

    if (typeof ghost.animate === 'function') {
      const erase = ghost.animate(
        [
          { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
          { opacity: 0.35, clipPath: 'inset(-2px 0% -2px 58%)', filter: 'blur(1.2px)', transform: 'translateX(3px)', offset: 0.6 },
          { opacity: 0, clipPath: 'inset(-2px 0% -2px 100%)', filter: 'blur(2.4px)', transform: 'translateX(6px)' },
        ],
        { duration: 240, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
      )
      animations.push(erase)
    }

    if (entry.parent.isConnected && !animatedParents.has(entry.parent) && typeof entry.parent.animate === 'function') {
      animatedParents.add(entry.parent)
      const revealDelay = delay + 35
      const revealDuration = hasVisibleBox(entry.style) ? 280 : 340
      const keyframes = hasVisibleBox(entry.style)
        ? [
            { opacity: 0.25, filter: 'blur(1.5px)' },
            { opacity: 1, filter: 'blur(0px)' },
          ]
        : [
            { opacity: 0, clipPath: 'inset(-2px 100% -2px 0%)', filter: 'blur(2.4px)', transform: 'translateX(-5px)' },
            { opacity: 0.88, clipPath: 'inset(-2px 22% -2px 0%)', filter: 'blur(0.6px)', transform: 'translateX(-1px)', offset: 0.65 },
            { opacity: 1, clipPath: 'inset(-2px 0% -2px 0%)', filter: 'blur(0px)', transform: 'translateX(0px)' },
          ]
      const reveal = entry.parent.animate(keyframes, {
        duration: revealDuration,
        delay: revealDelay,
        easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
        fill: 'backwards',
      })
      animations.push(reveal)
      maxEnd = Math.max(maxEnd, revealDelay + revealDuration)
    } else {
      maxEnd = Math.max(maxEnd, delay + 240)
    }
  }

  activeAnimations = animations
  cleanupTimer = window.setTimeout(() => {
    if (revision === localeTransitionRevision) clearLocaleTransition()
  }, maxEnd + 60)
}

export function setLocale(next: Locale, options?: { animate?: boolean }) {
  if (next !== 'zh' && next !== 'en') return
  if (next === locale.value) return
  const shouldAnimate = options?.animate ?? false
  const reduced = typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  if (!shouldAnimate || reduced || typeof document === 'undefined' || typeof HTMLElement === 'undefined' || typeof HTMLElement.prototype.animate !== 'function') {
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
