import { beforeEach, describe, expect, it } from 'vitest'
import type { AnalysisReport, Artifact, ManifestTarget } from '../../api/types'
import { setLocale } from '../../i18n'
import { chartTokens, buildChartOption } from '../../design/charts'
import { chartDataRows } from '../../design/chartData'
import { createDashboardCharts, createManifestArtifactChart, createWasmCharts, sectionComposition } from './charts'

beforeEach(() => setLocale('zh'))

function report(): AnalysisReport {
  const sections = [{ id: 10, name: 'code', offset: 20, sizeBytes: 300, percentage: 30, itemCount: 1 }, { id: 1, name: 'type', offset: 8, sizeBytes: 50, percentage: 5, itemCount: 1 }]
  const fn = { index: 0, name: 'fixed-function', bytes: 200, percentage: 20, instructionCount: 12 }
  return {
    wasm: { sha256: 'a'.repeat(64), fileSize: 1000, kind: 'core module', encoding: 'module', version: 1, valid: true,
      functionCount: 1, typeCount: 1, memoryCount: 0, tableCount: 0, globalCount: 0, dataSegmentCount: 0,
      codeBytes: 300, dataBytes: 0, nameSectionBytes: 0, sections, functions: [{ ...fn, sizeBytes: fn.bytes }],
      imports: [], exports: [], customSections: [], features: [], strings: [],
    },
    size: { totalBytes: 1000, sectionBytes: 350, codeBytes: 300, dataBytes: 0, customSectionBytes: 0, nameSectionBytes: 0,
      sections: sections.map((section) => ({ ...section, bytes: section.sizeBytes })), topSections: [], functions: [fn], topFunctions: [fn],
    }, artifacts: [],
  }
}
describe('analysis chart data', () => {
  it('reads the real bytes field from size function reports', () => {
    const charts = createWasmCharts(report())
    expect(charts.functionBar.series[0].data).toEqual([200])
    expect(charts.sectionBar.series[0].data).toEqual([300, 50])
    expect(charts.treemap.series[0].data[0].children.map((item: { value: number }) => item.value)).toEqual([200, 100])
  })
  it('includes every byte in non-overlapping file composition', () => {
    const value = report()
    const result = sectionComposition(value.wasm.sections, value.wasm.fileSize, chartTokens())
    expect(result.overlapping).toBe(false)
    expect(result.parts.reduce((sum, part) => sum + part.value, 0)).toBe(1000)
    expect(result.parts.length <= 6).toBe(true)
  })
  it('does not present overlapping records as a file percentage', () => {
    const result = sectionComposition([{ id: 1, name: 'component-module', offset: 8, sizeBytes: 200, percentage: 200 }], 100, chartTokens())
    expect(result.overlapping).toBe(true)
    expect(result.option.series[0].type).toBe('bar')
  })
  it('keeps section family colors when another family disappears', () => {
    const full = report()
    const other = report(); other.wasm.sections = other.wasm.sections.filter((section) => section.name !== 'code')
    const color = (value: AnalysisReport) => createWasmCharts(value).treemap.series[0].data.find((part: { name: string }) => part.name === 'type').itemStyle.color
    expect(color(full)).toBe(color(other))
  })
  it('sorts largest artifacts and labels them by format/target instead of raw hashes', () => {
    const artifacts: Artifact[] = [
      { sha256: 'aaaa11112222', format: 'CWASM', normalizedTarget: 'aarch64-linux', sizeBytes: 1, createdAt: '' },
      { sha256: 'bbbb33334444', format: 'PWASM', normalizedTarget: 'pulley64', sizeBytes: 200, createdAt: '' },
    ]
    const chart = createDashboardCharts(null, artifacts).sizes
    expect(chart.series[0].data).toEqual([200, 1])
    expect(chart.yAxis.data).toEqual(['PWASM · pulley64', 'CWASM · aarch64-linux'])
  })
  it('labels manifest artifact size bars from target metadata and only appends short hash on collisions', () => {
    const targets: ManifestTarget[] = [
      { format: 'CWASM', label: 'aarch64-linux', variants: [
        { aotCompatibilityProfileIds: ['p1'], sha256: 'd47adbefa8801111', sizeBytes: 4096, compatible: true },
        { aotCompatibilityProfileIds: ['p2'], sha256: '8b3d2deace392222', sizeBytes: 2048, compatible: true },
      ] },
      { format: 'RAW_WASM', label: 'raw_wasm', variants: [
        { aotCompatibilityProfileIds: [], sha256: '74a1b7e047703333', sizeBytes: 1024, compatible: true },
      ] },
    ]
    const chart = createManifestArtifactChart([
      { sha256: '74a1b7e047703333', sizeBytes: 1024 },
      { sha256: 'd47adbefa8801111', sizeBytes: 4096 },
      { sha256: '8b3d2deace392222', sizeBytes: 2048 },
    ], targets)
    expect(chart.series[0].data).toEqual([4096, 2048, 1024])
    expect(chart.yAxis.data).toEqual(['CWASM · aarch64-linux · d47adb…', 'CWASM · aarch64-linux · 8b3d2d…', 'RAW_WASM'])
  })
  it('uses rich text tooltips and contrast-aware text on colored fills', () => {
    const result = buildChartOption({ series: [{ type: 'pie', data: [{ name: '<img src=x>', value: 12, itemStyle: { color: '#f2a600' } }] }], tooltip: {} })
    expect(result.tooltip.renderMode).toBe('richText')
    expect(result.series[0].data[0].label.color).toBe('#000000')
    expect(result.series[0].data[0].name).toBe('<img src=x>')
  })
  it('centers donut summary text on the pie ring without double horizontal offset', () => {
    const donutOption = createWasmCharts(report()).sectionPie
    expect(donutOption.title.left).toBe('center')
    expect(donutOption.title.textAlign).toBeUndefined()
    expect(donutOption.title.top).toBe(donutOption.series[0].center[1])
    expect(donutOption.title.textVerticalAlign).toBe('middle')
    expect(donutOption.title.padding).toBe(0)
    const built = buildChartOption({ title: { text: 'Summary', textStyle: { fontSize: 20 } }, series: [] })
    expect(built.title.textStyle.fontSize).toBe(20)
    expect(built.title.textStyle.color).toBeTruthy()
    expect(built.title.textStyle.fontFamily).toBeTruthy()
  })
  it('exposes heatmap coordinates and hierarchical values through a table', () => {
    const heatmap = chartDataRows({ xAxis: { data: ['target'] }, yAxis: { data: ['profile'] }, series: [{ type: 'heatmap', data: [{ value: [0, 0, 1] }] }] })
    expect(heatmap[0]).toEqual({ series: '系列 1', label: 'profile / target', value: 1 })
    const tree = chartDataRows({ series: [{ type: 'treemap', data: [{ name: 'code', value: 12, children: [{ name: 'function', value: 8 }] }] }] })
    expect(tree.map((row) => row.label)).toEqual(['code', 'code › function'])
  })
})
