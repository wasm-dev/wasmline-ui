<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: 'neutral' | 'primary' | 'success' | 'warning' | 'info' | 'error'
    dot?: boolean
  }>(),
  { variant: 'neutral', dot: false },
)
</script>

<template>
  <span class="wl-badge" :class="`wl-badge-${variant}`">
    <span v-if="dot" class="wl-badge-dot" aria-hidden="true"></span>
    <slot />
  </span>
</template>
