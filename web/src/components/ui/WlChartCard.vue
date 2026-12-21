<script setup lang="ts">
import { computed } from 'vue'
import WlChart from './WlChart.vue'
import WlEmptyState from './WlEmptyState.vue'
import WlSkeleton from './WlSkeleton.vue'
import WlTable from './WlTable.vue'
import { chartDataRows } from '../../design/chartData'
import { formatBytes } from '../../utils/format'

const props = withDefaults(defineProps<{
  title: string; subtitle?: string; option?: Record<string, any>; height?: string; ariaLabel?: string
  loading?: boolean; empty?: boolean; emptyTitle?: string; emptyDescription?: string; nested?: boolean
  unit?: 'bytes' | 'count'
}>(), { height: '260px', loading: false, empty: false, emptyTitle: '暂无图表数据', emptyDescription: '当前没有可供可视化的条目。', nested: false })
const rows = computed(() => props.option ? chartDataRows(props.option) : [])
const singleValue = computed(() => {
  const series = props.option?.series
  const entry = Array.isArray(series) ? series[0] : series
  return rows.value.length === 1 && ['bar', 'pie'].includes(entry?.type) ? rows.value[0] : undefined
})
const columns = computed(() => [
  { key: 'series', label: '系列' }, { key: 'label', label: '条目' },
  { key: 'value', label: props.unit === 'bytes' ? '大小（字节）' : '数值', align: 'right' as const,
    format: (value: number | string | null) => props.unit === 'bytes' && typeof value === 'number' ? `${formatBytes(value)} (${value.toLocaleString()})` : String(value ?? '—') },
])
</script>

<template>
  <div :class="[nested ? 'wl-panel' : 'wl-card wl-card-spaced', { 'wl-chart-single': !!singleValue }]">
    <div class="wl-section-head">
      <div class="wl-section-head-main"><h3 class="wl-section-title">{{ title }}</h3><div v-if="subtitle" class="wl-section-sub">{{ subtitle }}</div></div>
      <slot name="action" />
    </div>
    <div class="wl-chart-body" :style="{ minHeight: singleValue ? '96px' : height }" :aria-busy="loading || undefined">
      <WlSkeleton v-if="loading && !option" variant="chart" :height="height" />
      <WlEmptyState v-else-if="empty || !option" compact icon="chart" :title="emptyTitle" :description="emptyDescription" />
      <div v-else-if="singleValue" class="wl-panel" role="group" :aria-label="title"><span class="wl-section-sub">{{ singleValue.label }}</span><span class="wl-kpi-value">{{ singleValue.value === null ? '—' : unit === 'bytes' && typeof singleValue.value === 'number' ? formatBytes(singleValue.value) : singleValue.value }}</span></div>
      <WlChart v-else :option="option" :height="height" :aria-label="ariaLabel || title" />
    </div>
    <details v-if="!empty && rows.length" class="wl-chart-data">
      <summary>查看图表数据 · {{ rows.length }} 条</summary>
      <WlTable :columns="columns" :rows="rows" :page-size="10" :aria-label="`${title}数据`" />
    </details>
  </div>
</template>
