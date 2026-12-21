<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { getMotionSettings } from '../../stores/motion'
import {
  animateLayoutFlip,
  captureLayoutSnapshot,
  playTextTransitionBatch,
  prefersReducedMotion,
} from '../../utils/motionEffects'

const props = withDefaults(defineProps<{
  text: string
  tag?: string
  flipContainer?: HTMLElement | null
  disabled?: boolean
}>(), { tag: 'span', disabled: false })

const rootRef = ref<HTMLElement | null>(null)
const displayText = ref(props.text)
let cancelActive: (() => void) | null = null
let cleanupTimer: number | undefined
let revision = 0

function clearActive() {
  if (cleanupTimer !== undefined && typeof window !== 'undefined') {
    window.clearTimeout(cleanupTimer)
    cleanupTimer = undefined
  }
  cancelActive?.()
  cancelActive = null
}

watch(() => props.text, async (nextText, prevText) => {
  if (nextText === prevText) return
  const currentRev = ++revision
  clearActive()

  const el = rootRef.value
  const motion = getMotionSettings()
  const localeBusy = typeof document !== 'undefined' && document.documentElement.dataset.localeTransitioning === 'true'
  const shouldAnimate = !props.disabled
    && !localeBusy
    && motion.textApplyToContent
    && motion.textStyle !== 'none'
    && !prefersReducedMotion()
    && Boolean(el)
    && typeof HTMLElement !== 'undefined'
    && typeof HTMLElement.prototype.animate === 'function'

  if (!shouldAnimate || !el) {
    displayText.value = nextText
    return
  }

  const oldRect = el.getBoundingClientRect()
  const computed = window.getComputedStyle(el)
  const flipScope = props.flipContainer || el.parentElement
  const layoutBefore = motion.layoutEnabled && flipScope ? captureLayoutSnapshot(flipScope) : new Map<HTMLElement, DOMRect>()

  displayText.value = nextText
  await nextTick()
  if (currentRev !== revision || !el.isConnected) return

  const newRect = el.getBoundingClientRect()

  const flipAnims = motion.layoutEnabled && layoutBefore.size
    ? animateLayoutFlip(layoutBefore, motion.layoutDuration, { root: flipScope })
    : []

  const runner = playTextTransitionBatch(
    [{
      el,
      oldText: prevText,
      newText: nextText,
      oldRect,
      newRect,
      style: computed,
      delay: 0,
      hasBox: false,
    }],
    motion.textStyle,
    motion.textDuration,
    { fixed: true },
  )

  cancelActive = () => {
    runner.cancel()
    for (const anim of flipAnims) {
      try { anim.cancel() } catch { /* ignore */ }
    }
  }

  const maxEnd = Math.max(runner.maxEnd, flipAnims.length ? motion.layoutDuration : 0)
  cleanupTimer = window.setTimeout(() => {
    if (currentRev === revision) clearActive()
  }, maxEnd + 80)
})

onBeforeUnmount(() => {
  clearActive()
})
</script>

<template>
  <component :is="tag" ref="rootRef" class="wl-text-transition">{{ displayText }}</component>
</template>
