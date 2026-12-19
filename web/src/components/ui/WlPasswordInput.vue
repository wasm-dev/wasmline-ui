<script setup lang="ts">
import WlInput from './WlInput.vue'

withDefaults(
  defineProps<{
    modelValue: string
    placeholder?: string
    disabled?: boolean
    error?: string
    autocomplete?: string
    ariaLabel?: string
    id?: string
  }>(),
  { disabled: false, autocomplete: 'off' },
)

const emit = defineEmits<{
  (event: 'update:modelValue', value: string): void
  (event: 'enter', value: string): void
}>()
</script>

<template>
  <WlInput
    type="password"
    :model-value="modelValue"
    :placeholder="placeholder"
    :disabled="disabled"
    :error="error"
    :autocomplete="autocomplete"
    :aria-label="ariaLabel"
    :id="id"
    prefix-icon="key"
    @update:model-value="emit('update:modelValue', String($event))"
    @enter="emit('enter', String($event))"
  />
</template>
