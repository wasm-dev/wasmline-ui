<script setup lang="ts">
import WlChart from './WlChart.vue'
import WlEmptyState from './WlEmptyState.vue'
import WlSkeleton from './WlSkeleton.vue'

withDefaults(
  defineProps<{
    title: string
    subtitle?: string
    option?: Record<string, any>
    height?: string
    ariaLabel?: string
    loading?: boolean
    empty?: boolean
    emptyTitle?: string
    emptyDescription?: string
    nested?: boolean
  }>(),
  {
    height: '260px',
    loading: false,
    empty: false,
    emptyTitle: '暂无图表数据',
    emptyDescription: '当前没有可供可视化的条目。',
    nested: false,
  },
)
</script>

<template>
  <div :class="nested ? 'wl-panel' : 'wl-card wl-card-spaced'">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <div class="wl-section-title">{{ title }}</div>
        <div v-if="subtitle" class="wl-section-sub">{{ subtitle }}</div>
      </div>
      <slot name="action" />
    </div>
    <div class="wl-chart-body" :style="{ minHeight: height }">
      <WlSkeleton v-if="loading" variant="chart" :height="height" />
      <WlEmptyState v-else-if="empty || !option" compact icon="chart" :title="emptyTitle" :description="emptyDescription" />
      <WlChart v-else :option="option" :height="height" :aria-label="ariaLabel || title" />
    </div>
  </div>
</template>
