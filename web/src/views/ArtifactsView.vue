<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import WlSelect from '../components/WlSelect.vue'
import WlReveal from '../components/WlReveal.vue'
import { deleteJson, downloadBlob, getJson, postJson } from '../api/client'
import { setCachedAnalysis } from '../stores/analysisCache'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

const router = useRouter()
const toast = useToastStore()
const artifacts = ref<any[]>([])
const loading = ref(false)
const error = ref('')
const busySha = ref('')
const formatFilter = ref('ALL')
const backendFilter = ref('ALL')
const formatOptions = [
  { label: '全部格式', value: 'ALL' }, { label: 'CWASM', value: 'CWASM' }, { label: 'PWASM', value: 'PWASM' }, { label: 'RAW_WASM', value: 'RAW_WASM' },
]
const backendOptions = [
  { label: '全部 backend', value: 'ALL' }, { label: 'CRANELIFT', value: 'CRANELIFT' }, { label: 'PULLEY', value: 'PULLEY' },
]

const columns: TableColumn[] = [
  { key: 'format', label: 'Format' },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) },
  { key: 'sizeBytes', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'backend', label: 'Backend' },
  { key: 'normalizedTarget', label: 'Target', mono: true },
  { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'sourceJob', label: '来源任务', mono: true, format: (value) => shortHash(value, 10) },
  { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) },
  { key: 'actions', label: '操作' },
]

const filtered = computed(() =>
  artifacts.value.filter((item) => {
    if (formatFilter.value !== 'ALL' && item.format !== formatFilter.value) return false
    if (backendFilter.value !== 'ALL' && item.backend !== backendFilter.value) return false
    return true
  }),
)
const totalBytes = computed(() => filtered.value.reduce((sum, item) => sum + Number(item.sizeBytes || 0), 0))

async function load() {
  loading.value = true
  error.value = ''
  try {
    const data = await getJson('/api/artifacts')
    artifacts.value = data.artifacts || []
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function downloadArtifact(row: Record<string, any>) {
  try {
    const blob = await downloadBlob(`/api/artifacts/${row.sha256}/download`)
    const extension = row.format === 'RAW_WASM' ? 'wasm' : row.format === 'PWASM' ? 'pwasm' : 'cwasm'
    triggerDownload(blob, `${row.sha256}.${extension}`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  }
}

async function analyzeArtifact(row: Record<string, any>) {
  busySha.value = row.sha256
  error.value = ''
  try {
    const result = await postJson(`/api/analyze/artifact/${row.sha256}`)
    setCachedAnalysis(result)
    router.push('/wasm')
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    busySha.value = ''
  }
}

async function removeArtifact(row: Record<string, any>) {
  if (!window.confirm(`删除产物 ${shortHash(row.sha256, 16)}？文件将从内容寻址存储中移除。`)) return
  busySha.value = row.sha256
  try {
    await deleteJson(`/api/artifacts/${row.sha256}`)
    toast.show('产物已删除')
    await load()
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    busySha.value = ''
  }
}

onMounted(load)
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Artifact Store</div>
      <h1 class="wl-page-title">产物仓库</h1>
      <p class="wl-section-desc">内容寻址的 `.cwasm` / `.pwasm` / raw `.wasm` 产物，按摘要、格式、backend、目标平台和 profile 筛选并下载。</p>
    </div>
    <button class="wl-btn wl-btn-outlined" type="button" :disabled="loading" @click="load"><span v-if="loading" class="wl-spinner"></span>刷新</button>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>
  <div class="wl-kpi-grid">
    <div class="wl-kpi-card"><span class="wl-kpi-label">产物数量</span><span class="wl-kpi-value">{{ filtered.length }}</span><span class="wl-kpi-sub">共 {{ artifacts.length }} 条</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">总大小</span><span class="wl-kpi-value">{{ formatBytes(totalBytes) }}</span><span class="wl-kpi-sub">内容寻址去重后</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">Format</span><span class="wl-kpi-value" style="font-size: 16px;">CWASM · PWASM · RAW_WASM</span><span class="wl-kpi-sub">按格式过滤</span></div>
  </div>
  <div class="wl-card wl-card-spaced">
    <div class="wl-spread">
      <div class="wl-card-title" style="margin: 0;"><span>Artifacts</span><span class="wl-card-sub">点击按钮执行下载、分析或清理</span></div>
      <div class="wl-btn-row">
        <WlSelect v-model="formatFilter" :options="formatOptions" size="small" aria-label="格式筛选" />
        <WlSelect v-model="backendFilter" :options="backendOptions" size="small" aria-label="Backend 筛选" />
      </div>
    </div>
    <WlDataTable :columns="columns" :rows="filtered" row-key="sha256" searchable search-placeholder="搜索 SHA、target、profile 或任务" :page-size="15" empty-text="还没有产物">
      <template #cell-format="{ row }">
        <span class="wl-badge" :class="row.format === 'RAW_WASM' ? 'wl-badge-neutral' : row.format === 'PWASM' ? 'wl-badge-info' : 'wl-badge-primary'">{{ row.format }}</span>
      </template>
      <template #cell-backend="{ row }">{{ row.backend || '—' }}</template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row" style="gap: 6px;" @click.stop>
          <button class="wl-btn wl-btn-tonal wl-btn-sm" type="button" @click="downloadArtifact(row)">下载</button>
          <button class="wl-btn wl-btn-outlined wl-btn-sm" type="button" :disabled="busySha === row.sha256" @click="analyzeArtifact(row)">分析</button>
          <button class="wl-btn wl-btn-danger wl-btn-sm" type="button" :disabled="busySha === row.sha256" @click="removeArtifact(row)">删除</button>
        </div>
      </template>
    </WlDataTable>
  </div>
</template>
