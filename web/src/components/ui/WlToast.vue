<script setup lang="ts">
import { useToastStore } from '../../stores/toast'
import WlIcon from './WlIcon.vue'
import { t } from '../../i18n'

const toast = useToastStore()
</script>

<template>
  <div class="wl-toast-host" aria-live="polite" aria-atomic="true">
    <Transition name="wl-toast">
      <div v-if="toast.visible" class="wl-toast" role="status">
        <WlIcon name="info" :size="16" />
        <span>{{ toast.message }}</span>
        <button class="wl-toast-close" type="button" @click="toast.hide()">{{ t('关闭', 'Close') }}</button>
      </div>
    </Transition>
  </div>
</template>
