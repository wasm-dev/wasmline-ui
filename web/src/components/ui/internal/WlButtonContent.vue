<script setup lang="ts">
import { Comment, computed, Fragment, onBeforeUnmount, onBeforeUpdate, onMounted, onUpdated, ref, Text, useSlots, type VNode } from 'vue'
import WlIcon from '../WlIcon.vue'
import { prefersReducedMotion } from '../../../utils/motionEffects'

defineProps<{ loading: boolean; icon?: string; iconRight?: string; iconSize: number }>()

const slots = useSlots()
function hasVisibleVNodes(nodes: VNode[] | undefined): boolean {
  if (!nodes || !nodes.length) return false
  for (const node of nodes) {
    if (node.type === Comment) continue
    if (node.type === Text) {
      if (String(node.children || '').trim().length > 0) return true
      continue
    }
    if (node.type === Fragment) {
      if (Array.isArray(node.children) && hasVisibleVNodes(node.children as VNode[])) return true
      continue
    }
    return true
  }
  return false
}
const hasLabel = computed(() => hasVisibleVNodes(slots.default?.()))
const labelRef = ref<HTMLSpanElement | null>(null)
let prevLabelText = ''
let prevBtnWidth = 0
let activeLabelAnim: Animation | null = null
let activeWidthAnim: Animation | null = null

function readLabelText(): string {
  return (labelRef.value?.textContent || '').trim()
}

onMounted(() => {
  prevLabelText = readLabelText()
})

onBeforeUpdate(() => {
  prevLabelText = readLabelText()
  const btn = labelRef.value?.closest('.wl-btn') as HTMLElement | null
  prevBtnWidth = btn ? (btn.offsetWidth || btn.getBoundingClientRect().width) : 0
})

onUpdated(() => {
  const el = labelRef.value
  if (!el) return
  const nextText = readLabelText()
  const textChanged = Boolean(nextText && nextText !== prevLabelText)
  const localeBusy = typeof document !== 'undefined' && document.documentElement.dataset.localeTransitioning === 'true'
  if (localeBusy || prefersReducedMotion() || typeof el.animate !== 'function') {
    if (textChanged) prevLabelText = nextText
    return
  }

  if (textChanged) {
    prevLabelText = nextText
    try { activeLabelAnim?.cancel() } catch { /* ignore */ }
    activeLabelAnim = el.animate(
      [
        { opacity: 0.32, transform: 'translateY(3px)' },
        { opacity: 1, transform: 'translateY(0px)' },
      ],
      { duration: 210, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
    )
  }

  const btn = el.closest('.wl-btn') as HTMLElement | null
  if (btn && prevBtnWidth > 0 && typeof btn.animate === 'function') {
    const fromW = Math.round(prevBtnWidth)
    const toW = Math.round(btn.offsetWidth || btn.getBoundingClientRect().width)
    if (Math.abs(toW - fromW) > 1 && Math.abs(toW - fromW) < 280) {
      try { activeWidthAnim?.cancel() } catch { /* ignore */ }
      activeWidthAnim = btn.animate(
        [
          { width: `${fromW}px` },
          { width: `${toW}px` },
        ],
        { duration: 240, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
      )
    }
  }
})

onBeforeUnmount(() => {
  try { activeLabelAnim?.cancel() } catch { /* ignore */ }
  try { activeWidthAnim?.cancel() } catch { /* ignore */ }
})
</script>

<template>
  <span
    v-if="loading || icon"
    class="wl-btn-icon-slot"
    :style="{ width: `${iconSize}px`, height: `${iconSize}px` }"
    aria-hidden="true"
  >
    <!-- Wrap spinner in a non-animated shell + type="transition" so Vue never waits on infinite spin animation -->
    <Transition name="wl-btn-icon-swap" mode="out-in" type="transition">
      <span v-if="loading" key="__loading__" class="wl-btn-spinner-wrap">
        <span class="wl-spinner" :style="{ width: `${iconSize}px`, height: `${iconSize}px` }"></span>
      </span>
      <WlIcon v-else-if="icon" :key="icon" :name="icon" :size="iconSize" />
    </Transition>
  </span>
  <span v-if="hasLabel" ref="labelRef" class="wl-btn-label"><slot /></span>
  <span
    v-if="iconRight && !loading"
    class="wl-btn-icon-slot"
    :style="{ width: `${iconSize}px`, height: `${iconSize}px` }"
    aria-hidden="true"
  >
    <Transition name="wl-btn-icon-swap" mode="out-in" type="transition">
      <WlIcon :key="iconRight" :name="iconRight" :size="iconSize" />
    </Transition>
  </span>
</template>
