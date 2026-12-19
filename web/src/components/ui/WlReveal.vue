<script setup lang="ts">
withDefaults(defineProps<{ show?: boolean }>(), { show: true })
</script>

<template>
  <div class="wl-reveal" :class="{ 'is-open': show }" :aria-hidden="!show || undefined">
    <div class="wl-reveal-inner">
      <slot v-if="show" />
    </div>
  </div>
</template>
