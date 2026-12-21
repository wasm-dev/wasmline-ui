<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import WlButtonContent from './internal/WlButtonContent.vue'

interface ButtonRipple {
  id: number
  x: number
  y: number
  size: number
  fading: boolean
}

const props = withDefaults(defineProps<{
  variant?: 'primary' | 'tonal' | 'outlined' | 'text' | 'danger' | 'icon'; size?: 'sm' | 'md'
  icon?: string; iconRight?: string; loading?: boolean; disabled?: boolean; block?: boolean
  type?: 'button' | 'submit' | 'reset'; to?: string; href?: string; target?: string; rel?: string
  ariaLabel?: string; title?: string
}>(), { variant: 'outlined', size: 'md', loading: false, disabled: false, block: false, type: 'button' })

const rootRef = ref<HTMLElement | { $el: HTMLElement } | null>(null)
const width = ref<number>()
const ripples = ref<ButtonRipple[]>([])
const isPressed = ref(false)
const isFocused = ref(false)
let nextRippleId = 1
const cleanupTimers = new Set<number>()

const isDisabled = computed(() => props.disabled || props.loading)
const iconSize = computed(() => props.size === 'sm' ? 14 : 16)
const classes = computed(() => [
  'wl-btn',
  `wl-btn-${props.variant}`,
  props.size === 'sm' ? 'wl-btn-sm' : '',
  props.block ? 'wl-btn-block' : '',
  isDisabled.value ? 'is-disabled' : '',
  isPressed.value ? 'is-pressed' : '',
  isFocused.value ? 'is-focused' : '',
])
const loadingStyle = computed(() => width.value ? { width: `${width.value}px`, maxWidth: '100%' } : undefined)

function resolveRootEl(): HTMLElement | null {
  if (!rootRef.value) return null
  return '$el' in rootRef.value ? rootRef.value.$el : rootRef.value
}

function prefersReducedMotion(): boolean {
  return typeof window !== 'undefined'
    && typeof window.matchMedia === 'function'
    && window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

watch(() => props.loading, (loading) => {
  const root = resolveRootEl()
  width.value = loading && root ? root.getBoundingClientRect().width || undefined : undefined
}, { flush: 'sync' })

watch(isDisabled, (disabled) => {
  if (disabled) {
    isPressed.value = false
    ripples.value = []
  }
})

function spawnRipple(clientX?: number, clientY?: number) {
  if (isDisabled.value || prefersReducedMotion()) return
  const root = resolveRootEl()
  if (!root) return
  const rect = root.getBoundingClientRect()
  if (rect.width < 1 || rect.height < 1) return

  const x = typeof clientX === 'number' ? clientX - rect.left : rect.width / 2
  const y = typeof clientY === 'number' ? clientY - rect.top : rect.height / 2
  const maxDistX = Math.max(x, rect.width - x)
  const maxDistY = Math.max(y, rect.height - y)
  const size = Math.ceil(Math.hypot(maxDistX, maxDistY) * 2.15)
  const id = nextRippleId++

  // Cap simultaneous ripples to avoid unbounded buildup during rapid clicks.
  if (ripples.value.length >= 4) {
    ripples.value.shift()
  }
  ripples.value.push({ id, x, y, size, fading: false })

  const fadeTimer = window.setTimeout(() => {
    cleanupTimers.delete(fadeTimer)
    const entry = ripples.value.find((item) => item.id === id)
    if (entry) entry.fading = true
  }, 360)
  const removeTimer = window.setTimeout(() => {
    cleanupTimers.delete(removeTimer)
    ripples.value = ripples.value.filter((item) => item.id !== id)
  }, 660)
  cleanupTimers.add(fadeTimer)
  cleanupTimers.add(removeTimer)
}

function releaseRipples() {
  isPressed.value = false
  for (const item of ripples.value) {
    item.fading = true
  }
}

function onPointerDown(event: PointerEvent) {
  if (isDisabled.value || event.button !== 0) return
  isPressed.value = true
  spawnRipple(event.clientX, event.clientY)
}

function onKeyDown(event: KeyboardEvent) {
  if (isDisabled.value) return
  if (event.key === 'Enter' || event.key === ' ') {
    isPressed.value = true
    spawnRipple()
  }
}

function onKeyUp(event: KeyboardEvent) {
  if (event.key === 'Enter' || event.key === ' ') {
    releaseRipples()
  }
}

function onFocus() {
  if (!isDisabled.value) isFocused.value = true
}

function onBlur() {
  isFocused.value = false
  releaseRipples()
}

function preventDisabled(event: MouseEvent) {
  if (!isDisabled.value) return
  event.preventDefault()
  event.stopImmediatePropagation()
}

onBeforeUnmount(() => {
  for (const timer of cleanupTimers) {
    window.clearTimeout(timer)
  }
  cleanupTimers.clear()
})
</script>

<template>
  <RouterLink v-if="to" ref="rootRef" :to="to" :class="classes" :style="loadingStyle"
    :aria-label="ariaLabel" :aria-disabled="isDisabled || undefined" :aria-busy="loading || undefined"
    :tabindex="isDisabled ? -1 : undefined" :data-wl-tooltip="title"
    @click.capture="preventDisabled"
    @pointerdown="onPointerDown" @pointerup="releaseRipples" @pointercancel="releaseRipples" @pointerleave="releaseRipples"
    @keydown="onKeyDown" @keyup="onKeyUp" @focus="onFocus" @blur="onBlur">
    <span class="wl-btn-ripples" aria-hidden="true">
      <span
        v-for="ripple in ripples"
        :key="ripple.id"
        class="wl-btn-ripple"
        :class="{ 'is-fading': ripple.fading }"
        :style="{ left: `${ripple.x}px`, top: `${ripple.y}px`, width: `${ripple.size}px`, height: `${ripple.size}px` }"
      ></span>
    </span>
    <WlButtonContent :loading="loading" :icon="icon" :icon-right="iconRight" :icon-size="iconSize"><slot /></WlButtonContent>
  </RouterLink>
  <a v-else-if="href" ref="rootRef" :href="href" :target="target" :rel="rel || (target === '_blank' ? 'noopener noreferrer' : undefined)"
    :class="classes" :style="loadingStyle" :aria-label="ariaLabel" :aria-disabled="isDisabled || undefined"
    :aria-busy="loading || undefined" :tabindex="isDisabled ? -1 : undefined" :data-wl-tooltip="title"
    @click.capture="preventDisabled"
    @pointerdown="onPointerDown" @pointerup="releaseRipples" @pointercancel="releaseRipples" @pointerleave="releaseRipples"
    @keydown="onKeyDown" @keyup="onKeyUp" @focus="onFocus" @blur="onBlur">
    <span class="wl-btn-ripples" aria-hidden="true">
      <span
        v-for="ripple in ripples"
        :key="ripple.id"
        class="wl-btn-ripple"
        :class="{ 'is-fading': ripple.fading }"
        :style="{ left: `${ripple.x}px`, top: `${ripple.y}px`, width: `${ripple.size}px`, height: `${ripple.size}px` }"
      ></span>
    </span>
    <WlButtonContent :loading="loading" :icon="icon" :icon-right="iconRight" :icon-size="iconSize"><slot /></WlButtonContent>
  </a>
  <button v-else ref="rootRef" :type="type" :class="classes" :style="loadingStyle" :disabled="isDisabled"
    :aria-label="ariaLabel" :aria-busy="loading || undefined" :data-wl-tooltip="title"
    @click.capture="preventDisabled"
    @pointerdown="onPointerDown" @pointerup="releaseRipples" @pointercancel="releaseRipples" @pointerleave="releaseRipples"
    @keydown="onKeyDown" @keyup="onKeyUp" @focus="onFocus" @blur="onBlur">
    <span class="wl-btn-ripples" aria-hidden="true">
      <span
        v-for="ripple in ripples"
        :key="ripple.id"
        class="wl-btn-ripple"
        :class="{ 'is-fading': ripple.fading }"
        :style="{ left: `${ripple.x}px`, top: `${ripple.y}px`, width: `${ripple.size}px`, height: `${ripple.size}px` }"
      ></span>
    </span>
    <WlButtonContent :loading="loading" :icon="icon" :icon-right="iconRight" :icon-size="iconSize"><slot /></WlButtonContent>
  </button>
</template>
