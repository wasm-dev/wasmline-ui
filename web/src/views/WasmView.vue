<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import WlChart from '../components/WlChart.vue'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import WlIcon from '../components/WlIcon.vue'
import WlReveal from '../components/WlReveal.vue'
import { getJson, uploadForm } from '../api/client'
import { getCachedAnalysis, setCachedAnalysis } from '../stores/analysisCache'
import { useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatPercent, shortHash } from '../utils/format'

const route = useRoute()
const theme = useThemeStore()
const toast = useToastStore()
const fileInput = ref<HTMLInputElement | null>(null)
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
const topFunctions = computed(() => size.value?.topFunctions || [...functions.value].sort((a: any, b: any) => b.sizeBytes - a.sizeBytes).slice(0, 20))

const sectionColumns: TableColumn[] = [
  { key: 'id', label: 'ID', align: 'right' },
  { key: 'name', label: 'Section' },
  { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: '占比', align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'itemCount', label: '条目数', align: 'right', format: (value) => value ?? '—' },
]
const importColumns: TableColumn[] = [
  { key: 'module', label: 'Module' },
  { key: 'name', label: 'Name' },
  { key: 'kind', label: 'Kind' },
  { key: 'typeDesc', label: 'Type', mono: true },
]
const exportColumns: TableColumn[] = [
  { key: 'name', label: 'Name' },
  { key: 'kind', label: 'Kind' },
  { key: 'index', label: 'Index', align: 'right' },
]
const functionColumns: TableColumn[] = [
  { key: 'index', label: 'Index', align: 'right', sortable: true },
  { key: 'name', label: 'Function', sortable: true },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'percentage', label: '占比', align: 'right', sortable: true, format: (value) => formatPercent(value) },
  { key: 'instructionCount', label: '指令数', align: 'right', sortable: true },
]
const customColumns: TableColumn[] = [
  { key: 'name', label: 'Custom Section' },
  { key: 'offset', label: 'Offset', mono: true, format: (value) => `0x${Number(value).toString(16)}` },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'preview', label: '预览', mono: true, format: (value) => shortHash(value || '', 36) },
]
const artifactColumns: TableColumn[] = [
  { key: 'format', label: 'Format' },
  { key: 'backend', label: 'Backend' },
  { key: 'target', label: 'Target', mono: true },
  { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'ratioToInput', label: '相对输入', align: 'right', sortable: true, format: (value) => (value === null || value === undefined ? '—' : `${(Number(value) * 100).toFixed(1)}%`) },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 18) },
]

const sectionPieOption = computed(() => {
  const list = (size.value?.sections || sections.value).slice(0, 8)
  return {
    tooltip: { trigger: 'item', valueFormatter: (value: number) => formatBytes(value) },
    legend: { bottom: 0, type: 'scroll', textStyle: { fontSize: 11 } },
    series: [{
      type: 'pie', radius: ['42%', '70%'], center: ['50%', '42%'],
      label: { formatter: '{b}\n{d}%', fontSize: 10 },
      data: list.map((section: any) => ({ name: section.name, value: section.sizeBytes })),
    }],
  }
})

const sectionBarOption = computed(() => {
  const list = (size.value?.topSections || sections.value).slice(0, 12).slice().reverse()
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 12, right: 20, top: 10, bottom: 24, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) } },
    yAxis: { type: 'category', data: list.map((section: any) => section.name), axisLabel: { fontSize: 11 } },
    series: [{ type: 'bar', data: list.map((section: any) => section.sizeBytes), barMaxWidth: 18 }],
  }
})

const treemapOption = computed(() => {
  const sectionsList = (size.value?.sections || sections.value).slice(0, 16)
  const fnList = topFunctions.value.slice(0, 10)
  return {
    tooltip: { formatter: (params: any) => `${params.name}<br/>${formatBytes(params.value)}` },
    series: [{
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
        children: section.name === 'code' || section.id === 10
          ? fnList.map((fn: any) => ({ name: `${fn.name} #${fn.index}`, value: fn.sizeBytes }))
          : undefined,
      })),
    }],
  }
})

const sunburstOption = computed(() => {
  const sectionsList = (size.value?.sections || sections.value).slice(0, 12)
  const fnList = topFunctions.value.slice(0, 12)
  return {
    tooltip: { formatter: (params: any) => `${params.name}<br/>${formatBytes(params.value)}` },
    series: [{
      type: 'sunburst',
      radius: ['12%', '86%'],
      nodeClick: false,
      label: { fontSize: 10 },
      data: sectionsList.map((section: any) => ({
        name: section.name,
        value: section.sizeBytes,
        children: section.name === 'code' || section.id === 10
          ? fnList.map((fn: any) => ({ name: fn.name, value: fn.sizeBytes }))
          : undefined,
      })),
    }],
  }
})

const functionBarOption = computed(() => {
  const list = topFunctions.value.slice(0, 15).slice().reverse()
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 12, right: 20, top: 10, bottom: 24, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) } },
    yAxis: { type: 'category', data: list.map((fn: any) => `${fn.name} #${fn.index}`), axisLabel: { fontSize: 10 } },
    series: [{ type: 'bar', data: list.map((fn: any) => fn.sizeBytes), barMaxWidth: 16 }],
  }
})

const artifactBarOption = computed(() => {
  const list = [...artifacts.value].sort((a: any, b: any) => b.sizeBytes - a.sizeBytes).slice(0, 16)
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    legend: { bottom: 0, textStyle: { fontSize: 11 } },
    grid: { left: 12, right: 18, top: 16, bottom: 48, containLabel: true },
    xAxis: { type: 'category', data: list.map((item: any) => `${item.format} · ${item.target} · ${shortHash(item.profileId, 6)}`), axisLabel: { rotate: 28, fontSize: 9 } },
    yAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) } },
    series: [
      { name: '产物大小', type: 'bar', data: list.map((item: any) => item.sizeBytes), barMaxWidth: 24 },
      { name: '输入 wasm', type: 'bar', data: list.map(() => wasm.value?.fileSize || 0), barMaxWidth: 24 },
    ],
  }
})

const featureBadges = computed(() => wasm.value?.features || [])

function pickFile(event: Event) {
  const input = event.target as HTMLInputElement
  selectedFile.value = input.files?.[0] || null
}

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
  try {
    report.value = await getJson(`/api/analysis/${sha}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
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
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Wasm Analyzer</div>
      <h1 class="wl-page-title">Wasm 与大小分析</h1>
      <p class="wl-section-desc">解析 core module / component 的 section、import/export、函数大小、自定义段与特性；对比 AOT 产物大小，并用表格、treemap、sunburst、环形图与柱状图展示。</p>
    </div>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>

  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>上传分析</span><span class="wl-card-sub">.wasm / component wasm</span></div>
    <div class="wl-row">
      <div class="wl-dropzone" style="flex: 1; padding: 16px;" @click="fileInput?.click()">
        <input ref="fileInput" type="file" accept=".wasm" @change="pickFile" />
        <WlIcon name="wasm" :size="24" />
        <span class="wl-dropzone-title">{{ selectedFile ? selectedFile.name : '点击选择 .wasm / component.wasm' }}</span>
        <span class="wl-card-sub">{{ selectedFile ? formatBytes(selectedFile.size) : '支持 core module 与 component model 二进制' }}</span>
      </div>
      <button class="wl-btn wl-btn-primary" type="button" :disabled="loading || !selectedFile" @click="analyzeSelected"><span v-if="loading" class="wl-spinner"></span>开始分析</button>
    </div>
  </div>

  <WlReveal :show="!!wasm">
  <div v-if="wasm" class="wl-stack" style="gap: 24px;">
    <div class="wl-kpi-grid">
      <div class="wl-kpi-card"><span class="wl-kpi-label">文件大小</span><span class="wl-kpi-value">{{ formatBytes(wasm.fileSize) }}</span><span class="wl-kpi-sub wl-mono">{{ shortHash(wasm.sha256, 24) }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">类型</span><span class="wl-kpi-value" style="font-size: 18px;">{{ wasm.kind }}</span><span class="wl-kpi-sub">{{ wasm.encoding }} · version {{ wasm.version }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">校验</span><span class="wl-kpi-value" style="font-size: 18px;"><span class="wl-badge" :class="wasm.valid ? 'wl-badge-success' : 'wl-badge-error'">{{ wasm.valid ? '有效' : '无效' }}</span></span><span class="wl-kpi-sub">{{ wasm.validationError || 'wasmparser 校验通过' }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">函数 / 代码段</span><span class="wl-kpi-value">{{ wasm.functionCount }}</span><span class="wl-kpi-sub">code {{ formatBytes(wasm.codeBytes) }} · data {{ formatBytes(wasm.dataBytes) }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">Imports / Exports</span><span class="wl-kpi-value">{{ (wasm.imports || []).length }} / {{ (wasm.exports || []).length }}</span><span class="wl-kpi-sub">types {{ wasm.typeCount }} · memories {{ wasm.memoryCount }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">自定义段 / name</span><span class="wl-kpi-value">{{ formatBytes(size?.customSectionBytes) }}</span><span class="wl-kpi-sub">name {{ formatBytes(wasm.nameSectionBytes) }}</span></div>
    </div>

    <div v-if="wasm.validationError" class="wl-alert">{{ wasm.validationError }}</div>

    <div class="wl-card wl-card-spaced">
      <div class="wl-tabs">
        <button class="wl-tab" :class="{ active: activeTab === 'overview' }" type="button" @click="activeTab = 'overview'">总览</button>
        <button class="wl-tab" :class="{ active: activeTab === 'sections' }" type="button" @click="activeTab = 'sections'">Sections</button>
        <button class="wl-tab" :class="{ active: activeTab === 'imports' }" type="button" @click="activeTab = 'imports'">Imports</button>
        <button class="wl-tab" :class="{ active: activeTab === 'exports' }" type="button" @click="activeTab = 'exports'">Exports</button>
        <button class="wl-tab" :class="{ active: activeTab === 'functions' }" type="button" @click="activeTab = 'functions'">Functions</button>
        <button class="wl-tab" :class="{ active: activeTab === 'custom' }" type="button" @click="activeTab = 'custom'">Custom</button>
        <button class="wl-tab" :class="{ active: activeTab === 'size' }" type="button" @click="activeTab = 'size'">大小 / AOT</button>
      </div>
      <Transition name="wl-tab" mode="out-in">
        <div :key="activeTab" class="wl-tab-pane">

      <template v-if="activeTab === 'overview'">
        <div class="wl-grid-2">
          <div class="wl-chart-frame">
            <div class="wl-card-sub" style="margin-bottom: 10px;">Section 占比</div>
            <WlChart :option="sectionPieOption" height="280px" aria-label="section size donut" />
          </div>
          <div class="wl-chart-frame">
            <div class="wl-card-sub" style="margin-bottom: 10px;">Top Sections</div>
            <WlChart :option="sectionBarOption" height="280px" aria-label="top sections bar" />
          </div>
        </div>
        <div class="wl-card wl-card-spaced" style="background: var(--wl-surface);">
          <div class="wl-card-title" style="margin: 0;"><span>Wasm Features</span><span class="wl-card-sub">从操作码与结构推断</span></div>
          <div class="wl-chip-row">
            <span v-for="feature in featureBadges" :key="feature" class="wl-badge wl-badge-primary">{{ feature }}</span>
            <span v-if="featureBadges.length === 0" class="wl-muted">未检测到扩展特性</span>
          </div>
          <dl class="wl-kv">
            <dt>sections</dt><dd>{{ sections.length }} 个</dd>
            <dt>functions</dt><dd>{{ functions.length }} 个</dd>
            <dt>imports</dt><dd>{{ (wasm.imports || []).length }} 个</dd>
            <dt>exports</dt><dd>{{ (wasm.exports || []).length }} 个</dd>
            <dt>custom sections</dt><dd>{{ (wasm.customSections || []).length }} 个</dd>
            <dt>data segments</dt><dd>{{ wasm.dataSegmentCount }} · {{ formatBytes(wasm.dataBytes) }}</dd>
            <dt>字符串导出</dt><dd>{{ (wasm.strings || []).slice(0, 20).join(', ') || '—' }}</dd>
          </dl>
        </div>
        <div class="wl-grid-2">
          <div class="wl-chart-frame">
            <div class="wl-card-sub" style="margin-bottom: 10px;">Section → Function Treemap</div>
            <WlChart :option="treemapOption" height="360px" aria-label="treemap" />
          </div>
          <div class="wl-chart-frame">
            <div class="wl-card-sub" style="margin-bottom: 10px;">Top Functions</div>
            <WlChart :option="functionBarOption" height="360px" aria-label="top functions bar" />
          </div>
        </div>
      </template>

      <template v-else-if="activeTab === 'sections'">
        <div class="wl-card-sub">点击表头排序；{{ sections.length }} 个 section</div>
        <WlDataTable :columns="sectionColumns" :rows="sections" row-key="offset" searchable search-placeholder="筛选 section 名称" :page-size="15" />
        <div class="wl-chart-frame">
          <div class="wl-card-sub" style="margin-bottom: 10px;">Section Treemap</div>
          <WlChart :option="treemapOption" height="360px" aria-label="section treemap" />
        </div>
      </template>

      <template v-else-if="activeTab === 'imports'">
        <div class="wl-card-sub">{{ (wasm.imports || []).length }} 个 import</div>
        <WlDataTable :columns="importColumns" :rows="wasm.imports || []" searchable search-placeholder="搜索 import module 或 name" :page-size="20" empty-text="没有 imports" />
      </template>

      <template v-else-if="activeTab === 'exports'">
        <div class="wl-card-sub">{{ (wasm.exports || []).length }} 个 export</div>
        <WlDataTable :columns="exportColumns" :rows="wasm.exports || []" searchable search-placeholder="搜索 export 名称" :page-size="20" empty-text="没有 exports" />
      </template>

      <template v-else-if="activeTab === 'functions'">
        <div class="wl-card-sub">{{ functions.length }} 个函数</div>
        <WlDataTable :columns="functionColumns" :rows="functions" row-key="index" searchable search-placeholder="搜索函数名" :page-size="20" empty-text="没有函数体" />
        <div class="wl-chart-frame">
          <div class="wl-card-sub" style="margin-bottom: 10px;">Top 15 Functions</div>
          <WlChart :option="functionBarOption" height="420px" aria-label="function sizes" />
        </div>
      </template>

      <template v-else-if="activeTab === 'custom'">
        <div class="wl-card-sub">{{ (wasm.customSections || []).length }} 个 custom section</div>
        <WlDataTable :columns="customColumns" :rows="wasm.customSections || []" searchable search-placeholder="搜索 custom section" :page-size="15" empty-text="没有 custom sections" />
      </template>

      <template v-else-if="activeTab === 'size'">
        <div class="wl-kpi-grid">
          <div class="wl-kpi-card"><span class="wl-kpi-label">总大小</span><span class="wl-kpi-value">{{ formatBytes(size?.totalBytes) }}</span><span class="wl-kpi-sub">输入 wasm</span></div>
          <div class="wl-kpi-card"><span class="wl-kpi-label">Sections 合计</span><span class="wl-kpi-value">{{ formatBytes(size?.sectionBytes) }}</span><span class="wl-kpi-sub">header + sections</span></div>
          <div class="wl-kpi-card"><span class="wl-kpi-label">Code</span><span class="wl-kpi-value">{{ formatBytes(size?.codeBytes) }}</span><span class="wl-kpi-sub">函数体合计</span></div>
          <div class="wl-kpi-card"><span class="wl-kpi-label">Data / Custom</span><span class="wl-kpi-value">{{ formatBytes((size?.dataBytes || 0) + (size?.customSectionBytes || 0)) }}</span><span class="wl-kpi-sub">数据与自定义段</span></div>
          <div class="wl-kpi-card"><span class="wl-kpi-label">AOT 产物</span><span class="wl-kpi-value">{{ artifacts.length }}</span><span class="wl-kpi-sub">{{ formatBytes(artifacts.reduce((sum: number, item: any) => sum + item.sizeBytes, 0)) }}</span></div>
        </div>
        <div class="wl-grid-2">
          <div class="wl-chart-frame">
            <div class="wl-card-sub" style="margin-bottom: 10px;">Section 占比</div>
            <WlChart :option="sectionPieOption" height="300px" aria-label="size donut" />
          </div>
          <div class="wl-chart-frame">
            <div class="wl-card-sub" style="margin-bottom: 10px;">Sunburst · Section → Function</div>
            <WlChart :option="sunburstOption" height="300px" aria-label="sunburst" />
          </div>
        </div>
        <div class="wl-chart-frame">
          <div class="wl-card-sub" style="margin-bottom: 10px;">AOT 产物大小对比（同一输入）</div>
          <WlChart v-if="artifacts.length" :option="artifactBarOption" height="360px" aria-label="artifact size comparison" />
          <div v-else class="wl-state-box"><div class="wl-state-title">暂无 AOT 产物</div><div class="wl-state-hint">从构建中心上传并编译此 wasm 后，产物大小会出现在这里。</div></div>
        </div>
        <div class="wl-card-sub">AOT 产物明细</div>
        <WlDataTable :columns="artifactColumns" :rows="artifacts" row-key="sha256" searchable search-placeholder="搜索 format、target、profile" :page-size="15" empty-text="暂无同输入 AOT 产物" />
        <div class="wl-card-sub">Top Sections（按大小）</div>
        <WlChart :option="sectionBarOption" height="300px" aria-label="section size bars" />
      </template>
        </div>
      </Transition>
    </div>
  </div>
  </WlReveal>
  <WlReveal :show="!wasm">
    <div v-if="!wasm" class="wl-state-box">
      <div class="wl-state-title">上传 wasm 开始分析</div>
      <div class="wl-state-hint">分析报告包含结构、导入导出、函数大小、可读特性、treemap/sunburst 与 AOT 产物对比。</div>
    </div>
  </WlReveal>
</template>
