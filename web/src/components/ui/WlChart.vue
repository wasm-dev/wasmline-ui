<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import { buildChartOption } from '../../design/charts'
import { useThemeStore } from '../../stores/theme'
import { useMediaQuery } from '../../composables/useMediaQuery'
import { t } from '../../i18n'

const props = defineProps<{ option: Record<string, any>; height?: string; ariaLabel?: string }>()
const el = ref<HTMLDivElement | null>(null)
const theme = useThemeStore()
const reduced = useMediaQuery('(prefers-reduced-motion: reduce)')
const forcedColors = useMediaQuery('(forced-colors: active)')
let chart: echarts.ECharts | undefined
let observer: ResizeObserver | undefined
let disposed = false
function render() {
  if (disposed || !el.value || !el.value.clientWidth || !el.value.clientHeight) return
  chart ||= echarts.init(el.value)
  chart.setOption(buildChartOption({ ...props.option,
    aria: { enabled: true, label: { description: props.ariaLabel }, decal: { show: forcedColors.value } },
    animation: !reduced.value,
  }), true)
  chart.resize()
}
function schedule() { void nextTick(render) }
onMounted(() => {
  schedule()
  if (document.fonts) void document.fonts.ready.then(schedule)
  if (el.value && typeof ResizeObserver !== 'undefined') { observer = new ResizeObserver(render); observer.observe(el.value) }
})
onBeforeUnmount(() => { disposed = true; observer?.disconnect(); chart?.dispose(); chart = undefined })
watch(() => props.option, schedule, { deep: true })
watch(() => [theme.tone, theme.palette, ...theme.customSeeds, reduced.value, forcedColors.value], schedule)
</script>

<template>
  <div ref="el" class="wl-chart" :style="height ? { height } : undefined" role="img" :aria-label="ariaLabel || t('图表', 'Chart')"></div>
</template>
