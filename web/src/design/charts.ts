// Shared chart defaults; components own rendering, this module owns styling.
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

function textOnFill(color: string): string {
  const { r, g, b } = parseColor(color)
  const channels = [r, g, b].map((value) => value / 255).map((value) => value <= .04045 ? value / 12.92 : ((value + .055) / 1.055) ** 2.4)
  const luminance = .2126 * channels[0] + .7152 * channels[1] + .0722 * channels[2]
  // Saturated mid-tone colors (e.g. royal blue #257de0, orange #f47230, red #ec4647)
  // read far more clearly with crisp white text than dark black ink at 11-12px.
  return luminance > 0.35 ? '#000000' : '#ffffff'
}
function categoricalData(data: any[], tokens: ChartTokens, inherited?: string, isTreemap = false): any[] {
  return data.map((item, index) => {
    if (!item || typeof item !== 'object' || Array.isArray(item)) return item
    const color = typeof item.itemStyle?.color === 'string' ? item.itemStyle.color : inherited || tokens.palette[index] || tokens.onSurfaceVariant
    const fg = textOnFill(color)
    const labelExtra = fg === '#ffffff'
      ? { color: fg, textShadowColor: 'rgba(0, 0, 0, 0.28)', textShadowBlur: 3, textShadowOffsetY: 1 }
      : { color: fg }
    return { ...item, itemStyle: { ...(item.itemStyle || {}), color },
      label: { ...labelExtra, ...(item.label || {}) },
      upperLabel: isTreemap
        ? { color: tokens.onSurface, ...(item.upperLabel || {}) }
        : { color: fg, ...(item.upperLabel || {}) },
      children: Array.isArray(item.children) ? categoricalData(item.children, tokens, color, isTreemap) : undefined,
    }
  })
}

export interface ChartTokens {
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

export function chartTokens(): ChartTokens {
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
  const curated = dark
    ? ['#338ced', '#e76624', '#00a888', '#d28e05', '#e24d8b', '#0aac23', '#9887ef', '#eb6263']
    : ['#257de0', '#f47230', '#00b894', '#f2a600', '#ee7fac', '#008a17', '#6a4ce2', '#ec4647']
  // Fixed identity slots, independent of the current theme or series rank.
  // Light slots with < 3:1 contrast are accompanied by the card's data table.
  const palette = curated.map((fallback, index) => cssVar(`--wl-chart-series-${index + 1}`, fallback))
  const font = cssVar(
    '--wl-font',
    '"ChillRound", ui-rounded, system-ui, -apple-system, "PingFang SC", "Noto Sans SC", sans-serif',
  )
  return {
    font,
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
          lineStyle: { color: tokens.outlineVariant, type: 'solid', opacity: 0.7, width: 1 },
          ...(axis.splitLine || {}),
        }
      : { show: false, ...(axis.splitLine || {}) },
    splitArea: { show: Boolean(axis.splitArea?.show), ...(axis.splitArea || {}) },
    nameTextStyle: { color: tokens.onSurfaceVariant, ...(axis.nameTextStyle || {}) },
  }
}

function styleSeries(series: any, index: number, raw: Record<string, any>, tokens: ChartTokens): any {
  const type = series.type || 'bar'
  const rawSeries = Array.isArray(raw.series) ? raw.series : []
  const singleSeries = rawSeries.length === 1
  const color = singleSeries ? tokens.primary : tokens.palette[index] || tokens.onSurfaceVariant
  const horizontal =
    Boolean(raw.yAxis && raw.yAxis.type === 'category') && !Boolean(raw.xAxis && raw.xAxis.type === 'category')

  if (type === 'bar') {
    const radius = series.itemStyle?.borderRadius ?? (horizontal ? [0, 4, 4, 0] : [4, 4, 0, 0])
    const fill = gradient(color, mix(color, tokens.surface, tokens.dark ? 0.18 : 0.28), horizontal)
    const next: any = {
      ...series,
      barMaxWidth: typeof series.barMaxWidth === 'number' ? Math.min(series.barMaxWidth, 24) : 22,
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
      symbolSize: series.symbolSize ?? 8,
      lineStyle: { width: 2, color, ...(series.lineStyle || {}) },
      itemStyle: { color, borderColor: tokens.surface, borderWidth: 2, ...(series.itemStyle || {}) },
      emphasis: { focus: 'series', ...(series.emphasis || {}) },
    }
  }

  if (type === 'pie') {
    return {
      ...series,
      data: Array.isArray(series.data) ? categoricalData(series.data, tokens) : series.data,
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
        color: tokens.onSurface,
        fontSize: 12,
        fontWeight: 600,
        fontFamily: tokens.font,
        padding: [0, 6],
        ...(level.upperLabel || {}),
      },
    }))
    return {
      ...series,
      data: Array.isArray(series.data) ? categoricalData(series.data, tokens, undefined, true) : series.data,
      itemStyle: {
        borderRadius: 8,
        borderColor: tokens.surface,
        borderWidth: 2,
        gapWidth: 2,
        ...(series.itemStyle || {}),
      },
      label: {
        fontSize: 12,
        fontWeight: 500,
        fontFamily: tokens.font,
        color: '#FFFFFF',
        overflow: 'truncate',
        ...(series.label || {}),
      },
      levels,
      emphasis: { itemStyle: { shadowBlur: 16, shadowColor: withAlpha(color, 0.35) }, ...(series.emphasis || {}) },
    }
  }

  if (type === 'sunburst') {
    return {
      ...series,
      data: Array.isArray(series.data) ? categoricalData(series.data, tokens) : series.data,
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

export function buildChartOption(raw: Record<string, any>, tokens = chartTokens()): Record<string, any> {
  const rawSeries = Array.isArray(raw.series) ? raw.series : raw.series ? [raw.series] : []
  const series = rawSeries.map((item: any, index: number) => styleSeries(item, index, raw, tokens))

  const base: Record<string, any> = {
    color: tokens.palette,
    backgroundColor: 'transparent',
    textStyle: { fontFamily: tokens.font, color: tokens.onSurfaceVariant, fontSize: 12 },
    animationDuration: parseFloat(cssVar('--wl-dur-component', '220ms')),
    animationEasing: 'cubicOut',
    animationDurationUpdate: parseFloat(cssVar('--wl-dur-fast', '160ms')),
    grid: { left: 14, right: 18, top: 24, bottom: 12, containLabel: true, ...(raw.grid || {}) },
    tooltip: {
      confine: true,
      backgroundColor: tokens.surfaceContainerHigh,
      borderColor: tokens.outlineVariant,
      borderWidth: 1,
      padding: [10, 12],
      borderRadius: 14,
      axisPointer: {
        lineStyle: { color: tokens.outlineVariant, type: 'dashed' },
        shadowStyle: { color: withAlpha(tokens.primary, 0.08) },
      },
      ...(raw.tooltip || {}),
      // Names originate in uploaded binaries: never interpolate them into HTML.
      renderMode: 'richText',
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
      ...raw.title,
      textStyle: {
        color: tokens.onSurface,
        fontFamily: tokens.font,
        fontSize: 14,
        ...(raw.title.textStyle || {}),
      },
      subtextStyle: {
        color: tokens.onSurfaceVariant,
        fontFamily: tokens.font,
        fontSize: 11,
        ...(raw.title.subtextStyle || {}),
      },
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
