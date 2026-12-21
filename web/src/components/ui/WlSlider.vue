<script setup lang="ts">
import { computed, ref } from 'vue'

const props = withDefaults(defineProps<{
  modelValue: number
  min: number
  max: number
  step?: number
  disabled?: boolean
  ariaLabel?: string
}>(), { step: 1, disabled: false })

const emit = defineEmits<{ (event: 'update:modelValue', value: number): void }>()
const dragging = ref(false)
let pointerDown = false
let startX = 0

const percent = computed(() => {
  const span = props.max - props.min
  if (span <= 0) return 0
  const clamped = Math.max(props.min, Math.min(props.max, props.modelValue))
  return ((clamped - props.min) / span) * 100
})

function onPointerDown(event: PointerEvent) {
  pointerDown = true
  startX = event.clientX
  // Keep dragging=false on initial click so clicking any point glides smoothly to the new value.
  dragging.value = false
}

function onPointerMove(event: PointerEvent) {
  if (!pointerDown || dragging.value) return
  if (Math.abs(event.clientX - startX) > 4) {
    dragging.value = true
  }
}

function onPointerEnd() {
  pointerDown = false
  dragging.value = false
}

function onInput(event: Event) {
  const value = Number((event.target as HTMLInputElement).value)
  if (Number.isFinite(value)) emit('update:modelValue', value)
}
</script>

<template>
  <div class="wl-slider-control" :class="{ 'is-disabled': disabled, 'is-dragging': dragging }">
    <div class="wl-slider-track" aria-hidden="true">
      <div class="wl-slider-fill" :style="{ width: `${percent}%` }"></div>
      <div class="wl-slider-thumb" :style="{ left: `${percent}%` }"></div>
    </div>
    <input
      class="wl-slider-native"
      type="range"
      :min="min"
      :max="max"
      :step="step"
      :value="modelValue"
      :disabled="disabled"
      :aria-label="ariaLabel"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerEnd"
      @pointercancel="onPointerEnd"
      @blur="onPointerEnd"
      @input="onInput"
    />
  </div>
</template>
