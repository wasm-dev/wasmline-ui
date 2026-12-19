<script setup lang="ts">
import WlIcon from './WlIcon.vue'

withDefaults(
  defineProps<{
    icon?: string
    title: string
    description?: string
    compact?: boolean
  }>(),
  { icon: 'inbox', compact: false },
)
</script>

<template>
  <div class="wl-empty-state" :class="{ 'is-compact': compact }" role="status">
    <div class="wl-empty-icon">
      <WlIcon :name="icon" :size="compact ? 18 : 22" />
    </div>
    <div class="wl-empty-title">{{ title }}</div>
    <p v-if="description" class="wl-empty-desc">{{ description }}</p>
    <div v-if="$slots.default || $slots.action" class="wl-empty-action">
      <slot name="action" />
      <slot />
    </div>
  </div>
</template>
