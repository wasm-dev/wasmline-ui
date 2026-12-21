import { nextTick, onScopeDispose, watch, type Ref } from 'vue'

const modalStack: symbol[] = []
const modalPanels = new Map<symbol, Ref<HTMLElement | null>>()
let scrollLocks = 0
let previousOverflow = ''

function lockScroll() {
  if (scrollLocks++ === 0) {
    previousOverflow = document.body.style.overflow
    document.body.style.overflow = 'hidden'
  }
  let released = false
  return () => {
    if (released) return
    released = true
    if (--scrollLocks === 0) document.body.style.overflow = previousOverflow
  }
}

export function useModalFocus(open: Ref<boolean>, panel: Ref<HTMLElement | null>, onEscape: () => void) {
  const id = Symbol('modal')
  let previous: HTMLElement | null = null
  let unlock: (() => void) | undefined
  let revision = 0

  function focusables(): HTMLElement[] {
    if (!panel.value) return []
    return Array.from(panel.value.querySelectorAll<HTMLElement>(
      'button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    )).filter((element) => !element.closest('[hidden], [inert], [aria-hidden="true"]') &&
      getComputedStyle(element).display !== 'none' && getComputedStyle(element).visibility !== 'hidden')
  }
  function keydown(event: KeyboardEvent) {
    if (!open.value || modalStack.at(-1) !== id) return
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      onEscape()
    } else if (event.key === 'Tab') {
      const items = focusables()
      const first = items[0]
      const last = items.at(-1)
      const current = document.activeElement
      if (!first || !last) { event.preventDefault(); panel.value?.focus(); return }
      if (event.shiftKey && (current === first || !panel.value?.contains(current))) { event.preventDefault(); last.focus() }
      else if (!event.shiftKey && (current === last || !panel.value?.contains(current))) { event.preventDefault(); first.focus() }
    }
  }
  function cleanup() {
    revision++
    document.removeEventListener('keydown', keydown)
    const index = modalStack.indexOf(id)
    if (index >= 0) modalStack.splice(index, 1)
    modalPanels.delete(id)
    unlock?.()
    unlock = undefined
  }

  watch(open, async (value) => {
    cleanup()
    const current = revision
    if (value) {
      previous = document.activeElement instanceof HTMLElement ? document.activeElement : null
      unlock = lockScroll()
      modalStack.push(id)
      modalPanels.set(id, panel)
      document.addEventListener('keydown', keydown)
      await nextTick()
      if (current === revision && open.value) (focusables()[0] || panel.value)?.focus()
    } else if (previous) {
      const target = previous
      previous = null
      await nextTick()
      if (current !== revision) return
      const top = modalStack.at(-1)
      const topPanel = top ? modalPanels.get(top)?.value : undefined
      if (target.isConnected && !target.closest('[inert]') && (!topPanel || topPanel.contains(target))) target.focus()
      else if (topPanel && !topPanel.contains(document.activeElement)) topPanel.focus()
    }
  }, { immediate: true })
  onScopeDispose(cleanup)
}
