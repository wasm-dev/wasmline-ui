<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import { useThemeStore } from '../stores/theme'

const props = defineProps<{
  option: Record<string, any>
  height?: string
  ariaLabel?: string
}>()

const el = ref<HTMLDivElement | null>(null)
const theme = useThemeStore()
let chart: echarts.ECharts | null = null
let observer: ResizeObserver | null = null

function cssVar(name: string): string {
  if (typeof window === 'undefined') return ''
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

function render() {
  if (!el.value) return
  if (!chart) chart = echarts.init(el.value)
  const base = {
    color: [cssVar('--wl-primary'), cssVar('--wl-tertiary'), cssVar('--wl-secondary'), cssVar('--wl-error'), cssVar('--wl-outline')],
    textStyle: {
      fontFamily: '"ChillRound", ui-rounded, system-ui, sans-serif',
      color: cssVar('--wl-on-surface-variant'),
    },
    backgroundColor: 'transparent',
  }
  chart.setOption(
    {
      ...base,
      ...props.option,
      textStyle: { ...base.textStyle, ...(props.option.textStyle || {}) },
    },
    true,
  )
  chart.resize()
}

function recreate() {
  if (chart) {
    chart.dispose()
    chart = null
  }
  nextTick(() => render())
}

onMounted(() => {
  render()
  if (el.value && typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver(() => chart?.resize())
    observer.observe(el.value)
  }
})

onBeforeUnmount(() => {
  observer?.disconnect()
  chart?.dispose()
  chart = null
})

watch(() => props.option, () => render(), { deep: true })
watch(() => [theme.tone, theme.palette], () => recreate())
</script>

<template>
  <div ref="el" class="wl-chart" :style="height ? { height } : undefined" role="img" :aria-label="ariaLabel || 'chart'"></div>
</template>
