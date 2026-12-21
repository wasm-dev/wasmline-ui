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

const percent = computed(() => {
  const span = props.max - props.min
  if (span <= 0) return 0
  const clamped = Math.max(props.min, Math.min(props.max, props.modelValue))
  return ((clamped - props.min) / span) * 100
})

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
      @pointerdown="dragging = true"
      @pointerup="dragging = false"
      @pointercancel="dragging = false"
      @blur="dragging = false"
      @input="onInput"
    />
  </div>
</template>
