<script setup lang="ts">
import { useToastStore } from '../../stores/toast'
import WlIcon from './WlIcon.vue'

const toast = useToastStore()
</script>

<template>
  <div class="wl-toast-host" aria-live="polite" aria-atomic="true">
    <Transition name="wl-toast">
      <div v-if="toast.visible" class="wl-toast" role="status">
        <WlIcon name="info" :size="16" />
        <span>{{ toast.message }}</span>
        <button class="wl-toast-close" type="button" @click="toast.hide()">关闭</button>
      </div>
    </Transition>
  </div>
</template>
