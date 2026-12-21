import { nextTick, ref } from 'vue'
import { readStored, STORAGE_KEYS, writeStored } from './utils/storage'

export type Locale = 'zh' | 'en'

interface TransitionDocument {
  startViewTransition?: (update: () => void | Promise<void>) => { finished: Promise<void> }
}

export const locale = ref<Locale>(readStored(STORAGE_KEYS.locale) === 'en' ? 'en' : 'zh')
let localeTransitionRevision = 0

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

export function setLocale(next: Locale, options?: { animate?: boolean }) {
  if (next !== 'zh' && next !== 'en') return
  if (next === locale.value) return
  const shouldAnimate = options?.animate ?? false
  const reduced = typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches
  if (!shouldAnimate || reduced || typeof document === 'undefined') {
    commitLocale(next)
    return
  }

  const root = document.documentElement
  const current = ++localeTransitionRevision
  const doc = document as TransitionDocument
  const direction = next === 'en' ? 'locale-ltr' : 'locale-rtl'

  if (doc.startViewTransition) {
    root.dataset.vt = direction
    function cleanup() {
      if (current !== localeTransitionRevision) return
      delete root.dataset.vt
    }
    try {
      doc.startViewTransition(async () => {
        if (current !== localeTransitionRevision) return
        commitLocale(next)
        await nextTick()
      }).finished.catch(() => {}).finally(cleanup)
      return
    } catch {
      cleanup()
    }
  }

  // Fallback wipe transition when View Transition API is unavailable.
  root.classList.remove('wl-locale-wipe-ltr', 'wl-locale-wipe-rtl')
  commitLocale(next)
  void root.offsetWidth
  const cls = next === 'en' ? 'wl-locale-wipe-ltr' : 'wl-locale-wipe-rtl'
  root.classList.add(cls)
  window.setTimeout(() => {
    if (current === localeTransitionRevision) root.classList.remove(cls)
  }, 420)
}

export function toggleLocale(options?: { animate?: boolean }) {
  setLocale(locale.value === 'en' ? 'zh' : 'en', options)
}

syncDocumentLang()
