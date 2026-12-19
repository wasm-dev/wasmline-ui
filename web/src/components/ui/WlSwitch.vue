<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    modelValue: boolean
    disabled?: boolean
    label?: string
    description?: string
    ariaLabel?: string
  }>(),
  { disabled: false },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: boolean): void }>()

function toggle() {
  if (props.disabled) return
  emit('update:modelValue', !props.modelValue)
}
</script>

<template>
  <div class="wl-switch-field" :class="{ 'is-disabled': disabled }" @click="toggle">
    <button
      class="wl-switch"
      :class="{ 'is-on': modelValue }"
      type="button"
      role="switch"
      :disabled="disabled"
      :aria-checked="modelValue"
      :aria-label="ariaLabel || label || '开关'"
      @click.stop="toggle"
    >
      <span class="wl-switch-thumb" aria-hidden="true"></span>
    </button>
    <span v-if="label || description || $slots.default" class="wl-switch-text">
      <span><slot>{{ label }}</slot></span>
      <span v-if="description" class="wl-switch-desc">{{ description }}</span>
    </span>
  </div>
</template>
