<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'
import WlButton from './WlButton.vue'
import WlIcon from './WlIcon.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    title: string
    icon?: string
    variant?: 'primary' | 'danger'
    persistent?: boolean
    hideClose?: boolean
  }>(),
  {
    variant: 'primary',
    persistent: false,
    hideClose: false,
  },
)

const emit = defineEmits<{ (event: 'close'): void }>()

const titleId = `wl-dialog-title-${useId()}`
const panelRef = ref<HTMLElement | null>(null)
let previouslyFocused: HTMLElement | null = null

function getFocusable(): HTMLElement[] {
  if (!panelRef.value) return []
  return Array.from(
    panelRef.value.querySelectorAll<HTMLElement>(
      'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    ),
  )
}

function requestClose() {
  if (props.persistent) return
  emit('close')
}

function onKeydown(event: KeyboardEvent) {
  if (!props.open) return
  if (event.key === 'Escape') {
    event.preventDefault()
    requestClose()
    return
  }
  if (event.key === 'Tab') {
    const focusables = getFocusable()
    if (focusables.length === 0) {
      event.preventDefault()
      return
    }
    const first = focusables[0]
    const last = focusables[focusables.length - 1]
    const active = document.activeElement as HTMLElement | null
    if (event.shiftKey) {
      if (!active || active === first || !panelRef.value?.contains(active)) {
        event.preventDefault()
        last.focus()
      }
    } else if (!active || active === last || !panelRef.value?.contains(active)) {
      event.preventDefault()
      first.focus()
    }
  }
}

function lockScroll(locked: boolean) {
  if (typeof document === 'undefined') return
  document.body.style.overflow = locked ? 'hidden' : ''
}

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) {
      previouslyFocused = document.activeElement instanceof HTMLElement ? document.activeElement : null
      lockScroll(true)
      document.addEventListener('keydown', onKeydown)
      await nextTick()
      const focusables = getFocusable()
      if (focusables.length > 0) focusables[0].focus()
      else panelRef.value?.focus()
    } else {
      document.removeEventListener('keydown', onKeydown)
      lockScroll(false)
      await nextTick()
      if (previouslyFocused && previouslyFocused.isConnected) {
        previouslyFocused.focus()
      }
      previouslyFocused = null
    }
  },
  { immediate: true },
)

onBeforeUnmount(() => {
  document.removeEventListener('keydown', onKeydown)
  lockScroll(false)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="wl-dialog">
      <div
        v-if="open"
        class="wl-dialog-backdrop"
        @click.self="requestClose"
      >
        <div
          ref="panelRef"
          class="wl-dialog-panel"
          role="dialog"
          aria-modal="true"
          :aria-labelledby="titleId"
          tabindex="-1"
        >
          <div class="wl-dialog-header">
            <div class="wl-dialog-title-wrap">
              <span v-if="icon" class="wl-dialog-icon" :class="`is-${variant}`" aria-hidden="true">
                <WlIcon :name="icon" :size="18" />
              </span>
              <h2 :id="titleId" class="wl-dialog-title">{{ title }}</h2>
            </div>
            <WlButton
              v-if="!hideClose"
              variant="icon"
              size="sm"
              icon="close"
              aria-label="关闭对话框"
              :disabled="persistent"
              @click="requestClose"
            />
          </div>
          <div class="wl-dialog-body">
            <slot />
          </div>
          <div v-if="$slots.footer" class="wl-dialog-footer">
            <slot name="footer" />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
