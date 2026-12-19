<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import {
  WlBadge,
  WlButton,
  WlChartCard,
  WlEmptyState,
  WlErrorState,
  WlFileDropzone,
  WlKpiCard,
  WlPageHeader,
  WlSkeleton,
  WlTable,
  WlVerticalTabs,
  type TableColumn,
  type VerticalTabItem,
} from '../components/ui'
import { getJson, uploadForm } from '../api/client'
import { getCachedAnalysis, setCachedAnalysis } from '../stores/analysisCache'
import { useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatPercent, shortHash } from '../utils/format'

const route = useRoute()
const theme = useThemeStore()
const toast = useToastStore()
const selectedFile = ref<File | null>(null)
const loading = ref(false)
const error = ref('')
const report = ref<any>(null)
const activeTab = ref('overview')

const wasm = computed(() => report.value?.wasm || null)
const size = computed(() => report.value?.size || null)
const artifacts = computed(() => report.value?.artifacts || [])
const sections = computed(() => wasm.value?.sections || [])
const functions = computed(() => wasm.value?.functions || [])
const importsList = computed(() => wasm.value?.imports || [])
const exportsList = computed(() => wasm.value?.exports || [])
const customSections = computed(() => wasm.value?.customSections || [])
const topFunctions = computed(
  () => size.value?.topFunctions || [...functions.value].sort((a: any, b: any) => b.sizeBytes - a.sizeBytes).slice(0, 20),
)
const featureBadges = computed(() => wasm.value?.features || [])

const tabItems = computed<VerticalTabItem[]>(() => [
  { id: 'overview', label: '总览', icon: 'overview' },
  { id: 'sections', label: 'Sections', icon: 'layers', count: sections.value.length },
  { id: 'imports', label: 'Imports', icon: 'import', count: importsList.value.length },
  { id: 'exports', label: 'Exports', icon: 'export', count: exportsList.value.length },
  { id: 'functions', label: 'Functions', icon: 'code', count: functions.value.length },
  { id: 'custom', label: 'Custom', icon: 'tag', count: customSections.value.length },
  { id: 'size', label: '大小与 AOT', icon: 'chart', count: artifacts.value.length },
])

const sectionColumns: TableColumn[] = [
  { key: 'id', label: 'ID', align: 'right' },
  { key: 'name', label: 'Section' },
  { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: '占比', align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'itemCount', label: '条目数', align: 'right', format: (value) => value ?? '—' },
]

const importColumns: TableColumn[] = [
  { key: 'module', label: 'Module', sortable: true },
  { key: 'name', label: 'Name', sortable: true },
  { key: 'kind', label: 'Kind' },
  { key: 'typeDesc', label: 'Type', mono: true },
]

const exportColumns: TableColumn[] = [
  { key: 'name', label: 'Name', sortable: true },
  { key: 'kind', label: 'Kind' },
  { key: 'index', label: 'Index', align: 'right', sortable: true },
]

const functionColumns: TableColumn[] = [
  { key: 'index', label: 'Index', align: 'right', sortable: true },
  { key: 'name', label: 'Function', sortable: true },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: '占比', align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'instructionCount', label: '指令数', align: 'right', sortable: true },
]

const customColumns: TableColumn[] = [
  { key: 'name', label: 'Custom Section', sortable: true },
  { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'preview', label: '预览', mono: true, format: (value) => shortHash(value || '', 36) },
]

const artifactColumns: TableColumn[] = [
  { key: 'format', label: '格式' },
  { key: 'backend', label: 'Backend' },
  { key: 'target', label: 'Target', mono: true },
  { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  {
    key: 'ratioToInput',
    label: '相对输入',
    align: 'right',
    sortable: true,
    format: (value) => (value === null || value === undefined ? '—' : `${(Number(value) * 100).toFixed(1)}%`),
  },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 18) },
]

const sectionPieOption = computed(() => {
  const list = (size.value?.sections || sections.value).slice(0, 8)
  const total = wasm.value?.fileSize || size.value?.totalBytes || 0
  const listTotal = list.reduce((sum: number, section: any) => sum + Number(section.sizeBytes || 0), 0)
  const shareByName: Record<string, number> = {}
  for (const section of list) {
    shareByName[section.name] = listTotal ? Math.round((Number(section.sizeBytes || 0) / listTotal) * 1000) / 10 : 0
  }
  return {
    tooltip: {
      trigger: 'item',
      formatter: (params: any) => `${params.marker}${params.name}<br/>${formatBytes(params.value)} · ${params.percent}%`,
    },
    legend: {
      bottom: 0,
      left: 'center',
      itemGap: 10,
      formatter: (name: string) => `${name} ${shareByName[name] ?? 0}%`,
    },
    title: {
      text: formatBytes(total),
      subtext: '总大小',
      left: 'center',
      top: '27%',
      textAlign: 'center',
      textStyle: { fontSize: 15, fontWeight: 700, color: theme.scheme.onSurface || undefined },
      subtextStyle: { fontSize: 10, color: theme.scheme.onSurfaceVariant || undefined },
    },
    series: [
      {
        type: 'pie',
        radius: ['52%', '74%'],
        center: ['50%', '42%'],
        avoidLabelOverlap: true,
        label: { show: false },
        labelLine: { show: false },
        data: list.map((section: any) => ({ name: section.name, value: section.sizeBytes })),
      },
    ],
  }
})

const sectionBarOption = computed(() => {
  const list = (size.value?.topSections || sections.value).slice(0, 12).slice().reverse()
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 8, right: 76, top: 8, bottom: 8, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) }, splitNumber: 3 },
    yAxis: {
      type: 'category',
      data: list.map((section: any) => section.name),
      axisLabel: { fontSize: 11, width: 84, overflow: 'truncate' },
    },
    series: [
      {
        type: 'bar',
        barMaxWidth: 18,
        data: list.map((section: any) => section.sizeBytes),
        label: {
          show: true,
          position: 'right',
          formatter: (params: any) => formatBytes(params.value),
          fontSize: 10,
          color: theme.scheme.onSurfaceVariant || undefined,
        },
      },
    ],
  }
})

const treemapOption = computed(() => {
  const sectionsList = (size.value?.sections || sections.value).slice(0, 16)
  const fnList = topFunctions.value.slice(0, 10)
  return {
    tooltip: { formatter: (params: any) => `${params.name}<br/>${formatBytes(params.value)}` },
    series: [
      {
        type: 'treemap',
        roam: false,
        breadcrumb: { show: false },
        nodeClick: false,
        upperLabel: { show: true, height: 24, fontSize: 11 },
        levels: [
          { itemStyle: { borderColor: theme.scheme.surface || '#fff', borderWidth: 2, gapWidth: 2 } },
          { itemStyle: { borderColor: theme.scheme.surface || '#fff', borderWidth: 1, gapWidth: 1 } },
        ],
        data: sectionsList.map((section: any) => ({
          name: section.name,
          value: section.sizeBytes,
          children:
            section.name === 'code' || section.id === 10
              ? fnList.map((fn: any) => ({ name: `${fn.name} #${fn.index}`, value: fn.sizeBytes }))
              : undefined,
        })),
      },
    ],
  }
})

const sunburstOption = computed(() => {
  const sectionsList = (size.value?.sections || sections.value).slice(0, 12)
  const fnList = topFunctions.value.slice(0, 12)
  return {
    tooltip: { formatter: (params: any) => `${params.name}<br/>${formatBytes(params.value)}` },
    series: [
      {
        type: 'sunburst',
        radius: ['14%', '88%'],
        nodeClick: false,
        label: { fontSize: 10, minAngle: 14 },
        data: sectionsList.map((section: any) => ({
          name: section.name,
          value: section.sizeBytes,
          children:
            section.name === 'code' || section.id === 10
              ? fnList.map((fn: any) => ({ name: fn.name, value: fn.sizeBytes }))
              : undefined,
        })),
      },
    ],
  }
})

const functionBarOption = computed(() => {
  const list = topFunctions.value.slice(0, 15).slice().reverse()
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 8, right: 20, top: 8, bottom: 8, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) }, splitNumber: 3 },
    yAxis: {
      type: 'category',
      data: list.map((fn: any) => `${fn.name} #${fn.index}`),
      axisLabel: { fontSize: 10, width: 112, overflow: 'truncate' },
    },
    series: [{ type: 'bar', data: list.map((fn: any) => fn.sizeBytes), barMaxWidth: 14 }],
  }
})

const artifactBarOption = computed(() => {
  const list = [...artifacts.value].sort((a: any, b: any) => b.sizeBytes - a.sizeBytes).slice(0, 16)
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    legend: { bottom: 0, left: 'center' },
    grid: { left: 8, right: 18, top: 16, bottom: 56, containLabel: true },
    xAxis: {
      type: 'category',
      data: list.map((item: any) => `${item.format} · ${item.target} · ${shortHash(item.profileId, 6)}`),
      axisLabel: { rotate: 22, fontSize: 9, interval: 0, width: 74, overflow: 'truncate' },
    },
    yAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) }, splitNumber: 3 },
    series: [
      { name: '产物大小', type: 'bar', data: list.map((item: any) => item.sizeBytes), barMaxWidth: 22, barGap: '18%' },
      { name: '输入 wasm', type: 'bar', data: list.map(() => wasm.value?.fileSize || 0), barMaxWidth: 22 },
    ],
  }
})

async function analyzeSelected() {
  if (!selectedFile.value) {
    toast.show('请先选择 .wasm 文件')
    return
  }
  loading.value = true
  error.value = ''
  try {
    const form = new FormData()
    form.append('file', selectedFile.value)
    const result = await uploadForm('/api/analyze/wasm', form)
    report.value = result
    setCachedAnalysis(result)
    activeTab.value = 'overview'
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function loadBySha(sha: string) {
  loading.value = true
  error.value = ''
  try {
    report.value = await getJson(`/api/analysis/${sha}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

onMounted(async () => {
  const cached = getCachedAnalysis()
  if (cached) report.value = cached
  const sha = typeof route.query.sha === 'string' ? route.query.sha : ''
  if (sha) await loadBySha(sha)
})
</script>

<template>
  <WlPageHeader
    eyebrow="Wasm Analyzer"
    title="Wasm 与大小分析"
    description="解析 core module / component 的 section、import/export、函数大小、自定义段与特性；对比 AOT 产物大小，并以表格与多维图表呈现。"
  />

  <WlErrorState v-if="error" title="Wasm 分析失败" :message="error" :show-retry="false" />

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">上传分析</h2>
        <span class="wl-section-sub">支持 core module 与 component model 二进制</span>
      </div>
    </div>

    <div class="wl-row">
      <div class="wl-row-grow">
        <WlFileDropzone
          v-model="selectedFile"
          accept=".wasm"
          icon="wasm"
          title="拖放或点击选择 .wasm / component.wasm"
          hint="自动解析段偏移、函数指令数、扩展特性与同输入 AOT 产物"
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
        {{ loading ? '分析中…' : '开始分析' }}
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
      title="上传 Wasm 开始分析"
      description="分析报告涵盖 Section 结构、导入导出、函数体积、特性推断、Treemap / Sunburst 与 AOT 产物对比。"
    />

    <div v-else-if="wasm" key="wasm-report" class="wl-stack-lg">
      <div class="wl-kpi-grid wl-kpi-grid-3">
        <WlKpiCard label="文件大小" icon="file" :value="formatBytes(wasm.fileSize)" :sub="shortHash(wasm.sha256, 24)" />
        <WlKpiCard label="模块类型" icon="wasm" :value="wasm.kind || '—'" size="sm" :sub="`${wasm.encoding} · version ${wasm.version}`" />
        <WlKpiCard label="格式校验" icon="shield" :sub="wasm.validationError || 'wasmparser 校验通过'">
          <template #value>
            <WlBadge :variant="wasm.valid ? 'success' : 'error'" dot>
              {{ wasm.valid ? '有效' : '无效' }}
            </WlBadge>
          </template>
        </WlKpiCard>
        <WlKpiCard
          label="函数 / 代码段"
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
          label="自定义段 / name"
          icon="tag"
          :value="formatBytes(size?.customSectionBytes)"
          :sub="`name ${formatBytes(wasm.nameSectionBytes)}`"
        />
      </div>

      <WlErrorState v-if="wasm.validationError" title="模块校验警告" :message="wasm.validationError" :show-retry="false" />

      <section class="wl-card wl-card-spaced">
        <WlVerticalTabs
          v-model="activeTab"
          :items="tabItems"
          storage-key="wl-wasm-tabs-collapsed"
          aria-label="Wasm 分析页签"
        >
          <template v-if="activeTab === 'overview'">
            <div class="wl-grid-2">
              <WlChartCard
                nested
                title="Section 占比"
                subtitle="按字节大小统计"
                :option="sectionPieOption"
                :empty="sections.length === 0"
                height="270px"
                aria-label="section size donut"
              />
              <WlChartCard
                nested
                title="Top Sections"
                subtitle="体积排名前 12"
                :option="sectionBarOption"
                :empty="sections.length === 0"
                height="270px"
                aria-label="top sections bar"
              />
            </div>

            <div class="wl-panel">
              <div class="wl-section-head">
                <div class="wl-section-head-main">
                  <h3 class="wl-section-title">Wasm Features &amp; 摘要</h3>
                  <span class="wl-section-sub">根据操作码与二进制结构推断</span>
                </div>
              </div>
              <div class="wl-overview-summary">
                <div class="wl-overview-features">
                  <span class="wl-kv-label">模块特性</span>
                  <div class="wl-chip-row">
                    <WlBadge v-for="feature in featureBadges" :key="feature" variant="primary">{{ feature }}</WlBadge>
                    <span v-if="featureBadges.length === 0" class="wl-section-sub">未检测到扩展特性</span>
                  </div>
                  <span class="wl-kv-label">字符串片段</span>
                  <p class="wl-overview-strings">{{ (wasm.strings || []).slice(0, 20).join(', ') || '—' }}</p>
                </div>
                <dl class="wl-kv wl-kv-cards">
                  <dt>Sections</dt><dd>{{ sections.length }} 个</dd>
                  <dt>Functions</dt><dd>{{ functions.length }} 个</dd>
                  <dt>Imports</dt><dd>{{ importsList.length }} 个</dd>
                  <dt>Exports</dt><dd>{{ exportsList.length }} 个</dd>
                  <dt>Custom Sections</dt><dd>{{ customSections.length }} 个</dd>
                  <dt>Data Segments</dt><dd>{{ wasm.dataSegmentCount }} · {{ formatBytes(wasm.dataBytes) }}</dd>
                </dl>
              </div>
            </div>

            <div class="wl-grid-2">
              <WlChartCard
                nested
                title="Section → Function Treemap"
                subtitle="嵌套展示代码段热点函数"
                :option="treemapOption"
                :empty="sections.length === 0"
                height="340px"
                aria-label="treemap"
              />
              <WlChartCard
                nested
                title="Top Functions"
                subtitle="体积最大的前 15 个函数"
                :option="functionBarOption"
                :empty="topFunctions.length === 0"
                empty-title="暂无函数体数据"
                height="340px"
                aria-label="top functions bar"
              />
            </div>
          </template>

          <template v-else-if="activeTab === 'sections'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Sections</h3>
                <span class="wl-section-sub">点击表头排序 · 共 {{ sections.length }} 个 section</span>
              </div>
            </div>
            <WlTable
              :columns="sectionColumns"
              :rows="sections"
              row-key="offset"
              searchable
              search-placeholder="筛选 section 名称"
              :page-size="15"
              empty-text="没有检测到 Section"
            />
            <WlChartCard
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
                <span class="wl-section-sub">共 {{ importsList.length }} 条导入声明</span>
              </div>
            </div>
            <WlTable
              :columns="importColumns"
              :rows="importsList"
              searchable
              search-placeholder="搜索 import module 或 name"
              :page-size="20"
              empty-icon="import"
              empty-text="没有 Imports"
              empty-description="该模块未声明外部导入符号。"
            />
          </template>

          <template v-else-if="activeTab === 'exports'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Exports</h3>
                <span class="wl-section-sub">共 {{ exportsList.length }} 条导出声明</span>
              </div>
            </div>
            <WlTable
              :columns="exportColumns"
              :rows="exportsList"
              searchable
              search-placeholder="搜索 export 名称"
              :page-size="20"
              empty-icon="export"
              empty-text="没有 Exports"
              empty-description="该模块未导出函数、内存或全局符号。"
            />
          </template>

          <template v-else-if="activeTab === 'functions'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Functions</h3>
                <span class="wl-section-sub">共 {{ functions.length }} 个函数体</span>
              </div>
            </div>
            <WlTable
              :columns="functionColumns"
              :rows="functions"
              row-key="index"
              searchable
              search-placeholder="搜索函数名"
              :page-size="20"
              empty-icon="code"
              empty-text="没有函数体"
              empty-description="当前二进制中未解析到函数体。"
            />
            <WlChartCard
              nested
              title="Top 15 Functions"
              subtitle="按函数字节数排序"
              :option="functionBarOption"
              :empty="topFunctions.length === 0"
              empty-title="暂无函数大小图表"
              height="380px"
              aria-label="function sizes"
            />
          </template>

          <template v-else-if="activeTab === 'custom'">
            <div class="wl-section-head">
              <div class="wl-section-head-main">
                <h3 class="wl-section-title">Custom Sections</h3>
                <span class="wl-section-sub">共 {{ customSections.length }} 个自定义段</span>
              </div>
            </div>
            <WlTable
              :columns="customColumns"
              :rows="customSections"
              searchable
              search-placeholder="搜索 custom section 名称"
              :page-size="15"
              empty-icon="tag"
              empty-text="没有 Custom Sections"
              empty-description="该模块不包含自定义段（如 name、producers 等）。"
            />
          </template>

          <template v-else-if="activeTab === 'size'">
            <div class="wl-kpi-grid">
              <WlKpiCard label="总大小" :value="formatBytes(size?.totalBytes)" sub="输入 wasm" />
              <WlKpiCard label="Sections 合计" :value="formatBytes(size?.sectionBytes)" sub="header + sections" />
              <WlKpiCard label="Code" :value="formatBytes(size?.codeBytes)" sub="函数体合计" />
              <WlKpiCard
                label="Data / Custom"
                :value="formatBytes((size?.dataBytes || 0) + (size?.customSectionBytes || 0))"
                sub="数据段与自定义段"
              />
              <WlKpiCard
                label="AOT 产物"
                :value="artifacts.length"
                :sub="formatBytes(artifacts.reduce((sum: number, item: any) => sum + item.sizeBytes, 0))"
              />
            </div>

            <div class="wl-grid-2">
              <WlChartCard
                nested
                title="Section 占比"
                :option="sectionPieOption"
                :empty="sections.length === 0"
                height="290px"
                aria-label="size donut"
              />
              <WlChartCard
                nested
                title="Sunburst · Section → Function"
                :option="sunburstOption"
                :empty="sections.length === 0"
                height="290px"
                aria-label="sunburst"
              />
            </div>

            <WlChartCard
              nested
              title="AOT 产物大小对比"
              subtitle="与同一输入 wasm 的体积对比"
              :option="artifactBarOption"
              :empty="artifacts.length === 0"
              empty-title="暂无 AOT 产物"
              empty-description="从构建中心上传并编译此 wasm 后，产物大小对比会出现在此处。"
              height="340px"
              aria-label="artifact size comparison"
            />

            <WlTable
              :columns="artifactColumns"
              :rows="artifacts"
              row-key="sha256"
              searchable
              search-placeholder="搜索 format、target 或 profile"
              :page-size="15"
              empty-icon="package"
              empty-text="暂无同输入 AOT 产物"
            />

            <WlChartCard
              nested
              title="Top Sections（按大小）"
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
