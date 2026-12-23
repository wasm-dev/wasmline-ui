<script setup lang="ts">
import { useToastStore, type ToastVariant } from '../../stores/toast'
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

const toast = useToastStore()

function iconFor(variant: ToastVariant): string {
  switch (variant) {
    case 'success': return 'check-circle'
    case 'warning': return 'warning'
    case 'error': return 'error'
    default: return 'info'
  }
}
</script>

<template>
  <div class="wl-toast-host" aria-live="polite" aria-atomic="false">
    <TransitionGroup name="wl-toast" tag="div" class="wl-toast-stack">
      <div
        v-for="item in toast.items"
        :key="item.id"
        class="wl-toast"
        :class="[`is-${item.variant}`, { 'is-paused': item.paused }]"
        role="status"
        @mouseenter="toast.pauseAndReset(item.id)"
        @mouseleave="toast.resumeFromStart(item.id)"
        @focusin="toast.pauseAndReset(item.id)"
        @focusout="toast.resumeFromStart(item.id)"
      >
        <div class="wl-toast-row">
          <span class="wl-toast-icon" aria-hidden="true">
            <WlIcon :name="iconFor(item.variant)" :size="16" />
          </span>
          <span class="wl-toast-msg">{{ item.message }}</span>
          <button
            v-if="item.actionLabel && item.onAction"
            class="wl-toast-action"
            type="button"
            @click="item.onAction(); toast.dismiss(item.id)"
          >
            {{ item.actionLabel }}
          </button>
          <button class="wl-toast-close" type="button" @click="toast.dismiss(item.id)">
            {{ t('关闭', 'Close') }}
          </button>
        </div>
        <div class="wl-toast-progress-track" aria-hidden="true">
          <span
            class="wl-toast-progress-fill"
            :style="{ transform: `scaleX(${item.progress})` }"
          ></span>
        </div>
      </div>
    </TransitionGroup>
  </div>
</template>
