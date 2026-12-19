<script setup lang="ts">
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'

withDefaults(
  defineProps<{
    title?: string
    message: string
    retryLabel?: string
    showRetry?: boolean
  }>(),
  {
    title: '请求失败',
    retryLabel: '重试',
    showRetry: true,
  },
)

const emit = defineEmits<{ (event: 'retry'): void }>()
</script>

<template>
  <div class="wl-error-state" role="alert">
    <div class="wl-error-state-main">
      <WlIcon name="alert" :size="18" />
      <div class="wl-error-state-body">
        <div v-if="title" class="wl-error-state-title">{{ title }}</div>
        <div class="wl-error-state-msg">{{ message }}</div>
      </div>
    </div>
    <WlButton v-if="showRetry" variant="outlined" size="sm" icon="refresh" @click="emit('retry')">
      {{ retryLabel }}
    </WlButton>
  </div>
</template>
