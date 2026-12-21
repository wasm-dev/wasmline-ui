<script setup lang="ts">
import { t } from '../../i18n'
withDefaults(
  defineProps<{
    variant?: 'line' | 'kpi' | 'table' | 'chart' | 'card'
    count?: number
    rows?: number
    cols?: number
    height?: string
  }>(),
  {
    variant: 'line',
    count: 3,
    rows: 4,
    cols: 4,
  },
)
</script>

<template>
  <div v-if="variant === 'kpi'" class="wl-kpi-grid" :class="{ 'wl-kpi-grid-3': count === 6 }" aria-busy="true" :aria-label="t('正在加载指标', 'Loading metrics')">
    <div v-for="idx in count" :key="idx" class="wl-skeleton-kpi-card">
      <div class="wl-skeleton-bar wl-skeleton-kpi-label"></div>
      <div class="wl-skeleton-bar wl-skeleton-kpi-val"></div>
      <div class="wl-skeleton-bar wl-skeleton-kpi-sub"></div>
    </div>
  </div>
  <div v-else-if="variant === 'table'" class="wl-skeleton-table" aria-busy="true" :aria-label="t('正在加载表格', 'Loading table')">
    <div v-for="r in rows" :key="r" class="wl-skeleton-table-row" :style="{ gridTemplateColumns: `repeat(${Math.max(cols, 1)}, minmax(0, 1fr))` }">
      <div v-for="c in cols" :key="c" class="wl-skeleton-bar wl-skeleton-table-cell"></div>
    </div>
  </div>
  <div
    v-else-if="variant === 'chart'"
    class="wl-skeleton-bar wl-skeleton-chart"
    :style="height ? { height } : undefined"
    aria-busy="true"
    :aria-label="t('正在加载图表', 'Loading chart')"
  ></div>
  <div v-else-if="variant === 'card'" class="wl-card wl-card-spaced" aria-busy="true" :aria-label="t('正在加载内容', 'Loading content')">
    <div class="wl-skeleton-lines">
      <div v-for="idx in count" :key="idx" class="wl-skeleton-bar wl-skeleton-line"></div>
    </div>
  </div>
  <div v-else class="wl-skeleton-lines" aria-busy="true" :aria-label="t('正在加载', 'Loading')">
    <div v-for="idx in count" :key="idx" class="wl-skeleton-bar wl-skeleton-line"></div>
  </div>
</template>
