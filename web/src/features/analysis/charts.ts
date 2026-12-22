import type { AnalysisReport, Artifact, CatalogResponse, ManifestTarget, WasmSection } from '../../api/types'
import { chartTokens, type ChartTokens } from '../../design/charts'
import { formatBytes, shortHash } from '../../utils/format'
import { t } from '../../i18n'

export type ChartOption = Record<string, any>
interface Part { name: string; value: number; itemStyle?: { color: string }; children?: Part[] }

function disambiguateLabels<T>(items: T[], baseLabel: (item: T) => string, fallbackHash: (item: T) => string): string[] {
  const bases = items.map(baseLabel)
  const counts = new Map<string, number>()
  for (const label of bases) counts.set(label, (counts.get(label) || 0) + 1)
  return items.map((item, index) => {
    const base = bases[index]
    if (!base) return shortHash(fallbackHash(item), 12)
    return (counts.get(base) || 0) > 1 ? `${base} · ${shortHash(fallbackHash(item), 6)}` : base
  })
}

export function createManifestArtifactChart(
  artifacts: { sha256: string; sizeBytes: number }[],
  targets: ManifestTarget[] = [],
): ChartOption {
  const labelsBySha = new Map<string, string[]>()
  for (const target of targets) {
    const label = target.label && target.label.toLowerCase() !== target.format.toLowerCase()
      ? `${target.format} · ${target.label}`
      : target.format
    for (const variant of target.variants || []) {
      const existing = labelsBySha.get(variant.sha256) || []
      if (!existing.includes(label)) existing.push(label)
      labelsBySha.set(variant.sha256, existing)
    }
  }
  const sorted = [...artifacts].sort((a, b) => b.sizeBytes - a.sizeBytes)
  const names = disambiguateLabels(
    sorted,
    (artifact) => (labelsBySha.get(artifact.sha256) || []).join(' / '),
    (artifact) => artifact.sha256,
  )
  return horizontalBars(sorted.map((artifact, index) => ({ name: names[index], value: artifact.sizeBytes })))
}

export function horizontalBars(rows: { name: string; value: number }[], bytes = true): ChartOption {
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => bytes ? formatBytes(value) : String(value) },
    grid: { left: 8, right: 24, top: 10, bottom: 10, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => bytes ? formatBytes(value) : String(value) }, splitNumber: 3 },
    yAxis: { type: 'category', inverse: true, data: rows.map((row) => row.name), axisLabel: { width: 120, overflow: 'truncate' } },
    series: [{ type: 'bar', barMaxWidth: 18, data: rows.map((row) => row.value) }],
  }
}

function donut(parts: Part[], total: number, bytes: boolean, tokens: ChartTokens): ChartOption {
  const value = bytes ? formatBytes(total) : String(total)
  const label = bytes ? t('总大小', 'Total size') : t('件产物', 'artifacts')
  return {
    tooltip: { trigger: 'item', formatter: (params: any) => `${params.name}\n${bytes ? formatBytes(params.value) : params.value} · ${params.percent}%` },
    legend: { type: 'scroll', bottom: 0, left: 'center' },
    title: {
      text: `{total|${value}}\n{label|${label}}`,
      left: 'center',
      top: '43%',
      padding: 0,
      textVerticalAlign: 'middle',
      textStyle: {
        rich: {
          total: {
            fontSize: 22,
            lineHeight: 28,
            fontWeight: 600,
            color: tokens.onSurface,
            fontFamily: tokens.font,
            align: 'center',
          },
          label: {
            fontSize: 11,
            lineHeight: 16,
            color: tokens.onSurfaceVariant,
            fontFamily: tokens.font,
            align: 'center',
            padding: [2, 0, 0, 0],
          },
        },
      },
    },
    series: [{ type: 'pie', radius: ['54%', '76%'], center: ['50%', '43%'], label: { show: false }, labelLine: { show: false }, data: parts }],
  }
}

const SECTION_FAMILIES = ['code', 'data', 'custom', 'type', 'import', 'export', 'function', '其他 Sections']
function sectionFamily(section: WasmSection): number {
  if (section.id === 0) return 2
  const index = SECTION_FAMILIES.indexOf(section.name.toLowerCase())
  return index < 0 ? 7 : index
}

export function sectionComposition(sections: WasmSection[], fileSize: number, tokens: ChartTokens) {
  const names = ['code', 'data', 'custom', 'type', 'imports / exports', t('其他（含文件头）', 'Other (incl. header)')]
  const values = Array(names.length).fill(0) as number[]
  for (const section of sections) {
    const family = sectionFamily(section)
    const index = family < 4 ? family : family < 6 ? 4 : 5
    values[index] += section.sizeBytes
  }
  const sectionBytes = values.reduce((sum, value) => sum + value, 0)
  const overlapping = sectionBytes > fileSize
  if (!overlapping) values[5] += Math.max(0, fileSize - sectionBytes)
  else names[5] = t('其他段记录', 'Other section records')
  const parts = names.map((name, index) => ({ name, value: values[index], itemStyle: { color: tokens.palette[index] } })).filter((part) => part.value > 0)
  return { parts, overlapping, option: overlapping ? horizontalBars(parts) : donut(parts, fileSize, true, tokens) }
}

export function createWasmCharts(report: AnalysisReport, tokens = chartTokens()) {
  const sections = report.wasm.sections || []
  const sorted = [...sections].sort((a, b) => b.sizeBytes - a.sizeBytes)
  const functions = report.size.topFunctions?.length
    ? report.size.topFunctions.map((fn) => ({ ...fn, sizeBytes: fn.bytes }))
    : [...(report.wasm.functions || [])]
  functions.sort((a, b) => b.sizeBytes - a.sizeBytes)
  const composition = sectionComposition(sections, report.wasm.fileSize, tokens)
  const fnParts = functions.slice(0, 10).map((fn) => ({ name: `${fn.name} #${fn.index}`, value: fn.sizeBytes }))
  const fnBytes = fnParts.reduce((sum, part) => sum + part.value, 0)
  // Eight fixed families keep identity stable; unknown/component-specific
  // sections share one named family rather than cycling a ninth hue.
  const tree: Part[] = SECTION_FAMILIES.flatMap((name, index) => {
    const members = sections.filter((section) => sectionFamily(section) === index)
    if (!members.length) return []
    const value = members.reduce((sum, section) => sum + section.sizeBytes, 0)
    let children: Part[] | undefined = members.length > 1 || index === 7
      ? members.map((section) => ({ name: `${section.name} @0x${section.offset.toString(16)}`, value: section.sizeBytes })) : undefined
    if (index === 0 && members.length === 1 && fnBytes <= value) {
      children = [...fnParts]
      if (fnBytes < value) children.push({ name: t('其他函数及段开销', 'Other functions & section overhead'), value: value - fnBytes })
    }
    const label = index === 7 ? t('其他 Sections', 'Other sections') : name
    return [{ name: label, value, children, itemStyle: { color: tokens.palette[index] } }]
  })
  const artifactRows = [...report.artifacts].sort((a, b) => b.sizeBytes - a.sizeBytes).slice(0, 16)
  return {
    overlapping: composition.overlapping,
    sectionPie: composition.option,
    sectionBar: horizontalBars(sorted.slice(0, 12).map((section) => ({ name: section.name, value: section.sizeBytes }))),
    functionBar: horizontalBars(functions.slice(0, 15).map((fn) => ({ name: `${fn.name} #${fn.index}`, value: fn.sizeBytes }))),
    treemap: { tooltip: { formatter: (params: any) => `${params.name}\n${formatBytes(params.value)}` }, series: [{ type: 'treemap', roam: false, nodeClick: false, breadcrumb: { show: false }, upperLabel: { show: true, height: 24 }, data: tree }] } as ChartOption,
    sunburst: { tooltip: { formatter: (params: any) => `${params.name}\n${formatBytes(params.value)}` }, series: [{ type: 'sunburst', nodeClick: false, radius: ['14%', '88%'], label: { minAngle: 16 }, data: tree }] } as ChartOption,
    artifactBar: {
      tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
      legend: { bottom: 0, left: 'center' }, grid: { left: 8, right: 24, top: 10, bottom: 44, containLabel: true },
      xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) } },
      yAxis: { type: 'category', inverse: true, data: artifactRows.map((item) => `${item.format} · ${item.target || '—'} · ${shortHash(item.profileId, 6)}`), axisLabel: { width: 130, overflow: 'truncate' } },
      series: [
        { name: t('产物大小', 'Artifact size'), type: 'bar', barMaxWidth: 14, itemStyle: { color: tokens.palette[0] }, data: artifactRows.map((item) => item.sizeBytes) },
        { name: t('输入 Wasm', 'Input Wasm'), type: 'bar', barMaxWidth: 14, itemStyle: { color: tokens.palette[1] }, data: artifactRows.map(() => report.wasm.fileSize) },
      ],
    } as ChartOption,
  }
}

export function createDashboardCharts(catalog: CatalogResponse | null, artifacts: Artifact[], tokens = chartTokens()) {
  const entries = catalog?.matrix || []
  const generations = [...new Set(entries.map((entry) => entry.generation))].sort((a, b) => a - b)
  const backends = ['CRANELIFT', 'PULLEY'].filter((backend) => entries.some((entry) => entry.profile.artifactBackend === backend))
  const formats = ['CWASM', 'PWASM', 'RAW_WASM']
  const parts = formats.map((name, index) => ({ name, value: artifacts.filter((artifact) => artifact.format === name).length, itemStyle: { color: tokens.palette[index] } })).filter((part) => part.value > 0)
  const top = [...artifacts].sort((a, b) => b.sizeBytes - a.sizeBytes).slice(0, 12)
  const topNames = disambiguateLabels(
    top,
    (artifact) => [artifact.format, artifact.normalizedTarget || artifact.backend].filter(Boolean).join(' · '),
    (artifact) => artifact.sha256,
  )
  return {
    profiles: {
      tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } }, legend: { bottom: 0, left: 'center' },
      grid: { left: 8, right: 16, top: 20, bottom: 44, containLabel: true }, xAxis: { type: 'category', data: generations.map((generation) => `G${generation}`) }, yAxis: { type: 'value', minInterval: 1 },
      series: backends.map((backend) => ({ name: backend, type: 'bar', barMaxWidth: 22,
        itemStyle: { color: tokens.palette[['CRANELIFT', 'PULLEY'].indexOf(backend)] },
        data: generations.map((generation) => entries.filter((entry) => entry.generation === generation && entry.profile.artifactBackend === backend).length),
      })),
    } as ChartOption,
    formats: donut(parts, artifacts.length, false, tokens),
    sizes: horizontalBars(top.map((artifact, index) => ({ name: topNames[index], value: artifact.sizeBytes }))),
  }
}
