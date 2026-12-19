<script setup lang="ts">
import { computed } from 'vue'
import WlCheckCard from './WlCheckCard.vue'

export type CheckOption = string | { label: string; value: string; description?: string; disabled?: boolean }

const props = withDefaults(
  defineProps<{
    modelValue: string[]
    options: CheckOption[]
    disabled?: boolean
    layout?: 'wrap' | 'grid'
    ariaLabel?: string
  }>(),
  { disabled: false, layout: 'wrap' },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: string[]): void }>()

const normalized = computed(() =>
  props.options.map((opt) =>
    typeof opt === 'string'
      ? { label: opt, value: opt, description: undefined, disabled: false }
      : { label: opt.label, value: opt.value, description: opt.description, disabled: Boolean(opt.disabled) },
  ),
)

function toggleValue(val: string) {
  if (props.disabled) return
  const next = props.modelValue.includes(val)
    ? props.modelValue.filter((item) => item !== val)
    : [...props.modelValue, val]
  emit('update:modelValue', next)
}
</script>

<template>
  <div class="wl-check-group" :class="{ 'is-grid': layout === 'grid' }" role="group" :aria-label="ariaLabel">
    <WlCheckCard
      v-for="item in normalized"
      :key="item.value"
      :checked="modelValue.includes(item.value)"
      :label="item.label"
      :description="item.description"
      :disabled="disabled || item.disabled"
      @toggle="toggleValue(item.value)"
    />
  </div>
</template>
