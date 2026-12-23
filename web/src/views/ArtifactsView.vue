<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  WlBadge, WlButton, WlDialog, WlErrorState, WlKpiCard, WlPageHeader, WlSelect, WlTable, type TableColumn,
} from '../components/ui'
import { api } from '../api/services'
import type { ArtifactDetail } from '../api/types'
import { useAsyncTask } from '../composables/useAsyncTask'
import { setCachedAnalysis } from '../stores/analysisCache'
import { useConfirm } from '../stores/confirm'
import { useDownloadsStore } from '../stores/downloads'
import { useHandoffStore } from '../stores/handoff'
import { useToastStore } from '../stores/toast'
import { useClipboard } from '../composables/useClipboard'
import { artifactFilename, backendVariant, formatVariant, targetTagLabel, targetVariant } from '../utils/build'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

const router = useRouter()
const toast = useToastStore()
const copyText = useClipboard()
const downloads = useDownloadsStore()
const handoff = useHandoffStore()
const { confirm } = useConfirm()
const resource = useAsyncTask((signal) => api.artifacts.list(signal))
const detailTask = useAsyncTask((signal, sha: string) => api.artifacts.get(sha, signal))
const analysis = useAsyncTask((signal, sha: string) => api.artifacts.analyze(sha, signal))
const removal = useAsyncTask((signal, sha: string) => api.artifacts.remove(sha, signal))
const download = useAsyncTask((signal, sha: string) => api.artifacts.download(sha, signal))
const artifacts = computed(() => resource.data.value?.artifacts || [])
const loading = resource.pending
const pending = computed(() => analysis.pending.value || removal.pending.value || download.pending.value)
const error = computed(() => [resource.error.value, detailTask.error.value, analysis.error.value, removal.error.value, download.error.value].filter(Boolean).join('\n'))
const busySha = ref('')
const formatFilter = ref('ALL')
const backendFilter = ref('ALL')
const targetFilter = ref('ALL')
const detailOpen = ref(false)
const detail = computed<ArtifactDetail | null>(() => detailTask.data.value)

const formatOptions = computed(() => [{ label: t('全部格式', 'All formats'), value: 'ALL' }, ...['CWASM', 'PWASM', 'RAW_WASM'].map((value) => ({ label: value, value }))])
const backendOptions = computed(() => [{ label: t('全部 Backend', 'All Backends'), value: 'ALL' }, ...['CRANELIFT', 'PULLEY'].map((value) => ({ label: value, value }))])
const targetOptions = computed(() => {
  const unique = [...new Set(artifacts.value.map((a) => a.normalizedTarget).filter((v): v is string => Boolean(v)))].sort()
  return [{ label: t('全部目标', 'All targets'), value: 'ALL' }, ...unique.map((value) => ({ label: targetTagLabel(value), value }))]
})
const hasFilters = computed(() => formatFilter.value !== 'ALL' || backendFilter.value !== 'ALL' || targetFilter.value !== 'ALL')
const filtered = computed(() => artifacts.value.filter((item) =>
  (formatFilter.value === 'ALL' || item.format === formatFilter.value)
  && (backendFilter.value === 'ALL' || item.backend === backendFilter.value)
  && (targetFilter.value === 'ALL' || item.normalizedTarget === targetFilter.value),
))
const totalBytes = computed(() => filtered.value.reduce((sum, item) => sum + item.sizeBytes, 0))
const formatCount = computed(() => new Set(artifacts.value.map((item) => item.format)).size)
const searchFields = ['sha256', 'profileId', 'sourceJob', 'normalizedTarget', 'format', 'backend']
const columns = computed<TableColumn[]>(() => [
  { key: 'format', label: t('格式', 'Format'), sortable: true, compact: true },
  { key: 'backend', label: 'Backend', sortable: true, compact: true },
  { key: 'normalizedTarget', label: t('目标架构', 'Target'), compact: true },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'sourceJob', label: t('来源任务', 'Source job'), compact: true },
  { key: 'createdAt', label: t('创建时间', 'Created'), compact: true, format: (value) => formatTime(value) },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
])

function load() { return resource.run() }
function resetFilters() { formatFilter.value = 'ALL'; backendFilter.value = 'ALL'; targetFilter.value = 'ALL' }

async function openDetail(sha: string) {
  detailOpen.value = true
  await detailTask.run(sha)
}

async function downloadArtifact(sha: string, format: string) {
  if (pending.value) return
  busySha.value = sha
  const filename = artifactFilename(sha, format)
  const dlId = downloads.begin({ kind: 'artifact', name: filename, detail: format })
  const result = await download.run(sha)
  if (result.ok) {
    downloads.finish(dlId, { sizeBytes: result.value.size })
    triggerDownload(result.value, filename)
    toast.show(t('已开始下载产物', 'Started downloading artifact'), { variant: 'success' })
  } else {
    downloads.fail(dlId, download.error.value || undefined)
  }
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
  await confirm({
    title: t('删除产物', 'Delete artifact'),
    message: t('此文件可能被多个构建引用。删除后无法恢复，引用它的构建将不能再下载该文件。', 'This file may be referenced by multiple builds. Deletion cannot be undone, and builds referencing it will no longer be able to download it.'),
    detail: `${artifact.format} · ${sha}`,
    confirmText: t('确认删除', 'Delete'),
    cancelText: t('取消', 'Cancel'),
    variant: 'danger',
    onConfirm: async () => {
      busySha.value = sha
      const result = await removal.run(sha)
      busySha.value = ''
      if (!result.ok) throw new Error(removal.error.value || t('删除请求未完成', 'Delete request did not complete'))
      if (detail.value?.sha256 === sha) detailOpen.value = false
      toast.show(t('产物已删除', 'Artifact deleted'), { variant: 'success' })
      await load()
    },
  })
}

onMounted(() => {
  const handoffFilters = handoff.consumeArtifactFilters()
  if (handoffFilters) {
    if (handoffFilters.backend) backendFilter.value = handoffFilters.backend
    if (handoffFilters.target) targetFilter.value = handoffFilters.target
    if (handoffFilters.format) formatFilter.value = handoffFilters.format
  }
  void load()
})
</script>

<template>
  <WlPageHeader eyebrow="Artifact Store" :title="t('产物仓库', 'Artifact Store')" :description="t('按内容摘要管理 AOT 与原始 Wasm。支持按摘要、Profile、目标快速检索与引用详情查看。', 'Manage AOT and raw Wasm artifacts by content digest, with digest/Profile search and reference inspection.')">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">{{ t('刷新', 'Refresh') }}</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" :title="t('产物请求或操作失败', 'Artifact request or operation failed')" :message="error" @retry="load" />
  <div class="wl-kpi-grid">
    <WlKpiCard :label="t('当前筛选', 'Current filter')" icon="package" :value="resource.data.value ? filtered.length : '—'" :sub="t(`已加载 ${artifacts.length} 件产物`, `Loaded ${artifacts.length} artifacts`)" />
    <WlKpiCard :label="t('筛选产物体积', 'Filtered artifact size')" icon="cache" :value="resource.data.value ? formatBytes(totalBytes) : '—'" :sub="t('相同摘要只保留一份文件', 'One file is kept per identical digest')" />
    <WlKpiCard :label="t('已覆盖格式', 'Formats covered')" icon="layers" :value="resource.data.value ? t(`${formatCount} 种`, `${formatCount} formats`) : '—'" sub="CWASM · PWASM · RAW_WASM" />
  </div>
  <section class="wl-card wl-card-spaced">
    <div class="wl-toolbar">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">{{ t('产物列表', 'Artifact list') }}</h2>
        <span class="wl-section-sub">{{ t('点击任意行可查看完整摘要、Profile ID 及引用构建/签名包。', 'Click any row to inspect full SHA-256, Profile ID, and referencing builds/packages.') }}</span>
      </div>
      <div class="wl-filter-bar">
        <WlSelect :model-value="formatFilter" :options="formatOptions" size="small" :aria-label="t('格式筛选', 'Format filter')" @update:model-value="formatFilter = String($event)" />
        <WlSelect :model-value="backendFilter" :options="backendOptions" size="small" :aria-label="t('Backend 筛选', 'Backend filter')" @update:model-value="backendFilter = String($event)" />
        <WlSelect :model-value="targetFilter" :options="targetOptions" size="small" :aria-label="t('目标筛选', 'Target filter')" @update:model-value="targetFilter = String($event)" />
        <WlButton v-if="hasFilters" variant="text" size="sm" icon="close" @click="resetFilters">{{ t('清除筛选', 'Clear filters') }}</WlButton>
      </div>
    </div>
    <WlTable
      :columns="columns"
      :rows="filtered"
      row-key="sha256"
      :loading="loading"
      searchable
      :search-fields="searchFields"
      clickable-rows
      :page-size="15"
      :aria-label="t('产物列表', 'Artifact list')"
      :search-placeholder="t('搜索摘要、目标、Profile 或来源任务', 'Search digest, target, Profile, or source job')"
      empty-icon="package"
      :empty-text="hasFilters && artifacts.length ? t('筛选条件没有匹配产物', 'No artifacts match the filters') : t('还没有产物', 'No artifacts yet')"
      :empty-description="hasFilters && artifacts.length ? t('清除或放宽筛选后重试。', 'Clear or broaden the filters and try again.') : t('提交构建任务后，生成的产物会出现在这里。', 'Artifacts appear here after build jobs complete.')"
      @row-click="(row) => openDetail(row.sha256)"
    >
      <template #empty-action><WlButton v-if="hasFilters && artifacts.length" variant="outlined" size="sm" @click="resetFilters">{{ t('清除筛选', 'Clear filters') }}</WlButton><WlButton v-else variant="primary" size="sm" icon="plus" to="/builds">{{ t('新建构建', 'New build') }}</WlButton></template>
      <template #cell-format="{ row }"><WlBadge :variant="formatVariant(row.format)">{{ row.format }}</WlBadge></template>
      <template #cell-backend="{ row }"><WlBadge v-if="row.backend" :variant="backendVariant(row.backend)">{{ row.backend }}</WlBadge><span v-else class="wl-cell-empty">{{ t('无', '—') }}</span></template>
      <template #cell-normalizedTarget="{ row }"><WlBadge v-if="row.normalizedTarget" :variant="targetVariant(row.normalizedTarget)">{{ targetTagLabel(row.normalizedTarget) }}</WlBadge><span v-else class="wl-cell-empty">{{ t('通用', 'Any') }}</span></template>
      <template #cell-sourceJob="{ row }"><WlButton v-if="row.sourceJob" variant="text" size="sm" :to="`/builds/${row.sourceJob}`" @click.stop>{{ shortHash(row.sourceJob, 10) }}</WlButton><span v-else class="wl-cell-empty">{{ t('手动', 'Manual') }}</span></template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row-tight" @click.stop>
          <WlButton variant="tonal" size="sm" icon="download" :disabled="pending" @click="downloadArtifact(row.sha256, row.format)">{{ t('下载', 'Download') }}</WlButton>
          <WlButton variant="outlined" size="sm" icon="wasm" :loading="analysis.pending.value && busySha === row.sha256" :disabled="pending" @click="analyzeArtifact(row.sha256)">{{ t('分析', 'Analyze') }}</WlButton>
          <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.sha256" data-wl-tooltip-mono="true" :aria-label="t('复制 SHA-256', 'Copy SHA-256')" @click="copyText(row.sha256, 'SHA-256')" />
          <WlButton variant="danger" size="sm" icon="delete" :disabled="pending" @click="removeArtifact(row.sha256)">{{ t('删除', 'Delete') }}</WlButton>
        </div>
      </template>
    </WlTable>
  </section>

  <WlDialog :open="detailOpen" :title="t('产物元数据与引用详情', 'Artifact metadata & references')" @close="detailOpen = false">
    <div v-if="detail" class="wl-stack">
      <dl class="wl-kv">
        <div class="wl-kv-item"><dt>{{ t('格式', 'Format') }}</dt><dd><WlBadge :variant="formatVariant(detail.format)">{{ detail.format }}</WlBadge></dd></div>
        <div class="wl-kv-item"><dt>{{ t('大小', 'Size') }}</dt><dd>{{ formatBytes(detail.sizeBytes) }}</dd></div>
        <div class="wl-kv-item"><dt>Backend</dt><dd>{{ detail.backend || '—' }}</dd></div>
        <div class="wl-kv-item"><dt>{{ t('目标平台', 'Target') }}</dt><dd>{{ detail.normalizedTarget || '—' }}</dd></div>
        <div class="wl-kv-item is-wide"><dt>SHA-256</dt><dd class="wl-inline-digest"><span class="wl-mono wl-break">{{ detail.sha256 }}</span><WlButton variant="text" size="sm" icon="copy" @click="copyText(detail.sha256, 'SHA-256')" /></dd></div>
        <div v-if="detail.profileId" class="wl-kv-item is-wide"><dt>Profile ID</dt><dd class="wl-inline-digest"><span class="wl-mono wl-break">{{ detail.profileId }}</span><WlButton variant="text" size="sm" icon="copy" @click="copyText(detail.profileId, 'Profile ID')" /></dd></div>
      </dl>
      <div>
        <h4 class="wl-field-label" style="margin-bottom: 6px;">{{ t('引用该产物的构建任务', 'Referencing build jobs') }} ({{ detail.referencingJobs?.length || 0 }})</h4>
        <div v-if="detail.referencingJobs?.length" class="wl-pill-filter-row">
          <WlButton v-for="j in detail.referencingJobs" :key="j.id" variant="tonal" size="sm" :to="`/builds/${j.id}`" @click="detailOpen = false">
            {{ j.inputName }} · {{ shortHash(j.id, 8) }}
          </WlButton>
        </div>
        <p v-else class="wl-section-sub">{{ t('无构建记录引用此产物（可被孤立产物清理回收）。', 'Not referenced by any build record (eligible for orphan cleanup).') }}</p>
      </div>
      <div>
        <h4 class="wl-field-label" style="margin-bottom: 6px;">{{ t('引用该产物的签名包', 'Referencing signed packages') }} ({{ detail.referencingPackages?.length || 0 }})</h4>
        <div v-if="detail.referencingPackages?.length" class="wl-pill-filter-row">
          <WlBadge v-for="p in detail.referencingPackages" :key="p.sha256" variant="info">{{ p.pluginId || shortHash(p.sha256, 10) }} @ {{ p.version || '—' }}</WlBadge>
        </div>
        <p v-else class="wl-section-sub">{{ t('尚未被任何本地签名包引用。', 'Not referenced by any local signed package.') }}</p>
      </div>
    </div>
  </WlDialog>
</template>
