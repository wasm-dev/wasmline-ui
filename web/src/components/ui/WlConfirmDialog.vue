<script setup lang="ts">
import { useConfirmStore } from '../../stores/confirm'
import WlButton from './WlButton.vue'
import WlDialog from './WlDialog.vue'
import { t } from '../../i18n'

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
        {{ confirm.options.cancelText || t('取消', 'Cancel') }}
      </WlButton>
      <WlButton
        :variant="confirm.options.variant === 'danger' ? 'danger' : 'primary'"
        :loading="confirm.busy"
        @click="confirm.accept()"
      >
        {{ confirm.options.confirmText || t('确认', 'Confirm') }}
      </WlButton>
    </template>
  </WlDialog>
</template>
