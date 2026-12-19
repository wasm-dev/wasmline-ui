<script setup lang="ts">
import WlInput from './WlInput.vue'

withDefaults(
  defineProps<{
    modelValue: number
    min?: number
    max?: number
    step?: number
    disabled?: boolean
    error?: string
    ariaLabel?: string
    id?: string
  }>(),
  { step: 1, disabled: false },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: number): void }>()
</script>

<template>
  <WlInput
    type="number"
    :model-value="modelValue"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    :error="error"
    :aria-label="ariaLabel"
    :id="id"
    @update:model-value="emit('update:modelValue', Number($event))"
  />
</template>
