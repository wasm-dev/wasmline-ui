<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { RouterLink } from 'vue-router'
import WlButtonContent from './internal/WlButtonContent.vue'

const props = withDefaults(defineProps<{
  variant?: 'primary' | 'tonal' | 'outlined' | 'text' | 'danger' | 'icon'; size?: 'sm' | 'md'
  icon?: string; iconRight?: string; loading?: boolean; disabled?: boolean; block?: boolean
  type?: 'button' | 'submit' | 'reset'; to?: string; href?: string; target?: string; rel?: string
  ariaLabel?: string; title?: string
}>(), { variant: 'outlined', size: 'md', loading: false, disabled: false, block: false, type: 'button' })
const rootRef = ref<HTMLElement | { $el: HTMLElement } | null>(null)
const width = ref<number>()
const isDisabled = computed(() => props.disabled || props.loading)
const iconSize = computed(() => props.size === 'sm' ? 14 : 16)
const classes = computed(() => ['wl-btn', `wl-btn-${props.variant}`, props.size === 'sm' ? 'wl-btn-sm' : '', props.block ? 'wl-btn-block' : '', isDisabled.value ? 'is-disabled' : ''])
const loadingStyle = computed(() => width.value ? { width: `${width.value}px`, maxWidth: '100%' } : undefined)
watch(() => props.loading, (loading) => {
  const root = rootRef.value && ('$el' in rootRef.value ? rootRef.value.$el : rootRef.value)
  width.value = loading && root ? root.getBoundingClientRect().width || undefined : undefined
}, { flush: 'sync' })
function preventDisabled(event: MouseEvent) {
  if (!isDisabled.value) return
  event.preventDefault()
  event.stopImmediatePropagation()
}
</script>

<template>
  <RouterLink v-if="to" ref="rootRef" :to="to" :class="classes" :style="loadingStyle"
    :aria-label="ariaLabel" :aria-disabled="isDisabled || undefined" :aria-busy="loading || undefined"
    :tabindex="isDisabled ? -1 : undefined" :data-wl-tooltip="title" @click.capture="preventDisabled">
    <WlButtonContent :loading="loading" :icon="icon" :icon-right="iconRight" :icon-size="iconSize"><slot /></WlButtonContent>
  </RouterLink>
  <a v-else-if="href" ref="rootRef" :href="href" :target="target" :rel="rel || (target === '_blank' ? 'noopener noreferrer' : undefined)"
    :class="classes" :style="loadingStyle" :aria-label="ariaLabel" :aria-disabled="isDisabled || undefined"
    :aria-busy="loading || undefined" :tabindex="isDisabled ? -1 : undefined" :data-wl-tooltip="title" @click.capture="preventDisabled">
    <WlButtonContent :loading="loading" :icon="icon" :icon-right="iconRight" :icon-size="iconSize"><slot /></WlButtonContent>
  </a>
  <button v-else ref="rootRef" :type="type" :class="classes" :style="loadingStyle" :disabled="isDisabled"
    :aria-label="ariaLabel" :aria-busy="loading || undefined" :data-wl-tooltip="title" @click.capture="preventDisabled">
    <WlButtonContent :loading="loading" :icon="icon" :icon-right="iconRight" :icon-size="iconSize"><slot /></WlButtonContent>
  </button>
</template>
