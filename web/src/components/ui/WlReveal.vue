<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(defineProps<{ show?: boolean; open?: boolean }>(), { show: undefined, open: undefined })
const isOpen = computed(() => props.show ?? props.open ?? true)
</script>

<template>
  <div class="wl-reveal" :class="{ 'is-open': isOpen }" :aria-hidden="!isOpen || undefined">
    <div class="wl-reveal-inner" :inert="!isOpen || undefined">
      <slot />
    </div>
  </div>
</template>
