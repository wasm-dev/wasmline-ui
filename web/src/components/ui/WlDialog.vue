<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'
import WlTextTransition from './WlTextTransition.vue'
import { useModalFocus } from '../../composables/useModalFocus'
import { t } from '../../i18n'

const props = withDefaults(defineProps<{
  open: boolean; title: string; icon?: string; variant?: 'primary' | 'danger'; persistent?: boolean; hideClose?: boolean; wide?: boolean; large?: boolean
}>(), { variant: 'primary', persistent: false, hideClose: false, wide: false, large: false })
const emit = defineEmits<{ (event: 'close'): void }>()
const titleId = `wl-dialog-title-${useId()}`
const panelRef = ref<HTMLElement | null>(null)
function requestClose() { if (!props.persistent) emit('close') }
useModalFocus(computed(() => props.open), panelRef, requestClose)
</script>

<template>
  <Teleport to="body">
    <Transition name="wl-dialog">
      <div v-if="open" class="wl-dialog-backdrop" @click.self="requestClose">
        <div ref="panelRef" class="wl-dialog-panel" :class="{ 'is-wide': wide, 'is-large': large }" role="dialog" aria-modal="true" :aria-labelledby="titleId" tabindex="-1">
          <div class="wl-dialog-header">
            <div class="wl-dialog-title-wrap">
              <span v-if="icon" class="wl-dialog-icon" :class="`is-${variant}`" aria-hidden="true">
                <Transition name="wl-icon-swap" mode="out-in">
                  <WlIcon :key="icon" :name="icon" :size="18" />
                </Transition>
              </span>
              <h2 :id="titleId" class="wl-dialog-title"><WlTextTransition :text="title" /></h2>
            </div>
            <WlButton v-if="!hideClose" variant="icon" size="sm" icon="close" :aria-label="t('关闭对话框', 'Close dialog')" :disabled="persistent" @click="requestClose" />
          </div>
          <div class="wl-dialog-body"><slot /></div>
          <div v-if="$slots.footer" class="wl-dialog-footer"><slot name="footer" /></div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
