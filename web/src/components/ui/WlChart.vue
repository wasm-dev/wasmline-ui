<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import { useThemeStore } from '../../stores/theme'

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
  if (el.value.clientWidth === 0 || el.value.clientHeight === 0) return
  if (!chart) chart = echarts.init(el.value)
  const base = {
    color: [
      cssVar('--wl-primary') || '#006A6B',
      cssVar('--wl-tertiary') || '#795A30',
      cssVar('--wl-secondary') || '#4B6462',
      cssVar('--wl-error') || '#BA1A1A',
      cssVar('--wl-outline') || '#74847D',
    ],
    textStyle: {
      fontFamily: '"ChillRound", ui-rounded, system-ui, sans-serif',
      color: cssVar('--wl-on-surface-variant') || '#575757',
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
  nextTick(() => render())
  if (el.value && typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver(() => {
      if (!chart && el.value && el.value.clientWidth > 0) {
        render()
      } else {
        chart?.resize()
      }
    })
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
  <div
    ref="el"
    class="wl-chart"
    :style="height ? { height } : undefined"
    role="img"
    :aria-label="ariaLabel || '图表'"
  ></div>
</template>
