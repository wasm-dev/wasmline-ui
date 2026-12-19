<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  WlBadge,
  WlButton,
  WlErrorState,
  WlKpiCard,
  WlPageHeader,
  WlSelect,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { deleteJson, downloadBlob, getJson, postJson } from '../api/client'
import { setCachedAnalysis } from '../stores/analysisCache'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

const router = useRouter()
const toast = useToastStore()
const { confirm } = useConfirm()

const artifacts = ref<any[]>([])
const loading = ref(true)
const error = ref('')
const busySha = ref('')
const formatFilter = ref('ALL')
const backendFilter = ref('ALL')

const formatOptions = [
  { label: '全部格式', value: 'ALL' },
  { label: 'CWASM', value: 'CWASM' },
  { label: 'PWASM', value: 'PWASM' },
  { label: 'RAW_WASM', value: 'RAW_WASM' },
]

const backendOptions = [
  { label: '全部 backend', value: 'ALL' },
  { label: 'CRANELIFT', value: 'CRANELIFT' },
  { label: 'PULLEY', value: 'PULLEY' },
]

const columns: TableColumn[] = [
  { key: 'format', label: '格式', sortable: true },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'backend', label: 'Backend', sortable: true },
  { key: 'normalizedTarget', label: 'Target', mono: true, sortable: true },
  { key: 'profileId', label: 'Profile', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'sourceJob', label: '来源任务', mono: true, format: (value) => shortHash(value, 10) },
  { key: 'createdAt', label: '创建时间', sortable: true, format: (value) => formatTime(value) },
  { key: 'actions', label: '操作' },
]

const hasFilters = computed(() => formatFilter.value !== 'ALL' || backendFilter.value !== 'ALL')

const filtered = computed(() =>
  artifacts.value.filter((item) => {
    if (formatFilter.value !== 'ALL' && item.format !== formatFilter.value) return false
    if (backendFilter.value !== 'ALL' && item.backend !== backendFilter.value) return false
    return true
  }),
)

const totalBytes = computed(() => filtered.value.reduce((sum, item) => sum + Number(item.sizeBytes || 0), 0))
const formatCount = computed(() => new Set(artifacts.value.map((item) => item.format).filter(Boolean)).size)

function formatVariant(format: string): 'neutral' | 'info' | 'primary' {
  if (format === 'RAW_WASM') return 'neutral'
  if (format === 'PWASM') return 'info'
  return 'primary'
}

function resetFilters() {
  formatFilter.value = 'ALL'
  backendFilter.value = 'ALL'
}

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
  await confirm({
    title: '删除产物',
    message: '删除后该文件将从内容寻址存储中移除，且无法恢复。确认继续？',
    detail: `${row.format} · ${row.sha256}`,
    confirmText: '确认删除',
    cancelText: '取消',
    variant: 'danger',
    onConfirm: async () => {
      busySha.value = row.sha256
      try {
        await deleteJson(`/api/artifacts/${row.sha256}`)
        toast.show('产物已删除')
        await load()
      } finally {
        busySha.value = ''
      }
    },
  })
}

onMounted(load)
</script>

<template>
  <WlPageHeader
    eyebrow="Artifact Store"
    title="产物仓库"
    description="内容寻址的 .cwasm / .pwasm / raw .wasm 产物，按摘要、格式、backend、目标平台与 profile 筛选、分析或下载。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="无法获取产物列表" :message="error" @retry="load" />

  <div class="wl-kpi-grid">
    <WlKpiCard label="当前筛选数量" icon="package" :value="filtered.length" :sub="`总计 ${artifacts.length} 条产物`" />
    <WlKpiCard label="去重后体积" icon="cache" :value="formatBytes(totalBytes)" sub="内容寻址去重存储" />
    <WlKpiCard label="已覆盖格式" icon="layers" :value="`${formatCount} 种`" sub="CWASM · PWASM · RAW_WASM" />
  </div>

  <section class="wl-card wl-card-spaced">
    <div class="wl-toolbar">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">产物列表</h2>
        <span class="wl-section-sub">共显示 {{ filtered.length }} 条 · 支持下载、Wasm 分析或清理</span>
      </div>
      <div class="wl-filter-bar">
        <WlSelect
          :model-value="formatFilter"
          :options="formatOptions"
          size="small"
          aria-label="格式筛选"
          @update:model-value="formatFilter = String($event)"
        />
        <WlSelect
          :model-value="backendFilter"
          :options="backendOptions"
          size="small"
          aria-label="Backend 筛选"
          @update:model-value="backendFilter = String($event)"
        />
        <WlButton v-if="hasFilters" variant="text" size="sm" icon="close" @click="resetFilters">
          清除筛选
        </WlButton>
      </div>
    </div>

    <WlTable
      :columns="columns"
      :rows="filtered"
      row-key="sha256"
      :loading="loading && artifacts.length === 0"
      searchable
      search-placeholder="搜索 SHA-256、target、profile 或来源任务"
      :page-size="15"
      empty-icon="package"
      :empty-text="hasFilters && artifacts.length > 0 ? '当前筛选条件无匹配产物' : '还没有产物'"
      :empty-description="hasFilters && artifacts.length > 0 ? '尝试放宽格式或 Backend 筛选条件。' : '提交一次构建任务后，生成的产物会自动写入此处。'"
    >
      <template #empty-action>
        <WlButton v-if="hasFilters && artifacts.length > 0" variant="outlined" size="sm" @click="resetFilters">
          清除筛选条件
        </WlButton>
        <WlButton v-else variant="primary" size="sm" icon="plus" to="/builds">新建构建</WlButton>
      </template>

      <template #cell-format="{ row }">
        <WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge>
      </template>
      <template #cell-backend="{ row }">{{ row.backend || '—' }}</template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row-tight" @click.stop>
          <WlButton variant="tonal" size="sm" icon="download" @click="downloadArtifact(row)">下载</WlButton>
          <WlButton
            variant="outlined"
            size="sm"
            icon="wasm"
            :loading="busySha === row.sha256"
            @click="analyzeArtifact(row)"
          >
            分析
          </WlButton>
          <WlButton
            variant="danger"
            size="sm"
            icon="delete"
            :disabled="busySha === row.sha256"
            @click="removeArtifact(row)"
          >
            删除
          </WlButton>
        </div>
      </template>
    </WlTable>
  </section>
</template>
