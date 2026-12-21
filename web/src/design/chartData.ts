import { t } from '../i18n'

export interface ChartDataRow { series: string; label: string; value: number | string | null }

// The table reads the very same option as the plot, including hidden zero values.
export function chartDataRows(option: Record<string, any>): ChartDataRow[] {
  const rows: ChartDataRow[] = []
  const series = Array.isArray(option.series) ? option.series : option.series ? [option.series] : []
  const xAxis = Array.isArray(option.xAxis) ? option.xAxis[0] : option.xAxis
  const yAxis = Array.isArray(option.yAxis) ? option.yAxis[0] : option.yAxis
  const categories = yAxis?.type === 'category' ? yAxis.data || [] : xAxis?.data || []
  function valueOf(value: unknown): number | string | null {
    if (typeof value === 'number' || typeof value === 'string') return value
    if (Array.isArray(value)) return valueOf(value.at(-1))
    return null
  }
  for (const [seriesIndex, entry] of series.entries()) {
    function walk(data: any[], prefix = '') {
      for (const [index, item] of data.entries()) {
        const object = item !== null && typeof item === 'object' && !Array.isArray(item) ? item : undefined
        const tuple = Array.isArray(item) ? item : Array.isArray(object?.value) ? object.value : undefined
        const label = entry.type === 'heatmap' && tuple
          ? `${yAxis?.data?.[tuple[1]] ?? tuple[1]} / ${xAxis?.data?.[tuple[0]] ?? tuple[0]}`
          : String(object?.name ?? categories[index] ?? index + 1)
        const path = prefix ? `${prefix} › ${label}` : label
        rows.push({ series: entry.name || t(`系列 ${seriesIndex + 1}`, `Series ${seriesIndex + 1}`), label: path, value: valueOf(object ? object.value : item) })
        if (Array.isArray(object?.children)) walk(object.children, path)
      }
    }
    if (Array.isArray(entry.data)) walk(entry.data)
  }
  return rows
}
