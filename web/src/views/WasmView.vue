<script setup lang="ts">
import { computed } from 'vue'
import { WlBadge, WlButton, WlChartCard, WlEmptyState, WlErrorState, WlFileDropzone, WlKpiCard,
  WlPageHeader, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn, type VerticalTabItem } from '../components/ui'
import { useWasmAnalysis } from '../features/analysis/useWasmAnalysis'
import { useClipboard } from '../composables/useClipboard'
import { useToastStore } from '../stores/toast'
import { backendVariant, formatVariant, targetTagLabel, targetVariant } from '../utils/build'
import { formatBytes, formatPercent, shortHash } from '../utils/format'
import { t } from '../i18n'

const toast = useToastStore()
const copyText = useClipboard()
const { selectedFile, loading, error, report, activeTab, analyzeSelected, refresh, retry, canRetry, overlapping,
  sectionPieOption, sectionBarOption, treemapOption, sunburstOption, functionBarOption, artifactBarOption } = useWasmAnalysis()
const wasm = computed(() => report.value?.wasm || null)
const size = computed(() => report.value?.size || null)
const artifacts = computed(() => report.value?.artifacts || [])
const sections = computed(() => wasm.value?.sections || [])
const functions = computed(() => wasm.value?.functions || [])
const importsList = computed(() => wasm.value?.imports || [])
const exportsList = computed(() => wasm.value?.exports || [])
const customSections = computed(() => wasm.value?.customSections || [])
const topFunctions = computed(() => size.value?.topFunctions?.length ? size.value.topFunctions.map((fn) => ({ ...fn, sizeBytes: fn.bytes })) : [...functions.value].sort((a, b) => b.sizeBytes - a.sizeBytes).slice(0, 20))
const featureBadges = computed(() => wasm.value?.features || [])
const tabItems = computed<VerticalTabItem[]>(() => [
  { id: 'overview', label: t('总览', 'Overview'), icon: 'overview' }, { id: 'sections', label: 'Sections', icon: 'layers', count: sections.value.length },
  { id: 'imports', label: 'Imports', icon: 'import', count: importsList.value.length }, { id: 'exports', label: 'Exports', icon: 'export', count: exportsList.value.length },
  { id: 'functions', label: 'Functions', icon: 'code', count: functions.value.length }, { id: 'custom', label: 'Custom', icon: 'tag', count: customSections.value.length },
  { id: 'size', label: t('大小与 AOT', 'Size & AOT'), icon: 'chart', count: artifacts.value.length },
])
const sectionColumns = computed<TableColumn[]>(() => [
  { key: 'id', label: 'ID', align: 'right' }, { key: 'name', label: 'Section' }, { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'percentage', label: t('占比', 'Share'), align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'itemCount', label: t('条目数', 'Items'), align: 'right', format: (value) => value ?? '—' },
])
const importColumns = computed<TableColumn[]>(() => [{ key: 'module', label: 'Module', sortable: true }, { key: 'name', label: 'Name', sortable: true }, { key: 'kind', label: 'Kind' }, { key: 'typeDesc', label: 'Type', mono: true }])
const exportColumns = computed<TableColumn[]>(() => [{ key: 'name', label: 'Name', sortable: true }, { key: 'kind', label: 'Kind' }, { key: 'index', label: 'Index', align: 'right', sortable: true }])
const functionColumns = computed<TableColumn[]>(() => [
  { key: 'index', label: 'Index', align: 'right', sortable: true }, { key: 'name', label: 'Function', sortable: true }, { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: t('占比', 'Share'), align: 'right', sortable: true, format: (value) => formatPercent(value) }, { key: 'instructionCount', label: t('指令数', 'Instructions'), align: 'right', sortable: true },
])
const customColumns = computed<TableColumn[]>(() => [{ key: 'name', label: 'Custom Section', sortable: true }, { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` }, { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'preview', label: t('预览', 'Preview'), mono: true, format: (value) => shortHash(value || '', 36) }])
const artifactColumns = computed<TableColumn[]>(() => [
  { key: 'format', label: t('格式', 'Format'), compact: true }, { key: 'backend', label: 'Backend', compact: true }, { key: 'target', label: 'Target', compact: true },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'ratioToInput', label: t('相对输入', 'vs Input'), align: 'right', sortable: true, format: (value) => value == null ? '—' : `${(Number(value) * 100).toFixed(1)}%` },
])
const fileSizeSub = computed(() => {
  if (!wasm.value) return ''
  const codeShare = wasm.value.fileSize > 0 ? formatPercent((wasm.value.codeBytes / wasm.value.fileSize) * 100) : '0.0%'
  return t(`${sections.value.length} 个段 · 代码占比 ${codeShare}`, `${sections.value.length} sections · code ${codeShare}`)
})
const sectionPieTitle = computed(() => overlapping.value ? t('Section 大小（记录合计超过文件）', 'Section sizes (records exceed file)') : t('Section 占比', 'Section share'))
</script>

<template>
  <WlPageHeader
    eyebrow="Wasm Analyzer"
    :title="t('Wasm 与大小分析', 'Wasm & Size Analysis')"
    :description="t('分析 Core Module / Component 的结构、函数、特性与大小，比较同一输入的 AOT 产物。', 'Analyze the structure, functions, features, and size of a Core Module / Component, and compare AOT artifacts from the same input.')"
  ><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" :disabled="!report" @click="refresh">{{ t('刷新报告', 'Refresh report') }}</WlButton></template></WlPageHeader>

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
          :hint="t('自动解析段偏移、函数指令数、扩展特性与同输入 AOT 产物', 'Automatically parses section offsets, function instruction counts, extension features, and same-input AOT artifacts')"
          :disabled="loading"
          @reject="(msg) => toast.show(msg)"
        />
      </div>
      <WlButton
        variant="primary"
        icon="wasm"
        :loading="loading"
        :disabled="!selectedFile"
        @click="analyzeSelected"
      >
        {{ loading ? t('分析中…', 'Analyzing…') : t('开始分析', 'Analyze') }}
      </WlButton>
    </div>
  </section>

  <template v-if="loading && !wasm">
    <WlSkeleton variant="kpi" :count="6" />
    <WlSkeleton variant="card" :count="5" />
  </template>

  <Transition name="wl-page" mode="out-in">
    <WlEmptyState
      v-if="!loading && !wasm"
      key="wasm-empty"
      icon="wasm"
      :title="t('上传 Wasm 开始分析', 'Upload a Wasm file to start')"
      :description="t('分析报告涵盖 Section 结构、导入导出、函数体积、特性推断、Treemap / Sunburst 与 AOT 产物对比。', 'The report covers Section structure, imports/exports, function sizes, inferred features, Treemap / Sunburst, and AOT artifact comparison.')"
    />

    <div v-else-if="wasm" key="wasm-report" class="wl-stack-lg">
      <div class="wl-kpi-grid wl-kpi-grid-3">
        <WlKpiCard :label="t('文件大小', 'File size')" icon="file" :value="formatBytes(wasm.fileSize)" :sub="fileSizeSub" />
        <WlKpiCard :label="t('模块类型', 'Module type')" icon="wasm" :value="wasm.kind || '—'" size="sm" :sub="`${wasm.encoding} · version ${wasm.version}`" />
        <WlKpiCard :label="t('格式校验', 'Validation')" icon="shield" :sub="wasm.validationError || t('wasmparser 校验通过', 'wasmparser validation passed')">
          <template #value>
            <WlBadge :variant="wasm.valid ? 'success' : 'error'" dot>
              {{ wasm.valid ? t('有效', 'Valid') : t('无效', 'Invalid') }}
            </WlBadge>
          </template>
        </WlKpiCard>
        <WlKpiCard
          :label="t('函数 / 代码段', 'Functions / code')"
          icon="code"
          :value="wasm.functionCount ?? 0"
          :sub="`code ${formatBytes(wasm.codeBytes)} · data ${formatBytes(wasm.dataBytes)}`"
        />
        <WlKpiCard
          label="Imports / Exports"
          icon="import"
          :value="`${importsList.length} / ${exportsList.length}`"
          :sub="`types ${wasm.typeCount ?? 0} · memories ${wasm.memoryCount ?? 0}`"
        />
        <WlKpiCard
          :label="t('自定义段 / name', 'Custom / name sections')"
          icon="tag"
          :value="formatBytes(size?.customSectionBytes)"
          :sub="`name ${formatBytes(wasm.nameSectionBytes)}`"
        />
      </div>

      <WlErrorState v-if="wasm.validationError" :title="t('模块校验警告', 'Module validation warning')" :message="wasm.validationError" :show-retry="false" />
      <div v-if="overlapping" class="wl-info-box">{{ t('段记录合计超过文件大小；这里用段大小条形图，不把重叠记录算成文件占比。', 'Section records exceed the file size; a section size bar chart is shown instead of treating overlapping records as a file share.') }}</div>

      <section class="wl-card wl-card-spaced">
        <WlVerticalTabs
          v-model="activeTab"
          :items="tabItems"
          storage-key="wl-wasm-tabs-collapsed"
          :aria-label="t('Wasm 分析页签', 'Wasm analysis tabs')"
        >
          <template v-if="activeTab === 'overview'">
            <div class="wl-grid-2">
              <WlChartCard unit="bytes"
                nested
                :title="sectionPieTitle"
                :subtitle="t('按字节大小统计', 'Grouped by byte size')"
                :option="sectionPieOption"
                :empty="sections.length === 0"
                height="270px"
                aria-label="section size donut"
              />
              <WlChartCard unit="bytes"
                nested
                title="Top Sections"
                :subtitle="t('体积排名前 12', 'Top 12 by size')"
                :option="sectionBarOption"
                :empty="sections.length === 0"
                height="270px"
                aria-label="top sections bar"
              />
            </div>

            <div class="wl-panel">
              <div class="wl-section-head">
                <div class="wl-section-head-main">
                  <h3 class="wl-section-title">{{ t('Wasm Features & 摘要', 'Wasm Features & Summary') }}</h3>
                  <span class="wl-section-sub">{{ t('根据操作码与二进制结构推断', 'Inferred from opcodes and binary structure') }}</span>
                </div>
                <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="wasm.sha256" data-wl-tooltip-mono="true" @click="copyText(wasm.sha256, 'Wasm SHA-256')">{{ t('复制摘要', 'Copy digest') }}</WlButton>
              </div>
              <div class="wl-overview-summary">
                <div class="wl-overview-features">
                  <span class="wl-kv-label">{{ t('模块特性', 'Module features') }}</span>
                  <div class="wl-chip-row">
                    <WlBadge v-for="feature in featureBadges" :key="feature" variant="primary">{{ feature }}</WlBadge>
                    <span v-if="featureBadges.length === 0" class="wl-kv-empty">{{ t('未检测到扩展特性', 'No extension features') }}</span>
                  </div>
                  <span class="wl-kv-label">{{ t('字符串片段', 'String snippets') }}</span>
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
              <WlChartCard unit="bytes"
                nested
                title="Section → Function Treemap"
                :subtitle="t('嵌套展示代码段热点函数', 'Nested view of hot functions in the code section')"
                :option="treemapOption"
                :empty="sections.length === 0"
                height="340px"
                aria-label="treemap"
              />
              <WlChartCard unit="bytes"
                nested
                title="Top Functions"
                :subtitle="t('体积最大的前 15 个函数', 'Top 15 functions by size')"
                :option="functionBarOption"
                :empty="topFunctions.length === 0"
                :empty-title="t('暂无函数体数据', 'No function body data')"
                height="340px"
                aria-label="top functions bar"
              />
            </div>
          </template>

          <template v-else-if="activeTab === 'sections'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Sections</h3>
                <span class="wl-section-sub">{{ t(`点击表头排序 · 共 ${sections.length} 个 section`, `Click headers to sort · ${sections.length} sections`) }}</span>
              </div>
            </div>
            <WlTable
              :columns="sectionColumns"
              :rows="sections"
              row-key="offset"
              searchable
              :search-placeholder="t('筛选 section 名称', 'Filter section names')"
              :page-size="15"
              :empty-text="t('没有检测到 Section', 'No sections detected')"
            />
            <WlChartCard unit="bytes"
              nested
              title="Section Treemap"
              :option="treemapOption"
              :empty="sections.length === 0"
              height="340px"
              aria-label="section treemap"
            />
          </template>

          <template v-else-if="activeTab === 'imports'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Imports</h3>
                <span class="wl-section-sub">{{ t(`共 ${importsList.length} 条导入声明`, `${importsList.length} import declarations`) }}</span>
              </div>
            </div>
            <WlTable
              :columns="importColumns"
              :rows="importsList"
              searchable
              :search-placeholder="t('搜索 import module 或 name', 'Search import module or name')"
              :page-size="20"
              empty-icon="import"
              :empty-text="t('没有 Imports', 'No imports')"
              :empty-description="t('该模块未声明外部导入符号。', 'This module declares no external imports.')"
            />
          </template>

          <template v-else-if="activeTab === 'exports'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Exports</h3>
                <span class="wl-section-sub">{{ t(`共 ${exportsList.length} 条导出声明`, `${exportsList.length} export declarations`) }}</span>
              </div>
            </div>
            <WlTable
              :columns="exportColumns"
              :rows="exportsList"
              searchable
              :search-placeholder="t('搜索 export 名称', 'Search export names')"
              :page-size="20"
              empty-icon="export"
              :empty-text="t('没有 Exports', 'No exports')"
              :empty-description="t('该模块未导出函数、内存或全局符号。', 'This module exports no functions, memory, or globals.')"
            />
          </template>

          <template v-else-if="activeTab === 'functions'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Functions</h3>
                <span class="wl-section-sub">{{ t(`共 ${functions.length} 个函数体`, `${functions.length} function bodies`) }}</span>
              </div>
            </div>
            <WlTable
              :columns="functionColumns"
              :rows="functions"
              row-key="index"
              searchable
              :search-placeholder="t('搜索函数名', 'Search function names')"
              :page-size="20"
              empty-icon="code"
              :empty-text="t('没有函数体', 'No function bodies')"
              :empty-description="t('当前二进制中未解析到函数体。', 'No function bodies were parsed from this binary.')"
            />
            <WlChartCard unit="bytes"
              nested
              title="Top 15 Functions"
              :subtitle="t('按函数字节数排序', 'Sorted by function byte size')"
              :option="functionBarOption"
              :empty="topFunctions.length === 0"
              :empty-title="t('暂无函数大小图表', 'No function size chart')"
              height="380px"
              aria-label="function sizes"
            />
          </template>

          <template v-else-if="activeTab === 'custom'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Custom Sections</h3>
                <span class="wl-section-sub">{{ t(`共 ${customSections.length} 个自定义段`, `${customSections.length} custom sections`) }}</span>
              </div>
            </div>
            <WlTable
              :columns="customColumns"
              :rows="customSections"
              searchable
              :search-placeholder="t('搜索 custom section 名称', 'Search custom section names')"
              :page-size="15"
              empty-icon="tag"
              :empty-text="t('没有 Custom Sections', 'No Custom Sections')"
              :empty-description="t('该模块不包含自定义段（如 name、producers 等）。', 'This module contains no custom sections (such as name or producers).')"
            />
          </template>

          <template v-else-if="activeTab === 'size'">
            <div class="wl-kpi-grid">
              <WlKpiCard :label="t('总大小', 'Total size')" :value="formatBytes(size?.totalBytes)" :sub="t('输入 wasm', 'Input wasm')" />
              <WlKpiCard :label="t('Sections 合计', 'Sections total')" :value="formatBytes(size?.sectionBytes)" sub="header + sections" />
              <WlKpiCard label="Code" :value="formatBytes(size?.codeBytes)" :sub="t('函数体合计', 'Function bodies total')" />
              <WlKpiCard
                label="Data / Custom"
                :value="formatBytes((size?.dataBytes || 0) + (size?.customSectionBytes || 0))"
                :sub="t('数据段与自定义段', 'Data and custom sections')"
              />
              <WlKpiCard
                :label="t('AOT 产物', 'AOT artifacts')"
                :value="artifacts.length"
                :sub="formatBytes(artifacts.reduce((sum: number, item: any) => sum + item.sizeBytes, 0))"
              />
            </div>

            <div class="wl-grid-2">
              <WlChartCard unit="bytes"
                nested
                :title="sectionPieTitle"
                :option="sectionPieOption"
                :empty="sections.length === 0"
                height="290px"
                aria-label="size donut"
              />
              <WlChartCard unit="bytes"
                nested
                title="Sunburst · Section → Function"
                :option="sunburstOption"
                :empty="sections.length === 0"
                height="290px"
                aria-label="sunburst"
              />
            </div>

            <WlChartCard unit="bytes"
              nested
              :title="t('AOT 产物大小对比', 'AOT artifact size comparison')"
              :subtitle="t('与同一输入 wasm 的体积对比', 'Size compared with the same input wasm')"
              :option="artifactBarOption"
              :empty="artifacts.length === 0"
              :empty-title="t('暂无 AOT 产物', 'No AOT artifacts')"
              :empty-description="t('从构建中心上传并编译此 wasm 后，产物大小对比会出现在此处。', 'Upload and build this wasm from Build Center to see the artifact size comparison here.')"
              height="340px"
              aria-label="artifact size comparison"
            />

            <WlTable
              :columns="artifactColumns"
              :rows="artifacts"
              row-key="sha256"
              searchable
              :search-placeholder="t('搜索格式、Backend 或目标架构', 'Search format, Backend, or target')"
              :page-size="15"
              empty-icon="package"
              :empty-text="t('暂无同输入 AOT 产物', 'No same-input AOT artifacts')"
            >
              <template #cell-format="{ row }"><WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge></template>
              <template #cell-backend="{ row }"><WlBadge v-if="row.backend" :variant="backendVariant(row.backend)">{{ row.backend }}</WlBadge><span v-else class="wl-cell-empty">{{ t('无', '—') }}</span></template>
              <template #cell-target="{ row }"><WlBadge v-if="row.target" :variant="targetVariant(row.target)">{{ targetTagLabel(row.target) }}</WlBadge><span v-else class="wl-cell-empty">{{ t('通用', 'Any') }}</span></template>
            </WlTable>

            <WlChartCard unit="bytes"
              nested
              :title="t('Top Sections（按大小）', 'Top Sections (by size)')"
              :option="sectionBarOption"
              :empty="sections.length === 0"
              height="290px"
              aria-label="section size bars"
            />
          </template>
        </WlVerticalTabs>
      </section>
    </div>
  </Transition>
</template>
