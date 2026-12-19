<script setup lang="ts">
import { RouterLink } from 'vue-router'
import WlIcon from './WlIcon.vue'

defineProps<{
  eyebrow?: string
  title: string
  description?: string
  backTo?: string
  backLabel?: string
}>()
</script>

<template>
  <div class="wl-page-header">
    <div class="wl-page-header-main">
      <div v-if="backTo || eyebrow" class="wl-page-eyebrow">
        <RouterLink v-if="backTo" :to="backTo" class="wl-page-back">
          <WlIcon name="arrow-left" :size="14" />
          <span>{{ backLabel || '返回' }}</span>
        </RouterLink>
        <span v-else>{{ eyebrow }}</span>
      </div>
      <div class="wl-page-title-row">
        <h1 class="wl-page-title">{{ title }}</h1>
        <slot name="title-extra" />
      </div>
      <p v-if="description" class="wl-page-desc">{{ description }}</p>
    </div>
    <div v-if="$slots.actions" class="wl-page-actions">
      <slot name="actions" />
    </div>
  </div>
</template>
