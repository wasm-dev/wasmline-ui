<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import WlButton from './WlButton.vue'
import WlChart from './WlChart.vue'
import WlEmptyState from './WlEmptyState.vue'
import WlIcon from './WlIcon.vue'
import WlReveal from './WlReveal.vue'
import WlSkeleton from './WlSkeleton.vue'
import WlTable from './WlTable.vue'
import { chartDataRows } from '../../design/chartData'
import { formatBytes } from '../../utils/format'
import { t } from '../../i18n'

const props = withDefaults(defineProps<{
  title: string; subtitle?: string; option?: Record<string, any>; height?: string; ariaLabel?: string
  loading?: boolean; empty?: boolean; emptyTitle?: string; emptyDescription?: string; nested?: boolean
  unit?: 'bytes' | 'count'; exportable?: boolean
}>(), { height: '260px', loading: false, empty: false, nested: false, exportable: true })
const emit = defineEmits<{ (event: 'chartClick', params: any): void }>()
const chartRef = ref<InstanceType<typeof WlChart> | null>(null)
const dataOpen = ref(false)
const dataPanelId = useId()
const resolvedEmptyTitle = computed(() => props.emptyTitle ?? t('暂无图表数据', 'No chart data'))
const resolvedEmptyDescription = computed(() => props.emptyDescription ?? t('当前没有可供可视化的条目。', 'There are no items to visualize.'))
const rows = computed(() => props.option ? chartDataRows(props.option) : [])
const singleValue = computed(() => {
  const series = props.option?.series
  const entry = Array.isArray(series) ? series[0] : series
  return rows.value.length === 1 && ['bar', 'pie'].includes(entry?.type) ? rows.value[0] : undefined
})
const canExportPng = computed(() => props.exportable && !props.empty && !!props.option && !singleValue.value)
const columns = computed(() => [
  { key: 'series', label: t('系列', 'Series') }, { key: 'label', label: t('条目', 'Item') },
  { key: 'value', label: props.unit === 'bytes' ? t('大小（字节）', 'Size (bytes)') : t('数值', 'Value'), align: 'right' as const,
    format: (value: number | string | null) => props.unit === 'bytes' && typeof value === 'number' ? `${formatBytes(value)} (${value.toLocaleString()})` : String(value ?? '—') },
])
const tableLabel = computed(() => t(`${props.title}数据`, `${props.title} data`))

function exportPng() {
  const url = chartRef.value?.getDataUrl()
  if (!url) return
  const link = document.createElement('a')
  const slug = props.title.toLowerCase().replace(/[^a-z0-9\u4e00-\u9fa5]+/g, '-').replace(/^-|-$/g, '') || 'chart'
  link.href = url
  link.download = `${slug}.png`
  link.click()
}
</script>

<template>
  <div :class="[nested ? 'wl-panel' : 'wl-card wl-card-spaced', { 'wl-chart-single': !!singleValue }]">
    <div class="wl-section-head">
      <div class="wl-section-head-main"><h3 class="wl-section-title">{{ title }}</h3><div v-if="subtitle" class="wl-section-sub">{{ subtitle }}</div></div>
      <div class="wl-btn-row-tight">
        <slot name="action" />
        <WlButton
          v-if="canExportPng"
          variant="text"
          size="sm"
          icon="download"
          :aria-label="t('导出图表 PNG', 'Export chart PNG')"
          :data-wl-tooltip="t('导出 PNG', 'Export PNG')"
          @click="exportPng"
        />
      </div>
    </div>
    <div class="wl-chart-body" :style="{ minHeight: singleValue ? '96px' : height }" :aria-busy="loading || undefined">
      <WlSkeleton v-if="loading && !option" variant="chart" :height="height" />
      <WlEmptyState v-else-if="empty || !option" compact icon="chart" :title="resolvedEmptyTitle" :description="resolvedEmptyDescription" />
      <div v-else-if="singleValue" class="wl-panel" role="group" :aria-label="title"><span class="wl-section-sub">{{ singleValue.label }}</span><span class="wl-kpi-value">{{ singleValue.value === null ? '—' : unit === 'bytes' && typeof singleValue.value === 'number' ? formatBytes(singleValue.value) : singleValue.value }}</span></div>
      <WlChart ref="chartRef" v-else :option="option" :height="height" :aria-label="ariaLabel || title" @chart-click="(p) => emit('chartClick', p)" />
    </div>
    <div v-if="!empty && rows.length" class="wl-chart-data" :class="{ 'is-open': dataOpen }">
      <button
        type="button"
        class="wl-chart-data-toggle"
        :aria-expanded="dataOpen"
        :aria-controls="dataPanelId"
        @click="dataOpen = !dataOpen"
      >
        <span class="wl-chart-data-chevron" aria-hidden="true">
          <WlIcon name="chevron-right" :size="14" />
        </span>
        <span>{{ t('查看图表数据', 'View chart data') }} · {{ rows.length }} {{ t('条', 'items') }}</span>
      </button>
      <WlReveal :show="dataOpen">
        <div :id="dataPanelId" class="wl-chart-data-body">
          <WlTable :columns="columns" :rows="rows" :page-size="10" :aria-label="tableLabel" />
        </div>
      </WlReveal>
    </div>
  </div>
</template>
