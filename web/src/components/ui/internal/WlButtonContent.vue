<script setup lang="ts">
import WlIcon from '../WlIcon.vue'
defineProps<{ loading: boolean; icon?: string; iconRight?: string; iconSize: number }>()
</script>

<template>
  <span v-if="loading" class="wl-spinner" :style="{ width: `${iconSize}px`, height: `${iconSize}px` }" aria-hidden="true"></span>
  <WlIcon v-else-if="icon" :name="icon" :size="iconSize" />
  <span class="wl-btn-label"><slot /></span>
  <WlIcon v-if="iconRight && !loading" :name="iconRight" :size="iconSize" />
</template>
