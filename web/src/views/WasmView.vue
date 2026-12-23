<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  WlBadge, WlButton, WlChartCard, WlDialog, WlEmptyState, WlErrorState, WlFileDropzone,
  WlInput, WlKpiCard, WlPageHeader, WlSelect, WlSkeleton, WlTable, WlVerticalTabs,
  type TableColumn, type VerticalTabItem,
} from '../components/ui'
import { api } from '../api/services'
import type { FunctionDisassembly, ModuleDisassembly, WasmCustomSection, WasmDiffReport } from '../api/types'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useTabQuery } from '../composables/useTabQuery'
import { useWasmAnalysis } from '../features/analysis/useWasmAnalysis'
import { useClipboard } from '../composables/useClipboard'
import { useHandoffStore } from '../stores/handoff'
import { useToastStore } from '../stores/toast'
import { backendVariant, formatVariant, targetTagLabel, targetVariant } from '../utils/build'
import { formatBytes, formatPercent, formatTime, shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

const router = useRouter()
const toast = useToastStore()
const handoff = useHandoffStore()
const copyText = useClipboard()

const {
  selectedFile, loading, error, report, analyzeSelected, refresh, retry, canRetry, overlapping,
  sectionPieOption, sectionBarOption, treemapOption, sunburstOption, functionBarOption, artifactBarOption,
} = useWasmAnalysis()

const activeTab = useTabQuery('overview', [
  'overview', 'sections', 'imports', 'exports', 'functions', 'strings', 'custom', 'disasm', 'size', 'diff', 'history',
])

const historyTask = useAsyncTask((signal) => api.analysis.list(signal))
const disasmTask = useAsyncTask((signal, sha: string, index: number) => api.analysis.disasm(sha, index, signal))
const disasmAllTask = useAsyncTask((signal, sha: string, offset: number, limit: number) =>
  api.analysis.disasmAll(sha, { offset, limit }, signal),
)
const disasmExportTask = useAsyncTask((signal, sha: string) => api.analysis.disasmExport(sha, signal))
const diffShaTask = useAsyncTask((signal, left: string, right: string) => api.diff.wasmBySha(left, right, signal))
const diffFileTask = useAsyncTask((signal, left: File, right: File) => api.diff.wasmUpload(left, right, signal))

const wasm = computed(() => report.value?.wasm || null)
const size = computed(() => report.value?.size || null)
const artifacts = computed(() => report.value?.artifacts || [])
const diagnostics = computed(() => report.value?.diagnostics || [])
const sections = computed(() => wasm.value?.sections || [])
const functions = computed(() => wasm.value?.functions || [])
const importsList = computed(() => wasm.value?.imports || [])
const exportsList = computed(() => wasm.value?.exports || [])
const customSections = computed(() => wasm.value?.customSections || [])
const stringsList = computed(() => (wasm.value?.strings || []).map((value, idx) => ({ index: idx + 1, value, length: value.length })))
const cachedHistory = computed(() => historyTask.data.value?.analyses || [])
const topFunctions = computed(() =>
  size.value?.topFunctions?.length
    ? size.value.topFunctions.map((fn) => ({ ...fn, sizeBytes: fn.bytes }))
    : [...functions.value].sort((a, b) => b.sizeBytes - a.sizeBytes).slice(0, 20),
)
const featureBadges = computed(() => wasm.value?.features || [])

// Disassembly state
const DISASM_PAGE_SIZE = 20
const disasmMode = ref<'single' | 'all'>('single')
const disasmIndex = ref<number | null>(null)
const disasmSearch = ref('')
const disasmPage = ref(1)
const disasmResult = computed<FunctionDisassembly | null>(() => disasmTask.data.value)
const disasmAllResult = computed<ModuleDisassembly | null>(() => disasmAllTask.data.value)
const functionIndexSet = computed(() => new Set(functions.value.map((f) => f.index)))
const filteredDisasmFunctions = computed(() => {
  const q = disasmSearch.value.trim().toLowerCase()
  if (!q) return functions.value
  return functions.value.filter(
    (f) => f.name.toLowerCase().includes(q) || `#${f.index}`.includes(q) || String(f.index) === q,
  )
})
const disasmSelectOptions = computed(() => {
  const matched = filteredDisasmFunctions.value
  const list = matched.map((f) => ({
    label: `#${f.index} ${f.name} (${formatBytes(f.sizeBytes)})`,
    value: String(f.index),
  }))
  if (disasmIndex.value !== null && !matched.some((f) => f.index === disasmIndex.value)) {
    const current = functions.value.find((f) => f.index === disasmIndex.value)
    if (current) {
      list.unshift({
        label: `#${current.index} ${current.name} (${formatBytes(current.sizeBytes)})`,
        value: String(current.index),
      })
    }
  }
  return [
    {
      label: disasmSearch.value.trim()
        ? t(`匹配 ${matched.length} / ${functions.value.length} 个函数…`, `${matched.length} / ${functions.value.length} matching…`)
        : t(`选择函数（共 ${functions.value.length} 个）…`, `Choose function (${functions.value.length} total)…`),
      value: '',
    },
    ...list,
  ]
})
const currentDisasmPos = computed(() =>
  disasmIndex.value === null ? -1 : functions.value.findIndex((f) => f.index === disasmIndex.value),
)
const prevDisasmIndex = computed(() =>
  currentDisasmPos.value > 0 ? functions.value[currentDisasmPos.value - 1].index : null,
)
const nextDisasmIndex = computed(() =>
  currentDisasmPos.value >= 0 && currentDisasmPos.value < functions.value.length - 1
    ? functions.value[currentDisasmPos.value + 1].index
    : null,
)
const disasmTotalPages = computed(() => {
  const total = disasmAllResult.value?.totalFunctions ?? functions.value.length
  return Math.max(1, Math.ceil(total / DISASM_PAGE_SIZE))
})
const visibleAllDisasmFunctions = computed(() => {
  const list = disasmAllResult.value?.functions || []
  const q = disasmSearch.value.trim().toLowerCase()
  if (!q) return list
  return list.filter(
    (f) => f.name.toLowerCase().includes(q) || `#${f.index}`.includes(q) || String(f.index) === q,
  )
})
const disasmPanelKey = computed(() => {
  if (disasmMode.value === 'all') {
    if (disasmAllTask.error.value) return 'all-error'
    if (disasmAllTask.pending.value) return 'all-loading'
    if (disasmAllResult.value) return `all-page-${disasmAllResult.value.offset}-${disasmAllResult.value.limit}`
    return 'all-empty'
  }
  if (disasmTask.error.value) return 'single-error'
  if (disasmTask.pending.value) return 'single-loading'
  if (disasmResult.value) return `single-fn-${disasmResult.value.index}`
  return 'single-empty'
})

watch(
  () => wasm.value?.sha256,
  () => {
    disasmIndex.value = null
    disasmSearch.value = ''
    disasmPage.value = 1
    disasmTask.reset()
    disasmAllTask.reset()
  },
)

// Custom section drawer/modal
const viewingCustom = ref<WasmCustomSection | null>(null)

// Diff state
const diffLeftSha = ref('')
const diffRightSha = ref('')
const diffLeftFile = ref<File | null>(null)
const diffRightFile = ref<File | null>(null)
const diffReport = computed<WasmDiffReport | null>(() => diffShaTask.data.value || diffFileTask.data.value)
const diffLoading = computed(() => diffShaTask.pending.value || diffFileTask.pending.value)
const diffError = computed(() => diffShaTask.error.value || diffFileTask.error.value)
const historyOptions = computed(() =>
  cachedHistory.value.map((item) => ({
    label: `${shortHash(item.sha256, 12)} · ${item.kind} · ${formatBytes(item.fileSize)}`,
    value: item.sha256,
  })),
)

const tabItems = computed<VerticalTabItem[]>(() => [
  { id: 'overview', label: t('总览', 'Overview'), icon: 'overview' },
  { id: 'sections', label: t('段结构', 'Sections'), icon: 'layers', count: sections.value.length },
  { id: 'imports', label: t('导入', 'Imports'), icon: 'import', count: importsList.value.length },
  { id: 'exports', label: t('导出', 'Exports'), icon: 'export', count: exportsList.value.length },
  { id: 'functions', label: t('函数', 'Functions'), icon: 'code', count: functions.value.length },
  { id: 'strings', label: t('字符串', 'Strings'), icon: 'file', count: stringsList.value.length },
  { id: 'custom', label: t('自定义段', 'Custom'), icon: 'tag', count: customSections.value.length },
  { id: 'disasm', label: t('反汇编', 'Disassembly'), icon: 'terminal' },
  { id: 'size', label: t('大小与 AOT', 'Size & AOT'), icon: 'chart', count: artifacts.value.length },
  { id: 'diff', label: t('二进制对比', 'Binary Diff'), icon: 'sliders' },
  { id: 'history', label: t('缓存历史', 'History'), icon: 'clock', count: cachedHistory.value.length },
])

const sectionColumns = computed<TableColumn[]>(() => [
  { key: 'id', label: 'ID', align: 'right' },
  { key: 'name', label: 'Section' },
  { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: t('占比', 'Share'), align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'itemCount', label: t('条目数', 'Items'), align: 'right', format: (value) => value ?? '—' },
])
const importColumns = computed<TableColumn[]>(() => [
  { key: 'module', label: 'Module', sortable: true },
  { key: 'name', label: 'Name', sortable: true },
  { key: 'kind', label: 'Kind' },
  { key: 'typeDesc', label: 'Type', mono: true },
])
const exportColumns = computed<TableColumn[]>(() => [
  { key: 'name', label: 'Name', sortable: true },
  { key: 'kind', label: 'Kind' },
  { key: 'index', label: 'Index', align: 'right', sortable: true },
])
const functionColumns = computed<TableColumn[]>(() => [
  { key: 'index', label: 'Index', align: 'right', sortable: true },
  { key: 'name', label: 'Function', sortable: true },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: t('占比', 'Share'), align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'instructionCount', label: t('指令数', 'Instructions'), align: 'right', sortable: true },
  { key: 'calledByCount', label: t('被调用', 'Callers'), align: 'right', sortable: true, format: (v) => String(v ?? 0) },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])
const stringColumns = computed<TableColumn[]>(() => [
  { key: 'index', label: '#', align: 'right' },
  { key: 'value', label: t('字符串内容', 'String value'), mono: true },
  { key: 'length', label: t('长度', 'Length'), align: 'right', sortable: true },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])
const customColumns = computed<TableColumn[]>(() => [
  { key: 'name', label: 'Custom Section', sortable: true },
  { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'preview', label: t('预览', 'Preview'), mono: true, format: (value) => shortHash(value || '', 36) },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])
const artifactColumns = computed<TableColumn[]>(() => [
  { key: 'format', label: t('格式', 'Format'), compact: true },
  { key: 'backend', label: 'Backend', compact: true },
  { key: 'target', label: 'Target', compact: true },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'ratioToInput', label: t('相对输入', 'vs Input'), align: 'right', sortable: true, format: (value) => value == null ? '—' : `${(Number(value) * 100).toFixed(1)}%` },
])
const historyColumns = computed<TableColumn[]>(() => [
  { key: 'sha256', label: 'SHA-256', mono: true, format: (v) => shortHash(v, 16) },
  { key: 'kind', label: t('类型', 'Kind'), compact: true },
  { key: 'fileSize', label: t('大小', 'Size'), align: 'right', sortable: true, format: (v) => formatBytes(v) },
  { key: 'functionCount', label: t('函数数', 'Functions'), align: 'right', sortable: true },
  { key: 'valid', label: t('校验', 'Valid'), compact: true },
  { key: 'createdAt', label: t('分析时间', 'Analyzed'), compact: true, format: (v) => formatTime(v) },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])

const fileSizeSub = computed(() => {
  if (!wasm.value) return ''
  const codeShare = wasm.value.fileSize > 0 ? formatPercent((wasm.value.codeBytes / wasm.value.fileSize) * 100) : '0.0%'
  return t(`${sections.value.length} 个段 · 代码占比 ${codeShare}`, `${sections.value.length} sections · code ${codeShare}`)
})
const sectionPieTitle = computed(() => overlapping.value ? t('Section 大小（记录合计超过文件）', 'Section sizes (records exceed file)') : t('Section 占比', 'Section share'))

async function runAnalyzeAndReloadHistory() {
  await analyzeSelected()
  void historyTask.run()
}

async function openDisasm(fnIndex: number) {
  if (!wasm.value) return
  disasmMode.value = 'single'
  disasmIndex.value = fnIndex
  activeTab.value = 'disasm'
  await disasmTask.run(wasm.value.sha256, fnIndex)
}

async function loadAllDisasmPage(page = 1) {
  if (!wasm.value) return
  const safePage = Math.max(1, Math.min(page, disasmTotalPages.value))
  disasmPage.value = safePage
  const offset = (safePage - 1) * DISASM_PAGE_SIZE
  await disasmAllTask.run(wasm.value.sha256, offset, DISASM_PAGE_SIZE)
}

async function switchDisasmMode(mode: 'single' | 'all') {
  disasmMode.value = mode
  if (mode === 'all' && wasm.value && !disasmAllResult.value && !disasmAllTask.pending.value) {
    await loadAllDisasmPage(disasmPage.value)
  }
}

function formatSingleDisasmText(fn: FunctionDisassembly): string {
  const header = [
    `;; func #${fn.index} ${fn.name} — ${fn.sizeBytes} bytes, ${fn.instructionCount} ops${fn.truncated ? ' (truncated)' : ''}`,
    ...(fn.locals.length ? [`;;   locals: ${fn.locals.join(', ')}`] : []),
    ...(fn.calls.length ? [`;;   calls: ${fn.calls.map((i) => `#${i}`).join(', ')}`] : []),
    ...(fn.callers.length ? [`;;   callers: ${fn.callers.map((i) => `#${i}`).join(', ')}`] : []),
    `(func $${fn.name} (;${fn.index};)`,
  ]
  const body = fn.instructions.map(
    (inst) => `  0x${inst.offset.toString(16).padStart(4, '0')}  ${'  '.repeat(inst.depth)}${inst.text}`,
  )
  return [...header, ...body, ')'].join('\n')
}

function exportSingleDisasm() {
  if (!disasmResult.value || !wasm.value) return
  const text = formatSingleDisasmText(disasmResult.value)
  const blob = new Blob([text], { type: 'text/plain;charset=utf-8' })
  triggerDownload(blob, `wasm-disasm-${wasm.value.sha256.slice(0, 12)}-fn${disasmResult.value.index}.wat.txt`)
  toast.show(t(`已导出函数 #${disasmResult.value.index} 反汇编`, `Exported disassembly for func #${disasmResult.value.index}`), { variant: 'success' })
}

async function exportAllDisasm() {
  if (!wasm.value || disasmExportTask.pending.value) return
  const res = await disasmExportTask.run(wasm.value.sha256)
  if (res.ok) {
    triggerDownload(res.value, `wasm-disasm-${wasm.value.sha256.slice(0, 12)}.wat.txt`)
    toast.show(t('已导出整模块反汇编 (.wat.txt)', 'Exported full-module disassembly (.wat.txt)'), { variant: 'success' })
  } else if (disasmExportTask.error.value) {
    toast.show(disasmExportTask.error.value, { variant: 'error' })
  }
}

function sendToBuildCenter() {
  if (!selectedFile.value) return
  handoff.buildFile = selectedFile.value
  toast.show(t('已将当前 .wasm 文件发送到构建中心', 'Sent current .wasm file to Build Center'), { variant: 'info' })
  void router.push('/builds')
}

function exportReportJson() {
  if (!report.value) return
  const blob = new Blob([JSON.stringify(report.value, null, 2)], { type: 'application/json' })
  triggerDownload(blob, `wasm-analysis-${report.value.wasm.sha256.slice(0, 12)}.json`)
  toast.show(t('已导出分析报告 JSON', 'Exported analysis report JSON'), { variant: 'success' })
}

function exportReportMarkdown() {
  if (!report.value) return
  const w = report.value.wasm
  const lines = [
    `# Wasm Analysis Report (\`${w.sha256.slice(0, 16)}\`)`,
    '',
    `- **Kind**: ${w.kind} (${w.encoding}, v${w.version})`,
    `- **File size**: ${formatBytes(w.fileSize)} (${w.fileSize} bytes)`,
    `- **Code / Data**: ${formatBytes(w.codeBytes)} / ${formatBytes(w.dataBytes)}`,
    `- **Counts**: ${w.functions.length} functions, ${w.imports.length} imports, ${w.exports.length} exports`,
    `- **Features**: ${w.features.length ? w.features.join(', ') : 'none'}`,
    '',
    '## Top Sections',
    '| Section | Size | Share |',
    '| --- | ---: | ---: |',
    ...w.sections.slice(0, 15).map((s) => `| \`${s.name}\` | ${formatBytes(s.sizeBytes)} | ${formatPercent(s.percentage)} |`),
    '',
    '## Top Functions',
    '| Index | Name | Size | Instructions |',
    '| ---: | --- | ---: | ---: |',
    ...topFunctions.value.slice(0, 20).map((f) => `| ${f.index} | \`${f.name}\` | ${formatBytes(f.sizeBytes)} | ${f.instructionCount} |`),
  ]
  const blob = new Blob([lines.join('\n')], { type: 'text/markdown;charset=utf-8' })
  triggerDownload(blob, `wasm-analysis-${w.sha256.slice(0, 12)}.md`)
  toast.show(t('已导出 Markdown 报告', 'Exported Markdown report'), { variant: 'success' })
}

function onTreemapClick(params: any) {
  const name = params?.name
  if (!name) return
  if (functions.value.some((f) => f.name === name)) activeTab.value = 'functions'
  else if (sections.value.some((s) => s.name === name)) activeTab.value = 'sections'
}

async function runDiffBySha() {
  if (!diffLeftSha.value || !diffRightSha.value) return
  diffFileTask.reset()
  await diffShaTask.run(diffLeftSha.value, diffRightSha.value)
}

async function runDiffByFiles() {
  if (!diffLeftFile.value || !diffRightFile.value) return
  diffShaTask.reset()
  await diffFileTask.run(diffLeftFile.value, diffRightFile.value)
}

function loadFromHistory(sha: string) {
  void router.push(`/wasm?sha=${encodeURIComponent(sha)}`)
  activeTab.value = 'overview'
}

onMounted(async () => {
  void historyTask.run()
  const handedFile = handoff.consumeWasmFile()
  if (handedFile) {
    selectedFile.value = handedFile
    await runAnalyzeAndReloadHistory()
  }
})
</script>

<template>
  <WlPageHeader
    eyebrow="Wasm Analyzer"
    :title="t('Wasm 与大小分析', 'Wasm & Size Analysis')"
    :description="t('分析 Core Module / Component 的结构、预检 AOT 兼容性、函数调用与反汇编、字符串与二进制 Diff。', 'Analyze Core Module / Component binaries with AOT pre-flight diagnostics, call graphs, disassembly, strings, and binary diffing.')"
  >
    <template #actions>
      <WlButton v-if="selectedFile" variant="tonal" size="sm" icon="build" @click="sendToBuildCenter">{{ t('发送到构建中心', 'Build this file') }}</WlButton>
      <WlButton v-if="report" variant="text" size="sm" icon="download" @click="exportReportJson">JSON</WlButton>
      <WlButton v-if="report" variant="text" size="sm" icon="download" @click="exportReportMarkdown">Markdown</WlButton>
      <WlButton variant="outlined" icon="refresh" :loading="loading" :disabled="!report" @click="refresh">{{ t('刷新报告', 'Refresh report') }}</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" :title="t('Wasm 分析失败', 'Wasm analysis failed')" :message="error" :show-retry="canRetry" @retry="retry" />

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('上传分析', 'Upload & analyze') }}</h2>
        <span class="wl-section-sub">{{ t('支持 core module 与 component model 二进制', 'Supports core module and component model binaries') }}</span>
      </div>
    </div>
    <div class="wl-row">
      <div class="wl-row-grow">
        <WlFileDropzone
          v-model="selectedFile"
          accept=".wasm"
          icon="wasm"
          :title="t('拖放或点击选择 .wasm / component.wasm', 'Drop or click to select .wasm / component.wasm')"
          :hint="t('自动解析段偏移、函数指令数与调用关系、数据段字符串、AOT 预检诊断与同输入产物', 'Parses sections, function calls, data-section strings, AOT pre-flight diagnostics, and same-input AOT artifacts')"
          :disabled="loading"
          @reject="(msg) => toast.show(msg)"
        />
      </div>
      <WlButton variant="primary" icon="wasm" :loading="loading" :disabled="!selectedFile" @click="runAnalyzeAndReloadHistory">
        {{ loading ? t('分析中…', 'Analyzing…') : t('开始分析', 'Analyze') }}
      </WlButton>
    </div>
  </section>

  <template v-if="loading && !wasm">
    <WlSkeleton variant="kpi" :count="6" />
    <WlSkeleton variant="card" :count="4" />
  </template>

  <div v-else class="wl-stack-lg">
    <template v-if="wasm">
      <div class="wl-kpi-grid wl-kpi-grid-3">
        <WlKpiCard :label="t('文件大小', 'File size')" icon="file" :value="formatBytes(wasm.fileSize)" :sub="fileSizeSub" />
        <WlKpiCard :label="t('模块类型', 'Module type')" icon="wasm" :value="wasm.kind || '—'" size="sm" :sub="`${wasm.encoding} · version ${wasm.version}`" />
        <WlKpiCard :label="t('格式校验', 'Validation')" icon="shield" :sub="wasm.validationError || t('wasmparser 校验通过', 'wasmparser validation passed')">
          <template #value><WlBadge :variant="wasm.valid ? 'success' : 'error'" dot>{{ wasm.valid ? t('有效', 'Valid') : t('无效', 'Invalid') }}</WlBadge></template>
        </WlKpiCard>
        <WlKpiCard :label="t('函数 / 代码段', 'Functions / code')" icon="code" :value="wasm.functionCount ?? 0" :sub="`code ${formatBytes(wasm.codeBytes)} · data ${formatBytes(wasm.dataBytes)}`" />
        <WlKpiCard label="Imports / Exports" icon="import" :value="`${importsList.length} / ${exportsList.length}`" :sub="`types ${wasm.typeCount ?? 0} · memories ${wasm.memoryCount ?? 0}`" />
        <WlKpiCard :label="t('自定义段 / name', 'Custom / name sections')" icon="tag" :value="formatBytes(size?.customSectionBytes)" :sub="`name ${formatBytes(wasm.nameSectionBytes)}`" />
      </div>

      <section v-if="diagnostics.length" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">{{ t('AOT 兼容性预检诊断', 'AOT pre-flight diagnostics') }}</h2>
            <span class="wl-section-sub">{{ t('对照服务端冻结的 Wasmtime AOT 编译参数 (wasmline-aot-v1) 提前发现不兼容特性', 'Checks binary features against frozen server Wasmtime AOT options (wasmline-aot-v1)') }}</span>
          </div>
        </div>
        <div class="wl-diag-list">
          <div v-for="diag in diagnostics" :key="diag.code" class="wl-diag-item" :class="`is-${diag.level}`">
            <WlBadge :variant="diag.level === 'pass' ? 'success' : diag.level === 'warning' ? 'warning' : 'error'" dot>{{ diag.code }}</WlBadge>
            <div class="wl-diag-body">
              <strong>{{ diag.message }}</strong>
              <span v-if="diag.detail" class="wl-section-sub">{{ diag.detail }}</span>
            </div>
          </div>
        </div>
      </section>

      <WlErrorState v-if="wasm.validationError" :title="t('模块校验警告', 'Module validation warning')" :message="wasm.validationError" :show-retry="false" />
      <div v-if="overlapping" class="wl-info-box">{{ t('段记录合计超过文件大小；这里用段大小条形图，不把重叠记录算成文件占比。', 'Section records exceed the file size; a section size bar chart is shown instead of treating overlapping records as a file share.') }}</div>
    </template>

    <section class="wl-card wl-card-spaced">
      <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-wasm-tabs-collapsed" :aria-label="t('Wasm 分析页签', 'Wasm analysis tabs')">
        <template v-if="activeTab === 'diff'">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h3 class="wl-section-title">{{ t('Wasm 二进制对比 (Diff)', 'Wasm Binary Diff') }}</h3>
              <span class="wl-section-sub">{{ t('比较两个已缓存分析或直接上传两份 .wasm 文件，定位段与函数体积增减及导入导出/特性差异。', 'Compare two cached analyses or upload two .wasm files to pinpoint size regressions and symbol/feature deltas.') }}</span>
            </div>
          </div>
          <WlErrorState v-if="diffError" :title="t('对比失败', 'Diff failed')" :message="diffError" :show-retry="false" />
          <div class="wl-grid-2" style="margin-bottom: 14px;">
            <div class="wl-panel wl-stack">
              <strong>{{ t('方式 1：对比缓存历史', 'Option 1: Compare cached analyses') }}</strong>
              <WlSelect v-model="diffLeftSha" :options="[{ label: t('选择基准版本 (Left)', 'Select baseline (Left)'), value: '' }, ...historyOptions]" />
              <WlSelect v-model="diffRightSha" :options="[{ label: t('选择目标版本 (Right)', 'Select updated (Right)'), value: '' }, ...historyOptions]" />
              <WlButton variant="primary" size="sm" icon="sliders" :loading="diffLoading" :disabled="!diffLeftSha || !diffRightSha" @click="runDiffBySha">{{ t('对比已缓存分析', 'Diff cached') }}</WlButton>
            </div>
            <div class="wl-panel wl-stack">
              <strong>{{ t('方式 2：直接上传两份 .wasm', 'Option 2: Upload two .wasm files') }}</strong>
              <WlFileDropzone v-model="diffLeftFile" accept=".wasm" icon="upload" :title="t('基准 .wasm (Left)', 'Baseline .wasm (Left)')" />
              <WlFileDropzone v-model="diffRightFile" accept=".wasm" icon="upload" :title="t('新版 .wasm (Right)', 'Updated .wasm (Right)')" />
              <WlButton variant="primary" size="sm" icon="sliders" :loading="diffLoading" :disabled="!diffLeftFile || !diffRightFile" @click="runDiffByFiles">{{ t('上传并对比', 'Upload & diff') }}</WlButton>
            </div>
          </div>

          <div v-if="diffReport" class="wl-stack-lg">
            <div class="wl-kpi-grid wl-kpi-grid-3">
              <WlKpiCard :label="t('总体积变化', 'Total size delta')" icon="file" :value="`${diffReport.fileSize.delta >= 0 ? '+' : ''}${formatBytes(diffReport.fileSize.delta)}`" :sub="`${formatBytes(diffReport.fileSize.left)} → ${formatBytes(diffReport.fileSize.right)}`" />
              <WlKpiCard :label="t('代码段变化', 'Code size delta')" icon="code" :value="`${diffReport.codeBytes.delta >= 0 ? '+' : ''}${formatBytes(diffReport.codeBytes.delta)}`" :sub="`${formatBytes(diffReport.codeBytes.left)} → ${formatBytes(diffReport.codeBytes.right)}`" />
              <WlKpiCard :label="t('函数增减', 'Function changes')" icon="layers" :value="`+${diffReport.addedFunctionCount} / -${diffReport.removedFunctionCount}`" :sub="t(`${diffReport.changedFunctionCount} 个函数体积变化`, `${diffReport.changedFunctionCount} functions changed`)" />
            </div>
            <div v-if="diffReport.features.added.length || diffReport.features.removed.length" class="wl-panel">
              <strong class="wl-field-label">{{ t('特性变化', 'Feature changes') }}</strong>
              <div class="wl-pill-filter-row" style="margin-top: 6px;">
                <WlBadge v-for="f in diffReport.features.added" :key="`add-${f}`" variant="warning">+ {{ f }}</WlBadge>
                <WlBadge v-for="f in diffReport.features.removed" :key="`rem-${f}`" variant="success">- {{ f }}</WlBadge>
              </div>
            </div>
            <WlTable
              :columns="[
                { key: 'name', label: 'Section' },
                { key: 'leftBytes', label: 'Left', align: 'right', format: (v) => formatBytes(v) },
                { key: 'rightBytes', label: 'Right', align: 'right', format: (v) => formatBytes(v) },
                { key: 'deltaBytes', label: t('变化', 'Delta'), align: 'right', sortable: true },
              ]"
              :rows="diffReport.sections"
              row-key="name"
              :page-size="12"
            >
              <template #cell-deltaBytes="{ row }"><span :class="row.deltaBytes > 0 ? 'wl-delta-pos' : row.deltaBytes < 0 ? 'wl-delta-neg' : ''">{{ row.deltaBytes >= 0 ? '+' : '' }}{{ formatBytes(row.deltaBytes) }}</span></template>
            </WlTable>
            <WlTable
              :columns="[
                { key: 'status', label: t('状态', 'Status'), compact: true },
                { key: 'name', label: t('函数', 'Function'), sortable: true },
                { key: 'leftBytes', label: 'Left', align: 'right', format: (v) => formatBytes(v) },
                { key: 'rightBytes', label: 'Right', align: 'right', format: (v) => formatBytes(v) },
                { key: 'deltaBytes', label: t('变化', 'Delta'), align: 'right', sortable: true },
              ]"
              :rows="diffReport.functions"
              row-key="name"
              searchable
              :page-size="15"
              :empty-text="t('没有函数大小差异', 'No function size differences')"
            >
              <template #cell-status="{ row }"><WlBadge :variant="row.status === 'shrunk' || row.status === 'removed' ? 'success' : row.status === 'added' || row.status === 'grown' ? 'warning' : 'neutral'">{{ row.status }}</WlBadge></template>
              <template #cell-deltaBytes="{ row }"><span :class="row.deltaBytes > 0 ? 'wl-delta-pos' : row.deltaBytes < 0 ? 'wl-delta-neg' : ''">{{ row.deltaBytes >= 0 ? '+' : '' }}{{ formatBytes(row.deltaBytes) }}</span></template>
            </WlTable>
          </div>
        </template>

        <template v-else-if="activeTab === 'history'">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h3 class="wl-section-title">{{ t('已缓存分析历史', 'Cached analysis history') }}</h3>
              <span class="wl-section-sub">{{ cachedHistory.length }} {{ t('条服务端 SQLite 记录', 'server SQLite records') }}</span>
            </div>
            <WlButton variant="outlined" size="sm" icon="refresh" :loading="historyTask.pending.value" @click="historyTask.run()">{{ t('刷新', 'Refresh') }}</WlButton>
          </div>
          <WlTable :columns="historyColumns" :rows="cachedHistory" row-key="sha256" :loading="historyTask.pending.value" searchable :search-fields="['sha256', 'kind']" :page-size="15" :empty-text="t('暂无缓存分析记录', 'No cached analyses yet')">
            <template #cell-valid="{ row }"><WlBadge :variant="row.valid ? 'success' : 'error'" dot>{{ row.valid ? t('有效', 'Valid') : t('无效', 'Invalid') }}</WlBadge></template>
            <template #cell-actions="{ row }"><WlButton variant="tonal" size="sm" icon="wasm" @click="loadFromHistory(row.sha256)">{{ t('打开报告', 'Open') }}</WlButton></template>
          </WlTable>
        </template>

        <template v-else-if="!wasm">
          <WlEmptyState icon="wasm" :title="t('上传 Wasm 开始分析', 'Upload a Wasm file to start')" :description="t('上传 .wasm，或在左侧切换到「缓存历史」与「二进制对比」。', 'Upload a .wasm file above, or open History / Binary Diff from the left rail.')" />
        </template>

        <template v-else-if="activeTab === 'overview'">
          <div class="wl-grid-2">
            <WlChartCard unit="bytes" nested :title="sectionPieTitle" :subtitle="t('按字节大小统计', 'Grouped by byte size')" :option="sectionPieOption" :empty="sections.length === 0" height="270px" aria-label="section size donut" />
            <WlChartCard unit="bytes" nested :title="t('体积前 12 段', 'Top Sections')" :subtitle="t('体积排名前 12', 'Top 12 by size')" :option="sectionBarOption" :empty="sections.length === 0" height="270px" aria-label="top sections bar" />
          </div>
          <div class="wl-panel">
            <div class="wl-section-head">
              <div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('Wasm 特性与摘要', 'Wasm Features & Summary') }}</h3><span class="wl-section-sub">{{ t('根据操作码与二进制结构推断', 'Inferred from opcodes and binary structure') }}</span></div>
              <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="wasm.sha256" data-wl-tooltip-mono="true" @click="copyText(wasm.sha256, 'Wasm SHA-256')">{{ t('复制摘要', 'Copy digest') }}</WlButton>
            </div>
            <div class="wl-overview-summary">
              <div class="wl-overview-features">
                <span class="wl-kv-label">{{ t('模块特性', 'Module features') }}</span>
                <div class="wl-chip-row"><WlBadge v-for="feature in featureBadges" :key="feature" variant="primary">{{ feature }}</WlBadge><span v-if="featureBadges.length === 0" class="wl-kv-empty">{{ t('未检测到扩展特性', 'No extension features') }}</span></div>
                <span class="wl-kv-label">{{ t('字符串片段', 'String snippets') }} ({{ stringsList.length }})</span>
                <p v-if="(wasm.strings || []).length" class="wl-overview-strings">{{ (wasm.strings || []).slice(0, 20).join(', ') }}</p>
                <span v-else class="wl-kv-empty">{{ t('无可读字符串', 'No readable strings') }}</span>
              </div>
              <dl class="wl-kv wl-kv-cards">
                <div class="wl-kv-item"><dt>Sections</dt><dd>{{ t(`${sections.length} 个`, String(sections.length)) }}</dd></div>
                <div class="wl-kv-item"><dt>Functions</dt><dd>{{ t(`${functions.length} 个`, String(functions.length)) }}</dd></div>
                <div class="wl-kv-item"><dt>Imports</dt><dd>{{ t(`${importsList.length} 个`, String(importsList.length)) }}</dd></div>
                <div class="wl-kv-item"><dt>Exports</dt><dd>{{ t(`${exportsList.length} 个`, String(exportsList.length)) }}</dd></div>
                <div class="wl-kv-item"><dt>Custom Sections</dt><dd>{{ t(`${customSections.length} 个`, String(customSections.length)) }}</dd></div>
                <div class="wl-kv-item"><dt>Tables / Globals</dt><dd>{{ wasm.tableCount }} / {{ wasm.globalCount }}</dd></div>
                <div class="wl-kv-item"><dt>Data Segments</dt><dd>{{ wasm.dataSegmentCount }} · {{ formatBytes(wasm.dataBytes) }}</dd></div>
              </dl>
            </div>
          </div>
          <div class="wl-grid-2">
            <WlChartCard unit="bytes" nested title="Section → Function Treemap" :subtitle="t('点击块可跳转至对应页签', 'Click any tile to drill into Functions or Sections')" :option="treemapOption" :empty="sections.length === 0" height="340px" aria-label="treemap" @chart-click="onTreemapClick" />
            <WlChartCard unit="bytes" nested :title="t('体积前 15 函数', 'Top Functions')" :subtitle="t('体积最大的前 15 个函数', 'Top 15 functions by size')" :option="functionBarOption" :empty="topFunctions.length === 0" :empty-title="t('暂无函数体数据', 'No function body data')" height="340px" aria-label="top functions bar" />
          </div>
        </template>

        <template v-else-if="activeTab === 'sections'">
          <div class="wl-section-head"><div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('段结构 (Sections)', 'Sections') }}</h3><span class="wl-section-sub">{{ t(`共 ${sections.length} 个 section`, `${sections.length} sections`) }}</span></div></div>
          <WlTable :columns="sectionColumns" :rows="sections" row-key="offset" searchable :search-placeholder="t('筛选 section 名称', 'Filter section names')" :page-size="15" :empty-text="t('没有检测到 Section', 'No sections detected')" />
          <WlChartCard unit="bytes" nested title="Section Treemap" :option="treemapOption" :empty="sections.length === 0" height="340px" aria-label="section treemap" @chart-click="onTreemapClick" />
        </template>

        <template v-else-if="activeTab === 'imports'">
          <div class="wl-section-head"><div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('导入符号 (Imports)', 'Imports') }}</h3><span class="wl-section-sub">{{ t(`共 ${importsList.length} 条导入声明`, `${importsList.length} import declarations`) }}</span></div></div>
          <WlTable :columns="importColumns" :rows="importsList" searchable :search-placeholder="t('搜索 import module 或 name', 'Search import module or name')" :page-size="20" empty-icon="import" :empty-text="t('没有 Imports', 'No imports')" />
        </template>

        <template v-else-if="activeTab === 'exports'">
          <div class="wl-section-head"><div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('导出符号 (Exports)', 'Exports') }}</h3><span class="wl-section-sub">{{ t(`共 ${exportsList.length} 条导出声明`, `${exportsList.length} export declarations`) }}</span></div></div>
          <WlTable :columns="exportColumns" :rows="exportsList" searchable :search-placeholder="t('搜索 export 名称', 'Search export names')" :page-size="20" empty-icon="export" :empty-text="t('没有 Exports', 'No exports')" />
        </template>

        <template v-else-if="activeTab === 'functions'">
          <div class="wl-section-head"><div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('函数体与调用图 (Functions)', 'Functions & Call Graph') }}</h3><span class="wl-section-sub">{{ t(`共 ${functions.length} 个函数体 · 支持按名称检索与反汇编查看`, `${functions.length} function bodies · inspect disassembly per function`) }}</span></div></div>
          <WlTable :columns="functionColumns" :rows="functions" row-key="index" searchable :search-placeholder="t('搜索函数名', 'Search function names')" :page-size="20" empty-icon="code" :empty-text="t('没有函数体', 'No function bodies')">
            <template #cell-actions="{ row }"><WlButton variant="tonal" size="sm" icon="terminal" @click="openDisasm(row.index)">{{ t('反汇编', 'Disasm') }}</WlButton></template>
          </WlTable>
          <WlChartCard unit="bytes" nested :title="t('体积前 15 函数', 'Top 15 Functions')" :subtitle="t('按函数字节数排序', 'Sorted by function byte size')" :option="functionBarOption" :empty="topFunctions.length === 0" height="380px" aria-label="function sizes" />
        </template>

        <template v-else-if="activeTab === 'strings'">
          <div class="wl-section-head"><div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('提取字符串 (Data & Exports)', 'Extracted Strings') }}</h3><span class="wl-section-sub">{{ t(`共 ${stringsList.length} 条可读 ASCII/UTF-8 字符串`, `${stringsList.length} readable strings extracted from Data sections & exports`) }}</span></div></div>
          <WlTable :columns="stringColumns" :rows="stringsList" row-key="index" searchable :search-placeholder="t('搜索字符串内容', 'Search string content')" :page-size="25" empty-icon="file" :empty-text="t('未提取到字符串', 'No readable strings found')">
            <template #cell-actions="{ row }"><WlButton variant="text" size="sm" icon="copy" @click="copyText(row.value, t('字符串', 'String'))" /></template>
          </WlTable>
        </template>

        <template v-else-if="activeTab === 'custom'">
          <div class="wl-section-head"><div class="wl-section-head-main"><h3 class="wl-section-title">{{ t('自定义段 (Custom Sections)', 'Custom Sections') }}</h3><span class="wl-section-sub">{{ t(`共 ${customSections.length} 个自定义段`, `${customSections.length} custom sections`) }}</span></div></div>
          <WlTable :columns="customColumns" :rows="customSections" searchable :search-placeholder="t('搜索 custom section 名称', 'Search custom section names')" :page-size="15" empty-icon="tag" :empty-text="t('没有 Custom Sections', 'No Custom Sections')">
            <template #cell-actions="{ row }"><WlButton variant="tonal" size="sm" icon="search" @click="viewingCustom = row as WasmCustomSection">{{ t('查看详情', 'Inspect') }}</WlButton></template>
          </WlTable>
        </template>

        <template v-else-if="activeTab === 'disasm'">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h3 class="wl-section-title">{{ t('函数指令反汇编', 'Function Disassembly') }}</h3>
              <span class="wl-section-sub">{{ t(`共 ${functions.length} 个函数 · 需要服务端保留原始 .wasm（如通过构建中心提交或保留 RAW_WASM）`, `${functions.length} functions · requires original .wasm bytes on server (Build Center or retained RAW_WASM)`) }}</span>
            </div>
            <div class="wl-btn-row-tight">
              <WlButton
                :variant="disasmMode === 'single' ? 'primary' : 'outlined'"
                size="sm"
                icon="terminal"
                @click="switchDisasmMode('single')"
              >
                {{ t('单函数', 'Single') }}
              </WlButton>
              <WlButton
                :variant="disasmMode === 'all' ? 'primary' : 'outlined'"
                size="sm"
                icon="layers"
                @click="switchDisasmMode('all')"
              >
                {{ t('全部函数', 'All functions') }}
              </WlButton>
              <WlButton
                variant="tonal"
                size="sm"
                icon="download"
                :loading="disasmExportTask.pending.value"
                :disabled="!functions.length"
                @click="exportAllDisasm"
              >
                {{ t('导出全部 (.wat.txt)', 'Export all (.wat.txt)') }}
              </WlButton>
            </div>
          </div>

          <div class="wl-disasm-toolbar">
            <WlInput
              v-model="disasmSearch"
              size="sm"
              prefix-icon="search"
              clearable
              :placeholder="t('按函数名或 #编号筛选…', 'Filter by function name or #index…')"
              style="flex: 1; min-width: 180px; max-width: 280px;"
            />
            <template v-if="disasmMode === 'single'">
              <div style="flex: 1.4; min-width: 220px;">
                <WlSelect
                  :model-value="disasmIndex !== null ? String(disasmIndex) : ''"
                  :options="disasmSelectOptions"
                  @update:model-value="(v) => { if (v !== '') void openDisasm(Number(v)) }"
                />
              </div>
              <div class="wl-btn-row-tight">
                <WlButton
                  variant="outlined"
                  size="sm"
                  icon="chevron-left"
                  :disabled="prevDisasmIndex === null || disasmTask.pending.value"
                  :aria-label="t('上一个函数', 'Previous function')"
                  @click="prevDisasmIndex !== null && openDisasm(prevDisasmIndex)"
                />
                <WlButton
                  variant="outlined"
                  size="sm"
                  icon="chevron-right"
                  :disabled="nextDisasmIndex === null || disasmTask.pending.value"
                  :aria-label="t('下一个函数', 'Next function')"
                  @click="nextDisasmIndex !== null && openDisasm(nextDisasmIndex)"
                />
                <WlButton
                  v-if="disasmResult"
                  variant="text"
                  size="sm"
                  icon="copy"
                  @click="copyText(formatSingleDisasmText(disasmResult), t('函数反汇编', 'Function disassembly'))"
                >
                  {{ t('复制', 'Copy') }}
                </WlButton>
                <WlButton
                  v-if="disasmResult"
                  variant="text"
                  size="sm"
                  icon="download"
                  @click="exportSingleDisasm"
                >
                  .wat.txt
                </WlButton>
              </div>
            </template>
            <template v-else>
              <div class="wl-btn-row-tight" style="margin-left: auto;">
                <span class="wl-section-sub wl-mono">
                  {{ t(`第 ${disasmPage} / ${disasmTotalPages} 页`, `Page ${disasmPage} / ${disasmTotalPages}`) }}
                </span>
                <WlButton
                  variant="outlined"
                  size="sm"
                  icon="chevron-left"
                  :disabled="disasmPage <= 1 || disasmAllTask.pending.value"
                  @click="loadAllDisasmPage(disasmPage - 1)"
                >
                  {{ t('上一页', 'Prev') }}
                </WlButton>
                <WlButton
                  variant="outlined"
                  size="sm"
                  icon-right="chevron-right"
                  :disabled="disasmPage >= disasmTotalPages || disasmAllTask.pending.value"
                  @click="loadAllDisasmPage(disasmPage + 1)"
                >
                  {{ t('下一页', 'Next') }}
                </WlButton>
              </div>
            </template>
          </div>

          <Transition name="wl-panel" mode="out-in">
            <div :key="disasmPanelKey" class="wl-stack">
              <template v-if="disasmMode === 'single'">
                <WlErrorState v-if="disasmTask.error.value" :title="t('无法反汇编该函数', 'Disassembly unavailable')" :message="disasmTask.error.value" :show-retry="false" />
                <WlSkeleton v-else-if="disasmTask.pending.value" variant="card" :count="2" />
                <template v-else-if="disasmResult">
                  <dl class="wl-kv">
                    <div class="wl-kv-item"><dt>{{ t('函数', 'Function') }}</dt><dd class="wl-mono">#{{ disasmResult.index }} · {{ disasmResult.name }}</dd></div>
                    <div class="wl-kv-item"><dt>{{ t('体积 / 指令数', 'Size / Instructions') }}</dt><dd>{{ formatBytes(disasmResult.sizeBytes) }} · {{ disasmResult.instructionCount }} ops<template v-if="disasmResult.truncated"> ({{ t('已截断', 'truncated') }})</template></dd></div>
                    <div class="wl-kv-item">
                      <dt>{{ t('调用目标 (Callees)', 'Calls') }}</dt>
                      <dd>
                        <div v-if="disasmResult.calls.length" class="wl-chip-row">
                          <button
                            v-for="callee in disasmResult.calls"
                            :key="`callee-${callee}`"
                            type="button"
                            class="wl-disasm-call-chip wl-mono"
                            :disabled="!functionIndexSet.has(callee)"
                            @click="functionIndexSet.has(callee) && openDisasm(callee)"
                          >
                            #{{ callee }}
                          </button>
                        </div>
                        <span v-else class="wl-kv-empty">—</span>
                      </dd>
                    </div>
                    <div class="wl-kv-item">
                      <dt>{{ t('调用方 (Callers)', 'Called by') }}</dt>
                      <dd>
                        <div v-if="disasmResult.callers.length" class="wl-chip-row">
                          <button
                            v-for="caller in disasmResult.callers"
                            :key="`caller-${caller}`"
                            type="button"
                            class="wl-disasm-call-chip wl-mono"
                            :disabled="!functionIndexSet.has(caller)"
                            @click="functionIndexSet.has(caller) && openDisasm(caller)"
                          >
                            #{{ caller }}
                          </button>
                        </div>
                        <span v-else class="wl-kv-empty">—</span>
                      </dd>
                    </div>
                    <div v-if="disasmResult.locals.length" class="wl-kv-item is-wide"><dt>Locals</dt><dd class="wl-mono">{{ disasmResult.locals.join(', ') }}</dd></div>
                  </dl>
                  <div class="wl-disasm-box">
                    <div v-for="(inst, i) in disasmResult.instructions" :key="i" class="wl-disasm-row">
                      <span class="wl-disasm-off">0x{{ inst.offset.toString(16).padStart(4, '0') }}</span>
                      <span>{{ '  '.repeat(inst.depth) }}{{ inst.text }}</span>
                    </div>
                  </div>
                </template>
                <WlEmptyState v-else compact icon="terminal" :title="t('选择函数查看反汇编', 'Select a function to disassemble')" :description="t('从上方下拉框选择函数、切换到「全部函数」，或在「函数」页签点击反汇编。', 'Pick a function above, switch to All functions, or click Disasm from the Functions tab.')" />
              </template>

              <template v-else>
                <WlErrorState v-if="disasmAllTask.error.value" :title="t('无法反汇编整模块', 'Full-module disassembly unavailable')" :message="disasmAllTask.error.value" :show-retry="false" />
                <WlSkeleton v-else-if="disasmAllTask.pending.value" variant="card" :count="3" />
                <template v-else-if="disasmAllResult">
                  <div class="wl-spread">
                    <span class="wl-section-sub">
                      {{
                        t(
                          `当前显示第 ${disasmAllResult.offset + 1}–${disasmAllResult.offset + disasmAllResult.functions.length} 个函数（共 ${disasmAllResult.totalFunctions} 个）· 本页 ${disasmAllResult.totalInstructions} 条指令`,
                          `Showing functions ${disasmAllResult.offset + 1}–${disasmAllResult.offset + disasmAllResult.functions.length} of ${disasmAllResult.totalFunctions} · ${disasmAllResult.totalInstructions} ops on page`,
                        )
                      }}
                    </span>
                    <WlBadge v-if="disasmAllResult.truncated" variant="warning">{{ t('部分长函数已截断，完整内容请点导出', 'Some large functions truncated; export for full text') }}</WlBadge>
                  </div>
                  <div v-if="visibleAllDisasmFunctions.length" class="wl-stack">
                    <div v-for="fn in visibleAllDisasmFunctions" :key="fn.index" class="wl-disasm-fn-card">
                      <div class="wl-spread">
                        <div class="wl-row">
                          <WlBadge variant="neutral" class="wl-mono">#{{ fn.index }}</WlBadge>
                          <strong class="wl-mono">{{ fn.name }}</strong>
                          <span class="wl-section-sub">{{ formatBytes(fn.sizeBytes) }} · {{ fn.instructionCount }} ops<template v-if="fn.truncated"> ({{ t('截断', 'truncated') }})</template></span>
                        </div>
                        <div class="wl-btn-row-tight">
                          <WlButton variant="text" size="sm" icon="terminal" @click="openDisasm(fn.index)">{{ t('单独查看', 'Focus') }}</WlButton>
                          <WlButton variant="text" size="sm" icon="copy" @click="copyText(formatSingleDisasmText(fn), `#${fn.index} ${fn.name}`)">{{ t('复制', 'Copy') }}</WlButton>
                        </div>
                      </div>
                      <div v-if="fn.locals.length" class="wl-section-sub wl-mono">locals: {{ fn.locals.join(', ') }}</div>
                      <div class="wl-disasm-box" style="max-height: 260px;">
                        <div v-for="(inst, i) in fn.instructions" :key="i" class="wl-disasm-row">
                          <span class="wl-disasm-off">0x{{ inst.offset.toString(16).padStart(4, '0') }}</span>
                          <span>{{ '  '.repeat(inst.depth) }}{{ inst.text }}</span>
                        </div>
                      </div>
                    </div>
                  </div>
                  <WlEmptyState v-else compact icon="search" :title="t('当前页没有匹配的函数', 'No matching functions on this page')" :description="t('可清除筛选词、翻页，或切换到「单函数」模式搜索全部函数。', 'Clear the filter, switch pages, or use Single mode to search across all functions.')" />
                </template>
                <WlEmptyState v-else compact icon="layers" :title="t('暂无反汇编数据', 'No disassembly loaded')" :description="t('点击上方分页或导出全部查看整模块指令。', 'Use pagination above or Export all to inspect the module.')" />
              </template>
            </div>
          </Transition>
        </template>

        <template v-else-if="activeTab === 'size'">
          <div class="wl-kpi-grid">
            <WlKpiCard :label="t('总大小', 'Total size')" :value="formatBytes(size?.totalBytes)" :sub="t('输入 wasm', 'Input wasm')" />
            <WlKpiCard :label="t('Sections 合计', 'Sections total')" :value="formatBytes(size?.sectionBytes)" sub="header + sections" />
            <WlKpiCard label="Code" :value="formatBytes(size?.codeBytes)" :sub="t('函数体合计', 'Function bodies total')" />
            <WlKpiCard label="Data / Custom" :value="formatBytes((size?.dataBytes || 0) + (size?.customSectionBytes || 0))" :sub="t('数据段与自定义段', 'Data and custom sections')" />
            <WlKpiCard :label="t('AOT 产物', 'AOT artifacts')" :value="artifacts.length" :sub="formatBytes(artifacts.reduce((sum: number, item: any) => sum + item.sizeBytes, 0))" />
          </div>
          <div class="wl-grid-2">
            <WlChartCard unit="bytes" nested :title="sectionPieTitle" :option="sectionPieOption" :empty="sections.length === 0" height="290px" aria-label="size donut" />
            <WlChartCard unit="bytes" nested title="Sunburst · Section → Function" :option="sunburstOption" :empty="sections.length === 0" height="290px" aria-label="sunburst" @chart-click="onTreemapClick" />
          </div>
          <WlChartCard unit="bytes" nested :title="t('AOT 产物大小对比', 'AOT artifact size comparison')" :subtitle="t('与同一输入 wasm 的体积对比', 'Size compared with the same input wasm')" :option="artifactBarOption" :empty="artifacts.length === 0" :empty-title="t('暂无 AOT 产物', 'No AOT artifacts')" height="340px" aria-label="artifact size comparison" />
          <WlTable :columns="artifactColumns" :rows="artifacts" row-key="sha256" searchable :search-fields="['sha256', 'profileId', 'format', 'backend', 'target']" :search-placeholder="t('搜索格式、Backend、目标或摘要', 'Search format, Backend, target, or digest')" :page-size="15" empty-icon="package" :empty-text="t('暂无同输入 AOT 产物', 'No same-input AOT artifacts')">
            <template #cell-format="{ row }"><WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge></template>
            <template #cell-backend="{ row }"><WlBadge v-if="row.backend" :variant="backendVariant(row.backend)">{{ row.backend }}</WlBadge><span v-else class="wl-cell-empty">{{ t('无', '—') }}</span></template>
            <template #cell-target="{ row }"><WlBadge v-if="row.target" :variant="targetVariant(row.target)">{{ targetTagLabel(row.target) }}</WlBadge><span v-else class="wl-cell-empty">{{ t('通用', 'Any') }}</span></template>
          </WlTable>
          <WlChartCard unit="bytes" nested :title="t('Top Sections（按大小）', 'Top Sections (by size)')" :option="sectionBarOption" :empty="sections.length === 0" height="290px" aria-label="size sections bar" />
        </template>
      </WlVerticalTabs>
    </section>
  </div>

  <WlDialog :open="!!viewingCustom" :title="viewingCustom ? `Custom Section · ${viewingCustom.name}` : ''" @close="viewingCustom = null">
    <div v-if="viewingCustom" class="wl-stack">
      <dl class="wl-kv">
        <div class="wl-kv-item"><dt>Name</dt><dd class="wl-mono">{{ viewingCustom.name }}</dd></div>
        <div class="wl-kv-item"><dt>Offset / Size</dt><dd class="wl-mono">0x{{ viewingCustom.offset.toString(16) }} · {{ formatBytes(viewingCustom.sizeBytes) }}</dd></div>
      </dl>
      <div v-if="viewingCustom.textPreview">
        <div class="wl-spread" style="margin-bottom: 6px;">
          <strong class="wl-field-label">UTF-8 Preview</strong>
          <WlButton variant="text" size="sm" icon="copy" @click="copyText(viewingCustom.textPreview!, 'Custom section text')">{{ t('复制文本', 'Copy text') }}</WlButton>
        </div>
        <pre class="wl-code-block" style="max-height: 300px; overflow: auto;">{{ viewingCustom.textPreview }}</pre>
      </div>
      <div>
        <div class="wl-spread" style="margin-bottom: 6px;">
          <strong class="wl-field-label">Hex Preview (first 64 bytes)</strong>
          <WlButton variant="text" size="sm" icon="copy" @click="copyText(viewingCustom.preview || '', 'Custom section hex')">{{ t('复制 Hex', 'Copy hex') }}</WlButton>
        </div>
        <div class="wl-code-block wl-mono wl-break">{{ viewingCustom.preview || '—' }}</div>
      </div>
    </div>
  </WlDialog>
</template>
