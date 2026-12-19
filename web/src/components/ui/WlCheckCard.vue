<script setup lang="ts">
import WlIcon from './WlIcon.vue'

const props = withDefaults(
  defineProps<{
    checked: boolean
    label: string
    description?: string
    disabled?: boolean
  }>(),
  { disabled: false },
)

const emit = defineEmits<{ (event: 'toggle'): void }>()

function onClick() {
  if (props.disabled) return
  emit('toggle')
}
</script>

<template>
  <button
    type="button"
    class="wl-check-card"
    :class="{ 'is-checked': checked }"
    role="checkbox"
    :aria-checked="checked"
    :disabled="disabled"
    @click="onClick"
  >
    <span class="wl-check-card-box" aria-hidden="true">
      <span class="wl-check-card-icon">
        <WlIcon name="check" :size="11" :stroke-width="3.2" />
      </span>
    </span>
    <span class="wl-check-card-body">
      <span>{{ label }}</span>
      <span v-if="description" class="wl-check-card-desc">{{ description }}</span>
    </span>
  </button>
</template>
