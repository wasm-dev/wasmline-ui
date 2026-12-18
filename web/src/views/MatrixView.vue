<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import WlChart from '../components/WlChart.vue'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import WlSelect from '../components/WlSelect.vue'
import WlReveal from '../components/WlReveal.vue'
import { getJson } from '../api/client'
import { useThemeStore } from '../stores/theme'
import { formatBytes, shortHash } from '../utils/format'

const theme = useThemeStore()
const catalog = ref<any>(null)
const artifacts = ref<any[]>([])
const loading = ref(false)
const error = ref('')

const lookupVersion = ref('')
const lookupBackend = ref('')
const lookupProfileId = ref('')
const lookupTarget = ref('')
const lookupResults = ref<any[] | null>(null)
const lookuping = ref(false)

const targetOptions = ['pulley32', 'pulley64', 'x86_64-linux', 'aarch64-linux', 'aarch64-android', 'aarch64-macos', 'x86_64-windows']
const backendOptions = [{ label: '全部', value: '' }, { label: 'CRANELIFT', value: 'CRANELIFT' }, { label: 'PULLEY', value: 'PULLEY' }]
const targetSelectOptions = [{ label: '全部', value: '' }, ...targetOptions.map((target) => ({ label: target, value: target }))]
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
  { key: 'aotGeneration', label: 'Generation', align: 'right' },
  { key: 'fromWasmlineVersion', label: 'From Wasmline' },
  { key: 'wasmtimeDistributionVersion', label: 'Wasmtime distribution' },
  { key: 'changedBackends', label: 'Changed backends', format: (value) => (value || []).join(', ') },
  { key: 'profileIdsByBackend', label: 'Profiles', format: (value) => Object.entries(value || {}).map(([key, id]) => `${key}: ${shortHash(String(id), 14)}`).join(' · ') },
]
const profileColumns: TableColumn[] = [
  { key: 'artifactBackend', label: 'Backend' },
  { key: 'wasmtimeVersion', label: 'Wasmtime' },
  { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'wasmtimeSourceRevision', label: 'Revision', mono: true, format: (value) => shortHash(value, 14) },
  { key: 'compileProfileSchemaVersion', label: 'Schema', align: 'right' },
  { key: 'introducedInWasmlineVersion', label: 'Introduced' },
  { key: 'id', label: 'Profile ID', mono: true, format: (value) => shortHash(value, 26) },
]
const lookupColumns: TableColumn[] = [
  { key: 'generation', label: 'Generation', align: 'right' },
  { key: 'profile', label: 'Profile', format: (value) => `${value?.artifactBackend} · ${value?.wasmtimeVersion} · ${shortHash(value?.id, 18)}` },
  { key: 'backendEpoch', label: 'Backend epoch', align: 'right' },
  { key: 'fromWasmlineVersion', label: 'From' },
  { key: 'assets', label: 'Compiler assets', format: (value) => `${(value || []).length} 个 buildHost` },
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
  const data: [number, number, number][] = []
  entries.forEach((entry: any, y: number) => {
    xs.forEach((target, x) => {
      data.push([x, y, targetAvailable(entry.profile.id, target) ? 1 : 0])
    })
  })
  const primary = theme.scheme.primary || '#006A6B'
  const base = theme.scheme.surfaceContainer || '#E9F0EE'
  const onSurface = theme.scheme.onSurfaceVariant || '#51625C'
  return {
    tooltip: { position: 'top', formatter: (params: any) => `${ys[params.value[1]]}<br/>${xs[params.value[0]]} · ${params.value[2] ? '已有产物' : '缺失'}` },
    grid: { left: 100, right: 20, top: 16, bottom: 66, containLabel: false },
    xAxis: { type: 'category', data: xs, splitArea: { show: true }, axisLabel: { rotate: 28, fontSize: 10, color: onSurface } },
    yAxis: { type: 'category', data: ys, splitArea: { show: true }, axisLabel: { fontSize: 10, color: onSurface } },
    visualMap: { min: 0, max: 1, calculable: false, orient: 'horizontal', left: 'center', bottom: 4, inRange: { color: [base, primary] }, text: ['可用', '缺失'], textStyle: { fontSize: 10 } },
    series: [{ type: 'heatmap', data, label: { show: true, formatter: (params: any) => (params.value[2] ? '✓' : '—'), fontSize: 11 }, itemStyle: { borderColor: theme.scheme.surface || '#fff', borderWidth: 2 } }],
  }
})

const barOption = computed(() => {
  const entries = matrixRows.value
  const labels = entries.map((entry: any) => `${entry.profile.artifactBackend} · G${entry.generation}`)
  return {
    tooltip: { trigger: 'axis' },
    grid: { left: 12, right: 18, top: 16, bottom: 54, containLabel: true },
    xAxis: { type: 'category', data: labels, axisLabel: { rotate: 24, fontSize: 10 } },
    yAxis: { type: 'value', minInterval: 1 },
    series: [{ type: 'bar', barMaxWidth: 28, data: entries.map((entry: any) => entry.backendEpoch + 1), name: 'Profile epoch' }],
  }
})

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
    const data = await getJson(`/api/matrix${
      params.toString() ? `?${params.toString()}` : ''
    }`)
    lookupResults.value = data.matrix || []
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    lookuping.value = false
  }
}

onMounted(load)
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Compatibility Matrix</div>
      <h1 class="wl-page-title">兼容矩阵与 Catalog</h1>
      <p class="wl-section-desc">按 Wasmline 版本区间、AOT generation、profile ID、backend 与目标平台查询兼容关系；矩阵严格按完整 profile 匹配，不修改已发布历史。</p>
    </div>
    <button class="wl-btn wl-btn-outlined" type="button" :disabled="loading" @click="load"><span v-if="loading" class="wl-spinner"></span>刷新</button>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>
  <div class="wl-kpi-grid">
    <div class="wl-kpi-card"><span class="wl-kpi-label">当前 Wasmline</span><span class="wl-kpi-value">{{ info.currentWasmlineVersion || '—' }}</span><span class="wl-kpi-sub">最小支持 {{ info.minimumSupportedWasmlineVersion || '—' }}</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">Generation</span><span class="wl-kpi-value">{{ ranges.length }}</span><span class="wl-kpi-sub">严格递增、不可改写</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">AOT Profile</span><span class="wl-kpi-value">{{ profiles.length }}</span><span class="wl-kpi-sub">sha256 摘要精确匹配</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">Catalog 校验</span><span class="wl-kpi-value" style="font-size: 18px;"><span class="wl-badge" :class="catalog?.validation?.ok ? 'wl-badge-success' : 'wl-badge-error'">{{ catalog?.validation?.ok ? '通过' : '失败' }}</span></span><span class="wl-kpi-sub">{{ catalog?.validation?.error || 'profile ID 与 append-only 规则一致' }}</span></div>
  </div>

  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>兼容查询</span><span class="wl-card-sub">调用 /api/matrix</span></div>
    <div class="wl-form-grid" style="grid-template-columns: repeat(4, minmax(0, 1fr));">
      <div class="wl-field"><label>Wasmline 版本</label><input v-model="lookupVersion" class="wl-input" placeholder="1.0.0-beta3" /></div>
      <div class="wl-field"><label>Backend</label><WlSelect v-model="lookupBackend" :options="backendOptions" aria-label="Backend 筛选" /></div>
      <div class="wl-field"><label>Profile ID</label><input v-model="lookupProfileId" class="wl-input" placeholder="sha256:…" /></div>
      <div class="wl-field"><label>目标平台</label><WlSelect v-model="lookupTarget" :options="targetSelectOptions" aria-label="目标平台筛选" /></div>
    </div>
    <div class="wl-btn-row">
      <button class="wl-btn wl-btn-primary" type="button" :disabled="lookuping" @click="lookup"><span v-if="lookuping" class="wl-spinner"></span>查询</button>
      <button class="wl-btn wl-btn-text" type="button" @click="lookupResults = null">清除结果</button>
    </div>
    <WlReveal :show="!!lookupResults">
      <div v-if="lookupResults" class="wl-stack">
        <div class="wl-card-sub">匹配 {{ lookupResults.length }} 条 profile 记录</div>
        <WlDataTable :columns="lookupColumns" :rows="lookupResults" :row-key="lookupRowKey" empty-text="没有匹配的 profile" />
      </div>
    </WlReveal>
  </div>

  <div class="wl-grid-2">
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>产物覆盖热力图</span><span class="wl-card-sub">profile × target（来自产物仓库）</span></div>
      <WlChart :option="heatmapOption" height="360px" aria-label="compatibility heatmap" />
    </div>
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>Profile Epochs</span><span class="wl-card-sub">按 changedBackends 推导</span></div>
      <WlChart :option="barOption" height="360px" aria-label="profile epochs" />
    </div>
  </div>

  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>版本区间与 Generation</span><span class="wl-card-sub">{{ ranges.length }} 档</span></div>
    <WlDataTable :columns="rangeColumns" :rows="ranges" row-key="aotGeneration" empty-text="catalog 无区间" />
  </div>

  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>Profiles</span><span class="wl-card-sub">{{ profiles.length }} 个不可变 profile</span></div>
    <WlDataTable :columns="profileColumns" :rows="profiles" row-key="id" searchable search-placeholder="搜索 profile、backend 或 Wasmtime 版本" empty-text="无 profile" />
  </div>

  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>Profile 矩阵明细</span><span class="wl-card-sub">{{ matrixRows.length }} 条</span></div>
    <div class="wl-grid-3">
      <div v-for="entry in matrixRows" :key="`${entry.generation}-${entry.profile.id}`" class="wl-card" style="background: var(--wl-surface);">
        <div class="wl-row" style="justify-content: space-between;"><span class="wl-badge wl-badge-primary">G{{ entry.generation }}</span><span class="wl-badge wl-badge-neutral">{{ entry.profile.artifactBackend }}</span></div>
        <div class="wl-card-title" style="margin: 10px 0 6px; font-size: 14px;">Wasmtime {{ entry.profile.wasmtimeVersion }}</div>
        <div class="wl-card-sub wl-break">{{ entry.profile.wasmtimeDistributionVersion }} · epoch {{ entry.backendEpoch }}</div>
        <div class="wl-card-sub wl-break" style="margin-top: 6px;">profile: {{ entry.profile.id }}</div>
        <div class="wl-card-sub" style="margin-top: 8px;">编译器资产：{{ (entry.compilerAssets || []).map((asset: any) => asset.buildHost).join(', ') }}</div>
      </div>
    </div>
  </div>
</template>
