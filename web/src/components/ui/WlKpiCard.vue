<script setup lang="ts">
withDefaults(
  defineProps<{
    label: string
    value?: string | number | null
    sub?: string
    size?: 'md' | 'sm' | 'mono'
    wrapSub?: boolean
    title?: string
  }>(),
  { size: 'md', wrapSub: false },
)
</script>

<template>
  <div class="wl-kpi-card">
    <span class="wl-kpi-label">{{ label }}</span>
    <div
      class="wl-kpi-value"
      :class="{ 'is-sm': size === 'sm', 'is-mono wl-mono': size === 'mono' }"
      :title="title || (value !== undefined && value !== null ? String(value) : undefined)"
    >
      <slot name="value">{{ value ?? '—' }}</slot>
    </div>
    <div class="wl-kpi-sub" :class="{ 'is-wrap': wrapSub }" :title="sub">
      <slot name="sub">{{ sub || '\u00A0' }}</slot>
    </div>
  </div>
</template>
