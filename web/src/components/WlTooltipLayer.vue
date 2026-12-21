<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref } from 'vue'

interface TooltipState {
  text: string
  left: number
  top: number
  placement: 'top' | 'bottom' | 'right'
  mono: boolean
}

const tooltip = ref<TooltipState | null>(null)
const boxRef = ref<HTMLElement | null>(null)
let activeTarget: HTMLElement | null = null
let showTimer: number | undefined
let hideTimer: number | undefined
let lastHiddenAt = 0

function clearTimers() {
  if (showTimer !== undefined) {
    window.clearTimeout(showTimer)
    showTimer = undefined
  }
  if (hideTimer !== undefined) {
    window.clearTimeout(hideTimer)
    hideTimer = undefined
  }
}

function restoreNativeTitle(el: HTMLElement | null) {
  if (!el) return
  const saved = el.getAttribute('data-wl-native-title')
  if (saved !== null) {
    el.setAttribute('title', saved)
    el.removeAttribute('data-wl-native-title')
  }
}

function isHorizontallyTruncated(el: HTMLElement): boolean {
  if (el.clientWidth <= 0) return false
  if (el.scrollWidth <= el.clientWidth + 1) return false
  const style = window.getComputedStyle(el)
  return (
    style.textOverflow === 'ellipsis' ||
    style.overflowX === 'hidden' ||
    style.overflow === 'hidden'
  )
}

function findTooltipSource(start: EventTarget | null): {
  el: HTMLElement
  text: string
  placement: 'top' | 'bottom' | 'right'
  instant: boolean
  mono: boolean
} | null {
  let node = start instanceof Element ? (start as HTMLElement) : null
  if (!node || node.closest('.wl-tooltip-float, .wl-sidebar-tooltip')) return null

  // 1) Walk up for explicit data-wl-tooltip or stray native title
  let cur: HTMLElement | null = node
  let depth = 0
  while (cur && depth < 6) {
    const explicit = cur.getAttribute('data-wl-tooltip')
    if (explicit && explicit.trim()) {
      const onlyTruncated = cur.getAttribute('data-wl-tooltip-truncated') === 'true'
      if (!onlyTruncated || isHorizontallyTruncated(cur)) {
        const rawPlacement = cur.getAttribute('data-wl-tooltip-placement')
        const placement = rawPlacement === 'right' || rawPlacement === 'bottom' ? rawPlacement : 'top'
        const instant = cur.getAttribute('data-wl-tooltip-instant') === 'true'
        const mono = cur.classList.contains('wl-mono') || cur.getAttribute('data-wl-tooltip-mono') === 'true'
        return { el: cur, text: explicit.trim(), placement, instant, mono }
      }
    }

    const nativeTitle = cur.getAttribute('title')
    if (nativeTitle && nativeTitle.trim()) {
      cur.setAttribute('data-wl-native-title', nativeTitle)
      cur.removeAttribute('title')
      const mono = cur.classList.contains('wl-mono')
      return { el: cur, text: nativeTitle.trim(), placement: 'top', instant: false, mono }
    }

    cur = cur.parentElement
    depth++
  }

  // 2) Auto-detect ellipsis-truncated text elements (e.g. "..." labels, table cells, file names)
  cur = node
  depth = 0
  while (cur && depth < 5) {
    if (
      cur.tagName !== 'BODY' &&
      cur.tagName !== 'HTML' &&
      cur.tagName !== 'INPUT' &&
      cur.tagName !== 'TEXTAREA' &&
      isHorizontallyTruncated(cur)
    ) {
      const fullText = (cur.textContent || '').replace(/\s+/g, ' ').trim()
      if (fullText.length > 1) {
        const mono = cur.classList.contains('wl-mono')
        return { el: cur, text: fullText, placement: 'top', instant: false, mono }
      }
    }
    cur = cur.parentElement
    depth++
  }

  return null
}

function positionTooltip(el: HTMLElement, text: string, preferred: 'top' | 'bottom' | 'right', mono: boolean) {
  const rect = el.getBoundingClientRect()
  const vw = window.innerWidth || 1280
  const vh = window.innerHeight || 720
  const gap = 10
  const pad = 12

  // Initial placement estimate, refined after box renders
  let placement = preferred
  let left = rect.left + rect.width / 2
  let top = preferred === 'bottom' ? rect.bottom + gap : preferred === 'right' ? rect.top + rect.height / 2 : rect.top - gap

  if (preferred === 'right') {
    left = rect.right + gap
  }

  tooltip.value = { text, left, top, placement, mono }

  void nextTick(() => {
    const box = boxRef.value
    if (!box || !tooltip.value) return
    const bw = box.offsetWidth || 160
    const bh = box.offsetHeight || 32

    if (preferred === 'right') {
      let x = rect.right + gap
      let y = rect.top + rect.height / 2 - bh / 2
      if (x + bw > vw - pad) {
        placement = 'top'
        x = Math.min(Math.max(pad, rect.left + rect.width / 2 - bw / 2), Math.max(pad, vw - bw - pad))
        y = Math.max(pad, rect.top - bh - gap)
      } else {
        y = Math.min(Math.max(pad, y), Math.max(pad, vh - bh - pad))
      }
      tooltip.value = { text, left: Math.round(x), top: Math.round(y), placement, mono }
      return
    }

    let finalPlacement: 'top' | 'bottom' = preferred === 'bottom' ? 'bottom' : 'top'
    let y = finalPlacement === 'top' ? rect.top - bh - gap : rect.bottom + gap
    if (finalPlacement === 'top' && y < pad) {
      finalPlacement = 'bottom'
      y = rect.bottom + gap
    } else if (finalPlacement === 'bottom' && y + bh > vh - pad) {
      finalPlacement = 'top'
      y = Math.max(pad, rect.top - bh - gap)
    }

    const x = Math.min(Math.max(pad, rect.left + rect.width / 2 - bw / 2), Math.max(pad, vw - bw - pad))
    tooltip.value = { text, left: Math.round(x), top: Math.round(y), placement: finalPlacement, mono }
  })
}

function hideNow() {
  clearTimers()
  if (tooltip.value) lastHiddenAt = Date.now()
  tooltip.value = null
  restoreNativeTitle(activeTarget)
  activeTarget = null
}

function scheduleShow(target: EventTarget | null, fromFocus = false) {
  const source = findTooltipSource(target)
  if (!source) {
    if (activeTarget && (!target || !(target instanceof Node) || !activeTarget.contains(target))) {
      hideNow()
    }
    return
  }
  if (activeTarget === source.el && tooltip.value?.text === source.text) return

  clearTimers()
  if (activeTarget && activeTarget !== source.el) {
    restoreNativeTitle(activeTarget)
  }
  activeTarget = source.el

  const warm = Boolean(tooltip.value) || Date.now() - lastHiddenAt < 180
  const delay = fromFocus || source.instant ? 80 : warm ? 70 : 280
  showTimer = window.setTimeout(() => {
    if (activeTarget !== source.el || !source.el.isConnected) return
    positionTooltip(source.el, source.text, source.placement, source.mono)
  }, delay)
}

function onPointerOver(event: PointerEvent) {
  if (event.pointerType === 'touch') return
  scheduleShow(event.target, false)
}

function onPointerOut(event: PointerEvent) {
  if (!activeTarget) return
  const related = event.relatedTarget as Node | null
  if (related && activeTarget.contains(related)) return
  clearTimers()
  hideTimer = window.setTimeout(() => hideNow(), 60)
}

function onFocusIn(event: FocusEvent) {
  const target = event.target as HTMLElement | null
  if (!target || !target.matches?.(':focus-visible')) return
  scheduleShow(target, true)
}

function onFocusOut() {
  hideNow()
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') hideNow()
}

onMounted(() => {
  document.addEventListener('pointerover', onPointerOver, true)
  document.addEventListener('pointerout', onPointerOut, true)
  document.addEventListener('pointerdown', hideNow, true)
  document.addEventListener('focusin', onFocusIn, true)
  document.addEventListener('focusout', onFocusOut, true)
  document.addEventListener('keydown', onKeydown, true)
  window.addEventListener('scroll', hideNow, true)
  window.addEventListener('resize', hideNow)
})

onBeforeUnmount(() => {
  hideNow()
  document.removeEventListener('pointerover', onPointerOver, true)
  document.removeEventListener('pointerout', onPointerOut, true)
  document.removeEventListener('pointerdown', hideNow, true)
  document.removeEventListener('focusin', onFocusIn, true)
  document.removeEventListener('focusout', onFocusOut, true)
  document.removeEventListener('keydown', onKeydown, true)
  window.removeEventListener('scroll', hideNow, true)
  window.removeEventListener('resize', hideNow)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="wl-tooltip">
      <div
        v-if="tooltip"
        ref="boxRef"
        class="wl-tooltip-float wl-glass-strong"
        :class="[`is-${tooltip.placement}`, { 'is-mono': tooltip.mono }]"
        :style="{ left: `${tooltip.left}px`, top: `${tooltip.top}px` }"
        role="tooltip"
      >
        {{ tooltip.text }}
      </div>
    </Transition>
  </Teleport>
</template>
