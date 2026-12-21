<script setup lang="ts">
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

const props = withDefaults(
  defineProps<{
    modelValue: boolean
    indeterminate?: boolean
    disabled?: boolean
    label?: string
    description?: string
    ariaLabel?: string
  }>(),
  {
    indeterminate: false,
    disabled: false,
  },
)

const emit = defineEmits<{ (event: 'update:modelValue', value: boolean): void }>()

function toggle() {
  if (props.disabled) return
  emit('update:modelValue', !props.modelValue)
}

function onKeydown(event: KeyboardEvent) {
  if (props.disabled) return
  if (event.key === ' ' || event.key === 'Enter') {
    event.preventDefault()
    toggle()
  }
}
</script>

<template>
  <span
    class="wl-checkbox"
    :class="{
      'is-checked': modelValue && !indeterminate,
      'is-indeterminate': indeterminate,
      'is-disabled': disabled,
    }"
    role="checkbox"
    :tabindex="disabled ? -1 : 0"
    :aria-checked="indeterminate ? 'mixed' : modelValue"
    :aria-disabled="disabled || undefined"
    :aria-label="ariaLabel || (!label && !$slots.default ? t('复选框', 'Checkbox') : undefined)"
    @click="toggle"
    @keydown="onKeydown"
  >
    <span class="wl-checkbox-box" aria-hidden="true">
      <span class="wl-checkbox-icon wl-checkbox-icon-check">
        <WlIcon name="check" :size="13" :stroke-width="3" />
      </span>
      <span class="wl-checkbox-icon wl-checkbox-icon-dash">
        <WlIcon name="minus" :size="13" :stroke-width="3" />
      </span>
    </span>
    <span v-if="label || description || $slots.default" class="wl-checkbox-text">
      <span><slot>{{ label }}</slot></span>
      <span v-if="description" class="wl-checkbox-desc">{{ description }}</span>
    </span>
  </span>
</template>
