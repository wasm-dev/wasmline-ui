<script setup lang="ts">
import { useToastStore } from '../../stores/toast'
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

const toast = useToastStore()
</script>

<template>
  <div class="wl-toast-host" aria-live="polite" aria-atomic="true">
    <Transition name="wl-toast">
      <div
        v-if="toast.visible"
        :key="toast.revision"
        class="wl-toast"
        :class="{ 'is-paused': toast.paused }"
        role="status"
        @mouseenter="toast.pauseAndReset()"
        @mouseleave="toast.resumeFromStart()"
        @focusin="toast.pauseAndReset()"
        @focusout="toast.resumeFromStart()"
      >
        <div class="wl-toast-row">
          <span class="wl-toast-icon" aria-hidden="true">
            <WlIcon name="info" :size="16" />
          </span>
          <span class="wl-toast-msg">{{ toast.message }}</span>
          <button class="wl-toast-close" type="button" @click="toast.hide()">{{ t('关闭', 'Close') }}</button>
        </div>
        <div class="wl-toast-progress-track" aria-hidden="true">
          <span
            class="wl-toast-progress-fill"
            :style="{ transform: `scaleX(${toast.progress})` }"
          ></span>
        </div>
      </div>
    </Transition>
  </div>
</template>
