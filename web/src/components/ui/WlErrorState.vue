<script setup lang="ts">
import { computed } from 'vue'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

const props = withDefaults(
  defineProps<{
    title?: string
    message: string
    retryLabel?: string
    showRetry?: boolean
  }>(),
  {
    showRetry: true,
  },
)

const resolvedTitle = computed(() => props.title ?? t('请求失败', 'Request failed'))
const resolvedRetryLabel = computed(() => props.retryLabel ?? t('重试', 'Retry'))
const emit = defineEmits<{ (event: 'retry'): void }>()
</script>

<template>
  <div class="wl-error-state" role="alert">
    <div class="wl-error-state-main">
      <WlIcon name="alert" :size="18" />
      <div class="wl-error-state-body">
        <div v-if="resolvedTitle" class="wl-error-state-title">{{ resolvedTitle }}</div>
        <div class="wl-error-state-msg">{{ message }}</div>
      </div>
    </div>
    <WlButton v-if="showRetry" variant="outlined" size="sm" icon="refresh" @click="emit('retry')">
      {{ resolvedRetryLabel }}
    </WlButton>
  </div>
</template>
