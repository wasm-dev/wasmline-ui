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

function cssVar(name: string, fallback = ''): string {
  if (typeof window === 'undefined') return fallback
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim()
  return value || fallback
}

interface Rgb {
  r: number
  g: number
  b: number
}

function parseColor(input: string, fallback: Rgb = { r: 0, g: 106, b: 107 }): Rgb {
  const value = input.trim()
  const short = /^#([0-9a-f]{3})$/i.exec(value)
  if (short) {
    const chars = short[1].split('').map((c) => parseInt(c + c, 16))
    return { r: chars[0], g: chars[1], b: chars[2] }
  }
  const long = /^#([0-9a-f]{6})$/i.exec(value)
  if (long) {
    const num = parseInt(long[1], 16)
    return { r: (num >> 16) & 255, g: (num >> 8) & 255, b: num & 255 }
  }
  const rgb = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/i.exec(value)
  if (rgb) return { r: Number(rgb[1]), g: Number(rgb[2]), b: Number(rgb[3]) }
  return fallback
}

function toHex({ r, g, b }: Rgb): string {
  const channel = (v: number) =>
    Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, '0')
  return `#${channel(r)}${channel(g)}${channel(b)}`
}

function mix(a: string, b: string, t: number): string {
  const ca = parseColor(a)
  const cb = parseColor(b)
  return toHex({
    r: ca.r + (cb.r - ca.r) * t,
    g: ca.g + (cb.g - ca.g) * t,
    b: ca.b + (cb.b - ca.b) * t,
  })
}

function withAlpha(color: string, alpha: number): string {
  const c = parseColor(color)
  return `rgba(${Math.round(c.r)}, ${Math.round(c.g)}, ${Math.round(c.b)}, ${alpha})`
}

function rgbToHsl({ r, g, b }: Rgb): [number, number, number] {
  const rn = r / 255
  const gn = g / 255
  const bn = b / 255
  const max = Math.max(rn, gn, bn)
  const min = Math.min(rn, gn, bn)
  const l = (max + min) / 2
  if (max === min) return [0, 0, l]
  const d = max - min
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min)
  let h = 0
  if (max === rn) h = (gn - bn) / d + (gn < bn ? 6 : 0)
  else if (max === gn) h = (bn - rn) / d + 2
  else h = (rn - gn) / d + 4
  return [h * 60, s, l]
}

interface ChartTokens {
  font: string
  primary: string
  tertiary: string
  secondary: string
  surface: string
  surfaceLow: string
  surfaceContainer: string
  surfaceContainerHigh: string
  onSurface: string
  onSurfaceVariant: string
  outlineVariant: string
  dark: boolean
  palette: string[]
}

function chartTokens(): ChartTokens {
  const primary = cssVar('--wl-primary', '#006A6B')
  const tertiary = cssVar('--wl-tertiary', '#795A30')
  const secondary = cssVar('--wl-secondary', '#4B6462')
  const surface = cssVar('--wl-surface', '#FFFFFF')
  const surfaceLow = cssVar('--wl-surface-container-low', '#F0F5F3')
  const surfaceContainer = cssVar('--wl-surface-container', '#E9F0EE')
  const surfaceContainerHigh = cssVar('--wl-surface-container-high', '#E2EAE7')
  const onSurface = cssVar('--wl-on-surface', '#192522')
  const onSurfaceVariant = cssVar('--wl-on-surface-variant', '#51625C')
  const outlineVariant = cssVar('--wl-outline-variant', '#D6DFD9')
  const dark = document.documentElement.getAttribute('data-tone') === 'dark'
  const [, saturation] = rgbToHsl(parseColor(primary))
  const curated = dark
    ? ['#48D6CB', '#FDBA74', '#A5B4FC', '#F9A8D4', '#86EFAC', '#7DD3FC', '#C4B5FD', '#FCD34D']
    : ['#0F766E', '#C2410C', '#4F46E5', '#BE185D', '#15803D', '#0369A1', '#7C3AED', '#B45309']
  // Anchored palettes use the theme primary as the first series colour while
  // keeping the remaining categorical hues distinct; achromatic palettes fall
  // back to the curated set so charts never turn into flat greys.
  const palette = saturation < 0.08 ? curated : [primary, ...curated.slice(1)]
  return {
    font: '"ChillRound", ui-rounded, system-ui, -apple-system, "PingFang SC", "Noto Sans SC", sans-serif',
    primary,
    tertiary,
    secondary,
    surface,
    surfaceLow,
    surfaceContainer,
    surfaceContainerHigh,
    onSurface,
    onSurfaceVariant,
    outlineVariant,
    dark,
    palette,
  }
}

function gradient(from: string, to: string, horizontal: boolean) {
  return {
    type: 'linear',
    x: 0,
    y: 0,
    x2: horizontal ? 1 : 0,
    y2: horizontal ? 0 : 1,
    colorStops: [
      { offset: 0, color: from },
      { offset: 1, color: to },
    ],
  }
}

function isValueAxis(axis: any): boolean {
  return Boolean(axis && (axis.type === 'value' || axis.type === 'time' || axis.type === 'log'))
}

function styleAxis(axis: any, tokens: ChartTokens): any {
  if (!axis) return axis
  if (Array.isArray(axis)) return axis.map((item) => styleAxis(item, tokens))
  const valueAxis = isValueAxis(axis)
  return {
    ...axis,
    axisLine: { show: false, lineStyle: { color: tokens.outlineVariant }, ...(axis.axisLine || {}) },
    axisTick: { show: false, ...(axis.axisTick || {}) },
    axisLabel: {
      color: tokens.onSurfaceVariant,
      fontSize: 11,
      fontFamily: tokens.font,
      margin: 10,
      ...(axis.axisLabel || {}),
    },
    splitLine: valueAxis
      ? {
          show: true,
          lineStyle: { color: tokens.outlineVariant, type: 'dashed', opacity: 0.7, width: 1 },
          ...(axis.splitLine || {}),
        }
      : { show: false, ...(axis.splitLine || {}) },
    splitArea: { show: Boolean(axis.splitArea?.show), ...(axis.splitArea || {}) },
    nameTextStyle: { color: tokens.onSurfaceVariant, ...(axis.nameTextStyle || {}) },
  }
}

function styleSeries(series: any, index: number, raw: Record<string, any>, tokens: ChartTokens): any {
  const type = series.type || 'bar'
  const color = tokens.palette[index % tokens.palette.length]
  const rawSeries = Array.isArray(raw.series) ? raw.series : []
  const singleSeries = rawSeries.length === 1
  const horizontal =
    Boolean(raw.yAxis && raw.yAxis.type === 'category') && !Boolean(raw.xAxis && raw.xAxis.type === 'category')

  if (type === 'bar') {
    const radius = series.itemStyle?.borderRadius ?? 8
    const fill = gradient(color, mix(color, tokens.surface, tokens.dark ? 0.18 : 0.28), horizontal)
    const next: any = {
      ...series,
      barMaxWidth: series.barMaxWidth ?? 22,
      itemStyle: {
        color: fill,
        borderRadius: radius,
        ...(series.itemStyle || {}),
      },
      emphasis: {
        focus: 'series',
        itemStyle: { shadowBlur: 14, shadowColor: withAlpha(color, 0.32), shadowOffsetY: 2 },
        ...(series.emphasis || {}),
      },
    }
    if (series.itemStyle?.color !== undefined) next.itemStyle.color = series.itemStyle.color
    if (singleSeries && series.showBackground === undefined) {
      next.showBackground = true
      next.backgroundStyle = {
        color: tokens.surfaceContainer,
        borderRadius: radius,
        ...(series.backgroundStyle || {}),
      }
    }
    return next
  }

  if (type === 'line') {
    return {
      ...series,
      smooth: series.smooth ?? true,
      symbol: series.symbol ?? 'circle',
      symbolSize: series.symbolSize ?? 6,
      lineStyle: { width: 2.5, color, ...(series.lineStyle || {}) },
      itemStyle: { color, borderColor: tokens.surface, borderWidth: 2, ...(series.itemStyle || {}) },
      emphasis: { focus: 'series', ...(series.emphasis || {}) },
    }
  }

  if (type === 'pie') {
    return {
      ...series,
      padAngle: series.padAngle ?? 2,
      itemStyle: {
        borderRadius: 8,
        borderColor: tokens.surface,
        borderWidth: 3,
        ...(series.itemStyle || {}),
      },
      label: {
        color: tokens.onSurfaceVariant,
        fontSize: 11,
        fontFamily: tokens.font,
        ...(series.label || {}),
      },
      labelLine: {
        lineStyle: { color: tokens.outlineVariant },
        ...(series.labelLine || {}),
      },
      emphasis: {
        scaleSize: 4,
        ...(series.emphasis || {}),
      },
    }
  }

  if (type === 'heatmap') {
    return {
      ...series,
      itemStyle: {
        borderRadius: 8,
        borderColor: tokens.surface,
        borderWidth: 3,
        ...(series.itemStyle || {}),
      },
      emphasis: {
        itemStyle: { shadowBlur: 14, shadowColor: withAlpha(color, 0.4) },
        ...(series.emphasis || {}),
      },
    }
  }

  if (type === 'treemap') {
    const levels = (series.levels || [{}, {}]).map((level: any, levelIndex: number) => ({
      ...level,
      itemStyle: {
        borderRadius: levelIndex === 0 ? 10 : 6,
        borderColor: tokens.surface,
        borderWidth: 2,
        gapWidth: 2,
        ...(level.itemStyle || {}),
      },
      upperLabel: {
        color: tokens.onSurfaceVariant,
        ...(level.upperLabel || {}),
      },
    }))
    return {
      ...series,
      itemStyle: {
        borderRadius: 8,
        borderColor: tokens.surface,
        borderWidth: 2,
        gapWidth: 2,
        ...(series.itemStyle || {}),
      },
      label: {
        fontSize: 11,
        fontFamily: tokens.font,
        color: '#FFFFFF',
        ...(series.label || {}),
      },
      levels,
      emphasis: { itemStyle: { shadowBlur: 16, shadowColor: withAlpha(color, 0.35) }, ...(series.emphasis || {}) },
    }
  }

  if (type === 'sunburst') {
    return {
      ...series,
      itemStyle: {
        borderRadius: 6,
        borderColor: tokens.surface,
        borderWidth: 2,
        ...(series.itemStyle || {}),
      },
      label: {
        fontSize: 10,
        fontFamily: tokens.font,
        color: '#FFFFFF',
        ...(series.label || {}),
      },
      emphasis: { focus: 'ancestor', ...(series.emphasis || {}) },
    }
  }

  return series
}

function buildOption(raw: Record<string, any>): Record<string, any> {
  const tokens = chartTokens()
  const rawSeries = Array.isArray(raw.series) ? raw.series : raw.series ? [raw.series] : []
  const series = rawSeries.map((item: any, index: number) => styleSeries(item, index, raw, tokens))

  const base: Record<string, any> = {
    color: tokens.palette,
    backgroundColor: 'transparent',
    textStyle: { fontFamily: tokens.font, color: tokens.onSurfaceVariant, fontSize: 12 },
    animationDuration: 700,
    animationEasing: 'cubicOut',
    animationDurationUpdate: 350,
    grid: { left: 14, right: 18, top: 24, bottom: 12, containLabel: true, ...(raw.grid || {}) },
    tooltip: {
      confine: true,
      backgroundColor: tokens.surfaceContainerHigh,
      borderColor: tokens.outlineVariant,
      borderWidth: 1,
      padding: [10, 12],
      extraCssText: `border-radius:14px;box-shadow:0 12px 30px ${withAlpha('#000000', tokens.dark ? 0.45 : 0.14)};backdrop-filter:blur(8px);`,
      axisPointer: {
        lineStyle: { color: tokens.outlineVariant, type: 'dashed' },
        shadowStyle: { color: withAlpha(tokens.primary, 0.08) },
      },
      ...(raw.tooltip || {}),
      textStyle: {
        color: tokens.onSurface,
        fontSize: 12,
        fontFamily: tokens.font,
        ...((raw.tooltip && raw.tooltip.textStyle) || {}),
      },
    },
  }

  if (raw.legend) {
    base.legend = {
      icon: 'roundRect',
      itemWidth: 10,
      itemHeight: 10,
      itemGap: 16,
      textStyle: { color: tokens.onSurfaceVariant, fontSize: 11, fontFamily: tokens.font },
      pageTextStyle: { color: tokens.onSurfaceVariant, fontSize: 11 },
      pageIconColor: tokens.primary,
      pageIconInactiveColor: tokens.outlineVariant,
      ...raw.legend,
    }
  }

  if (raw.title) {
    base.title = {
      textStyle: { color: tokens.onSurface, fontFamily: tokens.font, fontSize: 14 },
      subtextStyle: { color: tokens.onSurfaceVariant, fontFamily: tokens.font, fontSize: 11 },
      ...raw.title,
    }
  }

  if (raw.xAxis !== undefined) base.xAxis = styleAxis(raw.xAxis, tokens)
  if (raw.yAxis !== undefined) base.yAxis = styleAxis(raw.yAxis, tokens)

  const merged: Record<string, any> = {
    ...raw,
    ...base,
    textStyle: { ...base.textStyle, ...(raw.textStyle || {}) },
    series,
  }
  delete merged.legend_placeholder
  return merged
}

function render() {
  if (!el.value) return
  if (el.value.clientWidth === 0 || el.value.clientHeight === 0) return
  if (!chart) chart = echarts.init(el.value)
  chart.setOption(buildOption(props.option || {}), true)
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
