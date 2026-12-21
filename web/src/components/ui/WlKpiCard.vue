<script setup lang="ts">
import WlIcon from './WlIcon.vue'
import WlTextTransition from './WlTextTransition.vue'

withDefaults(
  defineProps<{
    label: string
    value?: string | number | null
    sub?: string
    size?: 'md' | 'sm' | 'mono'
    wrapSub?: boolean
    title?: string
    icon?: string
  }>(),
  { size: 'md', wrapSub: false },
)
</script>

<template>
  <div class="wl-kpi-card" :class="{ 'has-icon': Boolean(icon) }">
    <div class="wl-kpi-head">
      <span v-if="icon" class="wl-kpi-icon" aria-hidden="true">
        <WlIcon :name="icon" :size="18" />
      </span>
      <span class="wl-kpi-label">{{ label }}</span>
    </div>
    <div
      class="wl-kpi-value"
      :class="{ 'is-sm': size === 'sm', 'is-mono wl-mono': size === 'mono' }"
      :data-wl-tooltip="title || (value !== undefined && value !== null ? String(value) : undefined)"
      :data-wl-tooltip-truncated="title ? undefined : 'true'"
    >
      <slot name="value">
        <WlTextTransition :text="value ?? '—'" :kind="typeof value === 'number' || /^\s*[\d.,/%+\- ]/.test(String(value ?? '')) ? 'number' : 'content'" />
      </slot>
    </div>
    <div class="wl-kpi-sub" :class="{ 'is-wrap': wrapSub }" :data-wl-tooltip="sub || undefined" data-wl-tooltip-truncated="true">
      <slot name="sub">{{ sub || '\u00A0' }}</slot>
    </div>
  </div>
</template>
