<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  WlBadge,
  WlButton,
  WlChartCard,
  WlEmptyState,
  WlErrorState,
  WlInput,
  WlKpiCard,
  WlPageHeader,
  WlSelect,
  WlSkeleton,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { getJson } from '../api/client'
import { useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { shortHash } from '../utils/format'

const theme = useThemeStore()
const toast = useToastStore()
const catalog = ref<any>(null)
const artifacts = ref<any[]>([])
const loading = ref(true)
const error = ref('')

const lookupVersion = ref('')
const lookupBackend = ref('')
const lookupProfileId = ref('')
const lookupTarget = ref('')
const lookupResults = ref<any[] | null>(null)
const lookuping = ref(false)

const targetOptions = ['pulley32', 'pulley64', 'x86_64-linux', 'aarch64-linux', 'aarch64-android', 'aarch64-macos', 'x86_64-windows']
const backendOptions = [
  { label: '全部 Backend', value: '' },
  { label: 'CRANELIFT', value: 'CRANELIFT' },
  { label: 'PULLEY', value: 'PULLEY' },
]
const targetSelectOptions = [
  { label: '全部目标平台', value: '' },
  ...targetOptions.map((target) => ({ label: target, value: target })),
]
const targetAliases: Record<string, string> = {
  'x86_64-linux': 'x86_64-unknown-linux-gnu',
  'aarch64-linux': 'aarch64-unknown-linux-gnu',
  'aarch64-android': 'aarch64-linux-android',
  'aarch64-macos': 'aarch64-apple-darwin',
  'x86_64-windows': 'x86_64-pc-windows-msvc',
}

const info = computed(() => catalog.value?.catalog || {})
const lock = computed(() => catalog.value?.lock || {})
const matrix = computed(() => catalog.value?.matrix || [])
const ranges = computed(() => info.value.ranges || [])
const profiles = computed(() => lock.value.profiles || [])
const matrixRows = computed(() => matrix.value)

const rangeColumns: TableColumn[] = [
  { key: 'aotGeneration', label: 'Generation', align: 'right', sortable: true },
  { key: 'fromWasmlineVersion', label: 'From Wasmline' },
  { key: 'wasmtimeDistributionVersion', label: 'Wasmtime distribution' },
  { key: 'changedBackends', label: 'Changed backends', format: (value) => (value || []).join(', ') },
  {
    key: 'profileIdsByBackend',
    label: 'Profiles',
    format: (value) => Object.entries(value || {}).map(([key, id]) => `${key}: ${shortHash(String(id), 14)}`).join(' · '),
  },
]

const profileColumns: TableColumn[] = [
  { key: 'artifactBackend', label: 'Backend', sortable: true },
  { key: 'wasmtimeVersion', label: 'Wasmtime', sortable: true },
  { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'wasmtimeSourceRevision', label: 'Revision', mono: true, format: (value) => shortHash(value, 14) },
  { key: 'compileProfileSchemaVersion', label: 'Schema', align: 'right' },
  { key: 'introducedInWasmlineVersion', label: 'Introduced' },
  { key: 'id', label: 'Profile ID', mono: true, format: (value) => shortHash(value, 26) },
]

const lookupColumns: TableColumn[] = [
  { key: 'generation', label: 'Generation', align: 'right', sortable: true },
  { key: 'profile', label: 'Profile', format: (value) => `${value?.artifactBackend} · ${value?.wasmtimeVersion} · ${shortHash(value?.id, 18)}` },
  { key: 'backendEpoch', label: 'Backend epoch', align: 'right', sortable: true },
  { key: 'fromWasmlineVersion', label: 'From' },
  { key: 'assets', label: '编译器资产', format: (value) => `${(value || []).length} 个 buildHost` },
]

function lookupRowKey(row: Record<string, any>): string {
  return `${row.generation}-${row.profile?.id || ''}`
}

function targetAvailable(profileId: string, target: string): boolean {
  if (!profileId) return false
  const normalized = targetAliases[target] || target
  return artifacts.value.some((item) => item.profileId === profileId && (item.normalizedTarget === normalized || item.normalizedTarget === target))
}

const heatmapOption = computed(() => {
  const entries = matrixRows.value
  const xs = targetOptions
  const ys = entries.map((entry: any) => `${entry.profile.artifactBackend} · ${shortHash(entry.profile.id, 8)}`)
  const primary = theme.scheme.primary || '#006A6B'
  const base = theme.scheme.surfaceContainer || '#E9F0EE'
  const data = entries.flatMap((entry: any, y: number) =>
    xs.map((target, x) => [x, y, targetAvailable(entry.profile.id, target) ? 1 : 0] as [number, number, number]),
  )
  return {
    tooltip: {
      position: 'top',
      formatter: (params: any) => `${ys[params.value[1]]}<br/>${xs[params.value[0]]} · ${params.value[2] ? '已有产物' : '缺失'}`,
    },
    visualMap: {
      show: false,
      min: 0,
      max: 1,
      dimension: 2,
      inRange: { color: [base, primary] },
    },
    grid: { left: 8, right: 16, top: 8, bottom: 8, containLabel: true },
    xAxis: {
      type: 'category',
      data: xs,
      splitArea: { show: false },
      axisLabel: { rotate: 24, fontSize: 10, interval: 0 },
    },
    yAxis: {
      type: 'category',
      data: ys,
      splitArea: { show: false },
      axisLabel: { fontSize: 11, width: 140, overflow: 'truncate' },
    },
    series: [
      {
        type: 'heatmap',
        data,
        label: { show: true, formatter: (params: any) => (params.value[2] ? '✓' : ''), fontSize: 12, color: '#FFFFFF' },
        itemStyle: { borderRadius: 8, borderColor: theme.scheme.surface || '#fff', borderWidth: 3 },
      },
    ],
  }
})

const barOption = computed(() => {
  const entries = matrixRows.value
  const labels = entries.map((entry: any) => `${entry.profile.artifactBackend} · G${entry.generation}`)
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => `${value} epoch` },
    grid: { left: 8, right: 28, top: 8, bottom: 8, containLabel: true },
    xAxis: { type: 'value', minInterval: 1, splitNumber: 3 },
    yAxis: { type: 'category', data: labels, axisLabel: { fontSize: 11 } },
    series: [
      {
        type: 'bar',
        name: 'Profile epoch',
        barMaxWidth: 18,
        label: { show: true, position: 'right', formatter: '{c}', fontSize: 11, color: theme.scheme.onSurfaceVariant || undefined },
        data: entries.map((entry: any) => entry.backendEpoch + 1),
      },
    ],
  }
})

async function copyProfileId(id: string) {
  try {
    await navigator.clipboard.writeText(id)
    toast.show('已复制 Profile ID')
  } catch (_) {
    toast.show('复制失败')
  }
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    const [catalogData, artifactsData] = await Promise.all([getJson('/api/catalog'), getJson('/api/artifacts')])
    catalog.value = catalogData
    artifacts.value = artifactsData.artifacts || []
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function lookup() {
  lookuping.value = true
  error.value = ''
  try {
    const params = new URLSearchParams()
    if (lookupVersion.value.trim()) params.set('wasmlineVersion', lookupVersion.value.trim())
    if (lookupBackend.value) params.set('backend', lookupBackend.value)
    if (lookupProfileId.value.trim()) params.set('profileId', lookupProfileId.value.trim())
    if (lookupTarget.value) params.set('target', lookupTarget.value)
    const data = await getJson(`/api/matrix${params.toString() ? `?${params.toString()}` : ''}`)
    lookupResults.value = data.matrix || []
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    lookuping.value = false
  }
}

function clearLookup() {
  lookupVersion.value = ''
  lookupBackend.value = ''
  lookupProfileId.value = ''
  lookupTarget.value = ''
  lookupResults.value = null
}

onMounted(load)
</script>

<template>
  <WlPageHeader
    eyebrow="Compatibility Matrix"
    title="兼容矩阵与 Catalog"
    description="按 Wasmline 版本区间、AOT generation、profile ID、backend 与目标平台查询兼容关系；矩阵严格按完整 profile 匹配，不修改已发布历史。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="无法读取兼容矩阵" :message="error" @retry="load" />

  <WlSkeleton v-if="loading && !catalog" variant="kpi" :count="4" />

  <div v-else class="wl-kpi-grid">
    <WlKpiCard
      label="当前 Wasmline"
      icon="catalog"
      :value="info.currentWasmlineVersion || '—'"
      :sub="`最小支持 ${info.minimumSupportedWasmlineVersion || '—'}`"
    />
    <WlKpiCard label="Generation" icon="layers" :value="ranges.length" sub="严格递增、不可改写" />
    <WlKpiCard label="AOT Profile" icon="shield" :value="profiles.length" sub="SHA-256 摘要精确匹配" />
    <WlKpiCard
      label="Catalog 校验"
      icon="check"
      :sub="catalog?.validation?.error || 'profile ID 与 append-only 规则一致'"
    >
      <template #value>
        <WlBadge :variant="catalog?.validation?.ok ? 'success' : 'error'" dot>
          {{ catalog?.validation?.ok ? '校验通过' : catalog ? '校验失败' : '未加载' }}
        </WlBadge>
      </template>
    </WlKpiCard>
  </div>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">兼容查询</h2>
        <span class="wl-section-sub">按条件调用 /api/matrix 检索匹配的 Profile</span>
      </div>
    </div>

    <div class="wl-form-grid-4">
      <div class="wl-field">
        <label class="wl-field-label">Wasmline 版本</label>
        <WlInput v-model="lookupVersion" placeholder="例如 1.0.0-beta3" clearable @enter="lookup" />
      </div>
      <div class="wl-field">
        <label class="wl-field-label">Backend</label>
        <WlSelect
          :model-value="lookupBackend"
          :options="backendOptions"
          aria-label="Backend 筛选"
          @update:model-value="lookupBackend = String($event)"
        />
      </div>
      <div class="wl-field">
        <label class="wl-field-label">Profile ID</label>
        <WlInput v-model="lookupProfileId" placeholder="sha256:…" clearable @enter="lookup" />
      </div>
      <div class="wl-field">
        <label class="wl-field-label">目标平台</label>
        <WlSelect
          :model-value="lookupTarget"
          :options="targetSelectOptions"
          aria-label="目标平台筛选"
          @update:model-value="lookupTarget = String($event)"
        />
      </div>
    </div>

    <div class="wl-btn-row">
      <WlButton variant="primary" icon="search" :loading="lookuping" @click="lookup">查询矩阵</WlButton>
      <WlButton
        variant="outlined"
        icon="close"
        :disabled="lookupResults === null && !lookupVersion && !lookupBackend && !lookupProfileId && !lookupTarget"
        @click="clearLookup"
      >
        清除条件与结果
      </WlButton>
    </div>

    <Transition name="wl-page" mode="out-in">
      <div v-if="lookupResults !== null" key="lookup-results" class="wl-panel">
        <div class="wl-spread">
          <span class="wl-section-sub">查询结果：匹配 {{ lookupResults.length }} 条 profile 记录</span>
        </div>
        <WlTable
          :columns="lookupColumns"
          :rows="lookupResults"
          :row-key="lookupRowKey"
          empty-icon="search"
          empty-text="没有匹配的 Profile"
          empty-description="请调整 Wasmline 版本、Backend、Profile ID 或目标平台后重试。"
        >
          <template #empty-action>
            <WlButton variant="outlined" size="sm" @click="clearLookup">重置查询条件</WlButton>
          </template>
        </WlTable>
      </div>
    </Transition>
  </section>

  <div class="wl-grid-2">
    <WlChartCard
      title="产物覆盖热力图"
      subtitle="profile × target · 深色 = 已有产物 · 浅色 = 缺失"
      :option="heatmapOption"
      :loading="loading && !catalog"
      :empty="matrixRows.length === 0"
      empty-title="暂无矩阵覆盖数据"
      height="340px"
      aria-label="compatibility heatmap"
    />
    <WlChartCard
      title="Profile Epochs"
      subtitle="按 changedBackends 推导"
      :option="barOption"
      :loading="loading && !catalog"
      :empty="matrixRows.length === 0"
      empty-title="暂无 Epoch 数据"
      height="340px"
      aria-label="profile epochs"
    />
  </div>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">版本区间与 Generation</h2>
        <span class="wl-section-sub">{{ ranges.length }} 档区间</span>
      </div>
    </div>
    <WlTable :columns="rangeColumns" :rows="ranges" row-key="aotGeneration" :loading="loading && !catalog" empty-text="Catalog 暂无版本区间" />
  </section>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">Profiles</h2>
        <span class="wl-section-sub">{{ profiles.length }} 个不可变 profile</span>
      </div>
    </div>
    <WlTable
      :columns="profileColumns"
      :rows="profiles"
      row-key="id"
      :loading="loading && !catalog"
      searchable
      search-placeholder="搜索 profile ID、backend 或 Wasmtime 版本"
      empty-text="暂无不可变 Profile"
    />
  </section>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">Profile 矩阵明细</h2>
        <span class="wl-section-sub">{{ matrixRows.length }} 条组合</span>
      </div>
    </div>
    <WlEmptyState
      v-if="!loading && matrixRows.length === 0"
      compact
      icon="matrix"
      title="暂无 Profile 明细"
      description="当前 catalog 中没有可展示的矩阵条目。"
    />
    <div v-else class="wl-grid-3">
      <article v-for="entry in matrixRows" :key="`${entry.generation}-${entry.profile.id}`" class="wl-matrix-card">
        <div class="wl-spread">
          <WlBadge variant="primary">G{{ entry.generation }}</WlBadge>
          <WlBadge variant="neutral">{{ entry.profile.artifactBackend }}</WlBadge>
        </div>
        <div class="wl-stack">
          <div class="wl-matrix-card-title">Wasmtime {{ entry.profile.wasmtimeVersion }}</div>
          <div class="wl-section-sub wl-break">
            {{ entry.profile.wasmtimeDistributionVersion }} · epoch {{ entry.backendEpoch }}
          </div>
          <div class="wl-matrix-profile-row" :title="entry.profile.id">
            <span class="wl-matrix-profile-id">{{ entry.profile.id }}</span>
            <WlButton
              variant="icon"
              size="sm"
              icon="copy"
              aria-label="复制 Profile ID"
              @click="copyProfileId(entry.profile.id)"
            />
          </div>
        </div>
        <div class="wl-section-sub">
          编译器资产：{{ (entry.compilerAssets || []).map((asset: any) => asset.buildHost).join(', ') || '无' }}
        </div>
      </article>
    </div>
  </section>
</template>
