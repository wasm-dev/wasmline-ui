<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import type { ECharts } from 'echarts/core'
import { buildChartOption } from '../../design/charts'
import { useThemeStore } from '../../stores/theme'
import { useMediaQuery } from '../../composables/useMediaQuery'
import { t } from '../../i18n'

let echartsPromise: Promise<typeof import('../../design/echartsRuntime')['default']> | null = null
function loadEcharts() {
  if (!echartsPromise) {
    echartsPromise = import('../../design/echartsRuntime').then((mod) => mod.default)
  }
  return echartsPromise
}

const props = defineProps<{ option: Record<string, any>; height?: string; ariaLabel?: string }>()
const emit = defineEmits<{ (event: 'chartClick', params: any): void }>()
const el = ref<HTMLDivElement | null>(null)
const theme = useThemeStore()
const reduced = useMediaQuery('(prefers-reduced-motion: reduce)')
const forcedColors = useMediaQuery('(forced-colors: active)')
let chart: ECharts | undefined
let observer: ResizeObserver | undefined
let disposed = false

async function render() {
  if (disposed || !el.value || !el.value.clientWidth || !el.value.clientHeight) return
  const echarts = await loadEcharts()
  if (disposed || !el.value || !el.value.clientWidth || !el.value.clientHeight) return
  if (!chart) {
    chart = echarts.init(el.value)
    chart.on('click', (params: any) => emit('chartClick', params))
  }
  const scale = theme.fontSize / 15
  const built = buildChartOption({
    ...props.option,
    aria: { enabled: true, label: { description: props.ariaLabel }, decal: { show: forcedColors.value } },
    animation: !reduced.value,
  })
  if (built.textStyle && typeof built.textStyle === 'object') {
    built.textStyle.fontSize = Math.round(12 * scale)
  }
  chart.setOption(built, true)
  chart.resize()
}

function getDataUrl(): string | null {
  if (!chart) return null
  return chart.getDataURL({
    type: 'png',
    pixelRatio: 2,
    backgroundColor: theme.scheme.surfaceContainerLowest || '#ffffff',
  })
}

defineExpose({ getDataUrl })

function schedule() { void nextTick(() => { void render() }) }
onMounted(() => {
  schedule()
  if (document.fonts) void document.fonts.ready.then(schedule)
  if (el.value && typeof ResizeObserver !== 'undefined') { observer = new ResizeObserver(() => { void render() }); observer.observe(el.value) }
})
onBeforeUnmount(() => { disposed = true; observer?.disconnect(); chart?.dispose(); chart = undefined })
watch(() => props.option, schedule, { deep: true })
watch(
  () => [
    theme.tone,
    theme.palette,
    ...theme.customSeeds,
    theme.fontPreset,
    theme.customFont,
    theme.fontSize,
    reduced.value,
    forcedColors.value,
  ],
  schedule,
)
</script>

<template>
  <div ref="el" class="wl-chart" :style="height ? { height } : undefined" role="img" :aria-label="ariaLabel || t('图表', 'Chart')"></div>
</template>
