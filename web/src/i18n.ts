import { nextTick, ref } from 'vue'
import { getMotionSettings } from './stores/motion'
import { animateLayoutFlip, captureLayoutSnapshot, playDotMatrixParticles, type ParticleRegion } from './utils/motionEffects'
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
let activeCancelParticles: (() => void) | null = null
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
  activeCancelParticles?.()
  activeCancelParticles = null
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
  const snapshots = motion.textStyle !== 'none' ? snapshotVisibleTextNodes() : []
  const layoutBefore = motion.layoutEnabled ? captureLayoutSnapshot() : new Map<HTMLElement, DOMRect>()

  commitLocale(next)
  await nextTick()
  if (revision !== localeTransitionRevision || typeof document === 'undefined' || typeof window === 'undefined') return

  const animations: Animation[] = []
  let maxEnd = 0

  // 1) Smooth FLIP layout transition for elements whose position changed due to locale copy width/height
  if (motion.layoutEnabled && layoutBefore.size > 0) {
    const flipAnims = animateLayoutFlip(layoutBefore, motion.layoutDuration)
    if (flipAnims.length) {
      animations.push(...flipAnims)
      maxEnd = Math.max(maxEnd, motion.layoutDuration)
    }
  }

  // 2) Per-text transition according to configured text motion style
  const changed = snapshots.filter((entry) => {
    if (entry.node.isConnected) return entry.node.data !== entry.oldText
    return entry.parent.isConnected && (entry.parent.textContent || '') !== entry.oldParentText
  })

  if (changed.length && motion.textStyle !== 'none') {
    const textDuration = motion.textDuration
    const items = changed.slice(0, 120)
    const animatedParents = new Set<HTMLElement>()
    document.documentElement.dataset.localeTransitioning = 'true'

    if (motion.textStyle === 'wipe') {
      const layer = document.createElement('div')
      layer.className = 'wl-locale-ghost-layer'
      layer.setAttribute('aria-hidden', 'true')
      document.body.appendChild(layer)
      activeGhostLayer = layer

      const eraseDur = Math.max(120, Math.round(textDuration * 0.72))
      const boxRevealDur = Math.max(140, Math.round(textDuration * 0.85))
      const revealDelayOffset = Math.round(textDuration * 0.11)

      for (const entry of items) {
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
            { duration: eraseDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
          )
          animations.push(erase)
        }

        if (entry.parent.isConnected && !animatedParents.has(entry.parent) && typeof entry.parent.animate === 'function') {
          animatedParents.add(entry.parent)
          const revealDelay = delay + revealDelayOffset
          const revealDuration = hasVisibleBox(entry.style) ? boxRevealDur : textDuration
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
          maxEnd = Math.max(maxEnd, delay + eraseDur)
        }
      }
    } else if (motion.textStyle === 'dot-matrix') {
      const layer = document.createElement('div')
      layer.className = 'wl-locale-ghost-layer'
      layer.setAttribute('aria-hidden', 'true')
      document.body.appendChild(layer)
      activeGhostLayer = layer

      const particleRegions: ParticleRegion[] = []
      const dissolveDur = Math.max(120, Math.round(textDuration * 0.52))
      const coalesceDur = Math.max(150, Math.round(textDuration * 0.72))
      const coalesceDelayOffset = Math.round(textDuration * 0.26)

      for (const entry of items) {
        const delay = Math.round(Math.min(Math.max(0, entry.rect.top) * 0.05, 80))
        const newRect = measureEntryRect(entry)
        particleRegions.push({
          oldRect: entry.rect,
          newRect,
          color: entry.style.color,
          delay,
        })

        const ghost = createGhostSpan(entry)
        layer.appendChild(ghost)
        if (typeof ghost.animate === 'function') {
          animations.push(ghost.animate(
            [
              { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' },
              { opacity: 0.42, filter: 'blur(3px)', transform: 'scale(1.015)', offset: 0.48 },
              { opacity: 0, filter: 'blur(6px)', transform: 'scale(1.02)' },
            ],
            { duration: dissolveDur, delay, easing: 'cubic-bezier(0.4, 0, 0.2, 1)', fill: 'forwards' },
          ))
        }

        if (entry.parent.isConnected && !animatedParents.has(entry.parent) && typeof entry.parent.animate === 'function') {
          animatedParents.add(entry.parent)
          const revealDelay = delay + coalesceDelayOffset
          const reveal = entry.parent.animate(
            [
              { opacity: 0, filter: 'blur(5.2px)', transform: 'scale(0.986)' },
              { opacity: 0.72, filter: 'blur(1.6px)', transform: 'scale(0.996)', offset: 0.62 },
              { opacity: 1, filter: 'blur(0px)', transform: 'scale(1)' },
            ],
            {
              duration: coalesceDur,
              delay: revealDelay,
              easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
              fill: 'backwards',
            },
          )
          animations.push(reveal)
          maxEnd = Math.max(maxEnd, revealDelay + coalesceDur)
        } else {
          maxEnd = Math.max(maxEnd, delay + textDuration)
        }
      }

      const runner = playDotMatrixParticles(particleRegions, textDuration, { fixed: true })
      activeCancelParticles = runner.cancel
      maxEnd = Math.max(maxEnd, textDuration + 90)
    } else if (motion.textStyle === 'fade') {
      for (const entry of items) {
        if (entry.parent.isConnected && !animatedParents.has(entry.parent) && typeof entry.parent.animate === 'function') {
          animatedParents.add(entry.parent)
          const delay = Math.round(Math.min(Math.max(0, entry.rect.top) * 0.04, 60))
          const reveal = entry.parent.animate(
            [
              { opacity: 0, filter: 'blur(1.6px)', transform: 'translateY(3px)' },
              { opacity: 1, filter: 'blur(0px)', transform: 'translateY(0px)' },
            ],
            {
              duration: textDuration,
              delay,
              easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
              fill: 'backwards',
            },
          )
          animations.push(reveal)
          maxEnd = Math.max(maxEnd, delay + textDuration)
        }
      }
    }
  }

  if (!animations.length && !activeCancelParticles && !activeGhostLayer) return

  activeAnimations = animations
  cleanupTimer = window.setTimeout(() => {
    if (revision === localeTransitionRevision) clearLocaleTransition()
  }, maxEnd + 80)
}

export function setLocale(next: Locale, options?: { animate?: boolean }) {
  if (next !== 'zh' && next !== 'en') return
  if (next === locale.value) return
  const shouldAnimate = options?.animate ?? false
  const motion = getMotionSettings()
  const hasAnyAnimation = motion.textStyle !== 'none' || motion.layoutEnabled
  const reduced = typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  if (!shouldAnimate || !hasAnyAnimation || reduced || typeof document === 'undefined' || typeof HTMLElement === 'undefined' || typeof HTMLElement.prototype.animate !== 'function') {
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
