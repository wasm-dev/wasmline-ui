<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { WlBadge, WlButton, WlErrorState, WlKpiCard, WlPageHeader, WlSelect, WlTable, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { setCachedAnalysis } from '../stores/analysisCache'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { artifactFilename, formatVariant } from '../utils/build'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

const router = useRouter()
const toast = useToastStore()
const { confirm } = useConfirm()
const resource = useAsyncTask((signal) => api.artifacts.list(signal))
const analysis = useAsyncTask((signal, sha: string) => api.artifacts.analyze(sha, signal))
const removal = useAsyncTask((signal, sha: string) => api.artifacts.remove(sha, signal))
const download = useAsyncTask((signal, sha: string) => api.artifacts.download(sha, signal))
const artifacts = computed(() => resource.data.value?.artifacts || [])
const loading = resource.pending
const pending = computed(() => analysis.pending.value || removal.pending.value || download.pending.value)
const error = computed(() => [resource.error.value, analysis.error.value, removal.error.value, download.error.value].filter(Boolean).join('\n'))
const busySha = ref('')
const formatFilter = ref('ALL')
const backendFilter = ref('ALL')
const formatOptions = [{ label: '全部格式', value: 'ALL' }, ...['CWASM', 'PWASM', 'RAW_WASM'].map((value) => ({ label: value, value }))]
const backendOptions = [{ label: '全部 Backend', value: 'ALL' }, ...['CRANELIFT', 'PULLEY'].map((value) => ({ label: value, value }))]
const hasFilters = computed(() => formatFilter.value !== 'ALL' || backendFilter.value !== 'ALL')
const filtered = computed(() => artifacts.value.filter((item) => (formatFilter.value === 'ALL' || item.format === formatFilter.value) && (backendFilter.value === 'ALL' || item.backend === backendFilter.value)))
const totalBytes = computed(() => filtered.value.reduce((sum, item) => sum + item.sizeBytes, 0))
const formatCount = computed(() => new Set(artifacts.value.map((item) => item.format)).size)
const columns: TableColumn[] = [
  { key: 'format', label: '格式', sortable: true }, { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'backend', label: 'Backend', sortable: true },
  { key: 'normalizedTarget', label: 'Target', mono: true }, { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'sourceJob', label: '来源任务', mono: true }, { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) }, { key: 'actions', label: '操作' },
]
function load() { return resource.run() }
function resetFilters() { formatFilter.value = 'ALL'; backendFilter.value = 'ALL' }
async function downloadArtifact(sha: string, format: string) {
  if (pending.value) return
  busySha.value = sha
  const result = await download.run(sha)
  if (result.ok) { triggerDownload(result.value, artifactFilename(sha, format)); toast.show('已开始下载产物') }
  busySha.value = ''
}
async function analyzeArtifact(sha: string) {
  if (pending.value) return
  busySha.value = sha
  const result = await analysis.run(sha)
  if (result.ok) { setCachedAnalysis(result.value); await router.push('/wasm') }
  busySha.value = ''
}
async function removeArtifact(sha: string) {
  if (pending.value) return
  const artifact = artifacts.value.find((item) => item.sha256 === sha)
  if (!artifact) return
  await confirm({ title: '删除产物', message: '此文件可能被多个构建引用。删除后无法恢复，引用它的构建将不能再下载该文件。', detail: `${artifact.format} · ${sha}`, confirmText: '确认删除', cancelText: '取消', variant: 'danger',
    onConfirm: async () => {
      busySha.value = sha
      const result = await removal.run(sha)
      busySha.value = ''
      if (!result.ok) throw new Error(removal.error.value || '删除请求未完成')
      toast.show('产物已删除'); await load()
    },
  })
}
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Artifact Store" title="产物仓库" description="按内容摘要管理 AOT 与原始 Wasm。共享文件的下载、分析与删除都由当前服务端处理。"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" title="产物请求或操作失败" :message="error" @retry="load" />
  <div class="wl-kpi-grid"><WlKpiCard label="当前筛选" icon="package" :value="resource.data.value ? filtered.length : '—'" :sub="`已加载 ${artifacts.length} 件产物`" /><WlKpiCard label="筛选产物体积" icon="cache" :value="resource.data.value ? formatBytes(totalBytes) : '—'" sub="相同摘要只保留一份文件" /><WlKpiCard label="已覆盖格式" icon="layers" :value="resource.data.value ? `${formatCount} 种` : '—'" sub="CWASM · PWASM · RAW_WASM" /></div>
  <section class="wl-card wl-card-spaced">
    <div class="wl-toolbar"><div class="wl-section-head-main"><h2 class="wl-section-title">产物列表</h2><span class="wl-section-sub">下载带当前 API token；分析读取对应的原始输入 Wasm。</span></div><div class="wl-filter-bar"><WlSelect :model-value="formatFilter" :options="formatOptions" size="small" aria-label="格式筛选" @update:model-value="formatFilter = String($event)" /><WlSelect :model-value="backendFilter" :options="backendOptions" size="small" aria-label="Backend 筛选" @update:model-value="backendFilter = String($event)" /><WlButton v-if="hasFilters" variant="text" size="sm" icon="close" @click="resetFilters">清除筛选</WlButton></div></div>
    <WlTable :columns="columns" :rows="filtered" row-key="sha256" :loading="loading" searchable :page-size="15" aria-label="产物列表" search-placeholder="搜索摘要、目标、Profile 或来源任务" empty-icon="package"
      :empty-text="hasFilters && artifacts.length ? '筛选条件没有匹配产物' : '还没有产物'" :empty-description="hasFilters && artifacts.length ? '清除或放宽筛选后重试。' : '提交构建任务后，生成的产物会出现在这里。'">
      <template #empty-action><WlButton v-if="hasFilters && artifacts.length" variant="outlined" size="sm" @click="resetFilters">清除筛选</WlButton><WlButton v-else variant="primary" size="sm" icon="plus" to="/builds">新建构建</WlButton></template>
      <template #cell-format="{ row }"><WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge></template>
      <template #cell-sourceJob="{ row }"><WlButton v-if="row.sourceJob" variant="text" size="sm" :to="`/builds/${row.sourceJob}`">{{ shortHash(row.sourceJob, 10) }}</WlButton><span v-else>—</span></template>
      <template #cell-actions="{ row }"><div class="wl-btn-row-tight" @click.stop><WlButton variant="tonal" size="sm" icon="download" :disabled="pending" @click="downloadArtifact(row.sha256, row.format)">下载</WlButton><WlButton variant="outlined" size="sm" icon="wasm" :loading="analysis.pending.value && busySha === row.sha256" :disabled="pending" @click="analyzeArtifact(row.sha256)">分析</WlButton><WlButton variant="danger" size="sm" icon="delete" :disabled="pending" @click="removeArtifact(row.sha256)">删除</WlButton></div></template>
    </WlTable>
  </section>
</template>
