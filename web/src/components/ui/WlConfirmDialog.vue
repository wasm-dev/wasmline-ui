<script setup lang="ts">
import { useConfirmStore } from '../../stores/confirm'
import WlButton from './WlButton.vue'
import WlDialog from './WlDialog.vue'

const confirm = useConfirmStore()
</script>

<template>
  <WlDialog
    :open="confirm.open"
    :title="confirm.options.title"
    :variant="confirm.options.variant"
    :icon="confirm.options.variant === 'danger' ? 'alert' : 'info'"
    :persistent="confirm.busy"
    @close="confirm.cancel()"
  >
    <p>{{ confirm.options.message }}</p>
    <div v-if="confirm.options.detail" class="wl-dialog-detail wl-mono">{{ confirm.options.detail }}</div>
    <div v-if="confirm.error" class="wl-alert" role="alert">{{ confirm.error }}</div>
    <template #footer>
      <WlButton variant="outlined" :disabled="confirm.busy" @click="confirm.cancel()">
        {{ confirm.options.cancelText || '取消' }}
      </WlButton>
      <WlButton
        :variant="confirm.options.variant === 'danger' ? 'danger' : 'primary'"
        :loading="confirm.busy"
        @click="confirm.accept()"
      >
        {{ confirm.options.confirmText || '确认' }}
      </WlButton>
    </template>
  </WlDialog>
</template>
