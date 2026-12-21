<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlChartCard, WlEmptyState, WlErrorState, WlInput, WlKpiCard,
  WlPageHeader, WlSelect, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useClipboard } from '../composables/useClipboard'
import { horizontalBars } from '../features/analysis/charts'
import { useThemeStore } from '../stores/theme'
import { TARGET_OPTIONS } from '../utils/build'
import { shortHash } from '../utils/format'

const theme = useThemeStore()
const copy = useClipboard()
const catalogTask = useAsyncTask((signal) => api.catalog(signal))
const artifactsTask = useAsyncTask((signal) => api.artifacts.list(signal))
const queryTask = useAsyncTask((signal, filters: Record<string, string>) => api.matrix(filters, signal))
const catalog = catalogTask.data
const info = computed(() => catalog.value?.catalog)
const ranges = computed(() => info.value?.ranges || [])
const profiles = computed(() => catalog.value?.lock.profiles || [])
const matrix = computed(() => catalog.value?.matrix || [])
const artifacts = computed(() => artifactsTask.data.value?.artifacts || [])
const loading = computed(() => catalogTask.pending.value || artifactsTask.pending.value)
const error = computed(() => [catalogTask.error.value, artifactsTask.error.value, queryTask.error.value].filter(Boolean).join('\n'))
const activeTab = ref('query')
const lookupVersion = ref('')
const lookupBackend = ref('')
const lookupProfileId = ref('')
const lookupTarget = ref('')
const lastQuery = ref('')
const lookupResults = computed(() => queryTask.data.value?.matrix ?? null)
const tabItems = [{ id: 'query', label: '兼容查询', icon: 'search' }, { id: 'coverage', label: '产物覆盖', icon: 'chart' }, { id: 'catalog', label: 'Catalog 明细', icon: 'catalog' }]
const backendOptions = [{ label: '全部 Backend', value: '' }, { label: 'CRANELIFT', value: 'CRANELIFT' }, { label: 'PULLEY', value: 'PULLEY' }]
const targetOptions = [{ label: '全部目标', value: '' }, ...TARGET_OPTIONS.map((value) => ({ label: value, value }))]
const aliases: Record<string, string> = { 'x86_64-linux': 'x86_64-unknown-linux-gnu', 'aarch64-linux': 'aarch64-unknown-linux-gnu', 'aarch64-android': 'aarch64-linux-android', 'aarch64-macos': 'aarch64-apple-darwin', 'x86_64-windows': 'x86_64-pc-windows-msvc' }
const heatmapOption = computed(() => ({
  tooltip: { formatter: (params: any) => `${matrix.value[params.value[1]]?.profile.artifactBackend}\n${TARGET_OPTIONS[params.value[0]]} · ${params.value[2] ? '已有产物' : '没有产物'}` },
  visualMap: { show: false, min: 0, max: 1, inRange: { color: [theme.scheme.surfaceContainer, theme.scheme.primary] } },
  grid: { left: 8, right: 16, top: 12, bottom: 30, containLabel: true },
  xAxis: { type: 'category', data: TARGET_OPTIONS, axisLabel: { rotate: 24, interval: 0 } },
  yAxis: { type: 'category', data: matrix.value.map((entry) => `${entry.profile.artifactBackend} · ${shortHash(entry.profile.id, 8)}`), axisLabel: { width: 140, overflow: 'truncate' } },
  series: [{ type: 'heatmap', label: { show: true, formatter: (params: any) => params.value[2] ? '有' : '无', color: theme.scheme.onSurface },
    data: matrix.value.flatMap((entry, y) => TARGET_OPTIONS.map((target, x) => {
      const available = artifacts.value.some((artifact) => artifact.profileId === entry.profile.id && [target, aliases[target]].includes(artifact.normalizedTarget || ''))
      return { value: [x, y, available ? 1 : 0], label: { color: available ? theme.scheme.onPrimary : theme.scheme.onSurface } }
    })),
  }],
}))
const barOption = computed(() => horizontalBars(matrix.value.map((entry) => ({ name: `${entry.profile.artifactBackend} · G${entry.generation}`, value: entry.backendEpoch + 1 })), false))
const lookupColumns: TableColumn[] = [
  { key: 'generation', label: 'Generation', align: 'right', sortable: true }, { key: 'profile', label: 'Profile', format: (value) => `${value.artifactBackend} · ${value.wasmtimeVersion} · ${shortHash(value.id, 18)}` },
  { key: 'backendEpoch', label: 'Backend epoch', align: 'right' }, { key: 'fromWasmlineVersion', label: 'From' }, { key: 'assets', label: '编译器资产', format: (value, row) => `${(value || row.compilerAssets || []).length} 个 buildHost` },
]
const rangeColumns: TableColumn[] = [
  { key: 'aotGeneration', label: 'Generation', align: 'right', sortable: true }, { key: 'fromWasmlineVersion', label: 'From Wasmline' }, { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'changedBackends', label: 'Changed backends', format: (value) => (value || []).join(', ') }, { key: 'profileIdsByBackend', label: 'Profiles', format: (value) => Object.entries(value || {}).map(([name, id]) => `${name}: ${shortHash(String(id), 14)}`).join(' · ') },
]
const profileColumns: TableColumn[] = [
  { key: 'artifactBackend', label: 'Backend', sortable: true }, { key: 'wasmtimeVersion', label: 'Wasmtime' }, { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'wasmtimeSourceRevision', label: 'Revision', mono: true, format: (value) => shortHash(value, 14) }, { key: 'compileProfileSchemaVersion', label: 'Schema', align: 'right' },
  { key: 'introducedInWasmlineVersion', label: 'Introduced' }, { key: 'id', label: 'Profile ID', mono: true, format: (value) => shortHash(value, 26) },
]
async function load() { await Promise.all([catalogTask.run(), artifactsTask.run()]) }
async function lookup() {
  const filters = { wasmlineVersion: lookupVersion.value.trim(), backend: lookupBackend.value, profileId: lookupProfileId.value.trim(), target: lookupTarget.value }
  const result = await queryTask.run(filters)
  if (result.ok) lastQuery.value = Object.values(filters).filter(Boolean).join(' · ') || '全部 Profile'
}
function clearLookup() { queryTask.reset(); lookupVersion.value = ''; lookupBackend.value = ''; lookupProfileId.value = ''; lookupTarget.value = ''; lastQuery.value = '' }
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Compatibility Matrix" title="兼容矩阵" description="按 Wasmline 版本、完整 Profile ID、Backend 和目标查询兼容性。已发布的 Catalog 历史不可修改。"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" title="兼容数据请求失败" :message="error" @retry="load" />
  <WlSkeleton v-if="loading && !catalog" variant="kpi" :count="4" />
  <div v-else class="wl-kpi-grid"><WlKpiCard label="当前 Wasmline" icon="catalog" :value="info?.currentWasmlineVersion || '—'" :sub="`最小支持 ${info?.minimumSupportedWasmlineVersion || '—'}`" /><WlKpiCard label="Generation" icon="layers" :value="catalog ? ranges.length : '—'" sub="保持 append-only" /><WlKpiCard label="AOT Profile" icon="shield" :value="catalog ? profiles.length : '—'" sub="完整 SHA-256 ID 精确匹配" /><WlKpiCard label="Catalog 校验" icon="check" :sub="catalog?.validation.error || 'Profile ID 与历史规则检查'"><template #value><WlBadge v-if="catalog" :variant="catalog.validation.ok ? 'success' : 'error'" dot>{{ catalog.validation.ok ? '通过' : '失败' }}</WlBadge><span v-else>未加载</span></template></WlKpiCard></div>
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-matrix-tabs-collapsed" aria-label="兼容矩阵视图">
    <template v-if="activeTab === 'query'">
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">兼容查询</h2><span class="wl-section-sub">空条件表示查询全部，不会修改 Profile 或兼容规则。</span></div>
        <div class="wl-form-grid"><div class="wl-field"><label class="wl-field-label">Wasmline 版本</label><WlInput v-model="lookupVersion" aria-label="Wasmline 版本" placeholder="例如 1.0.0-beta3" clearable @enter="lookup" /></div><div class="wl-field"><label class="wl-field-label">Backend</label><WlSelect v-model="lookupBackend" :options="backendOptions" aria-label="Backend 筛选" /></div><div class="wl-field"><label class="wl-field-label">完整 Profile ID</label><WlInput v-model="lookupProfileId" aria-label="完整 Profile ID" placeholder="sha256:…" clearable @enter="lookup" /></div><div class="wl-field"><label class="wl-field-label">目标平台</label><WlSelect v-model="lookupTarget" :options="targetOptions" aria-label="目标平台筛选" /></div></div>
        <div class="wl-form-actions"><WlButton variant="text" icon="close" @click="clearLookup">清除条件与结果</WlButton><WlButton variant="primary" icon="search" :loading="queryTask.pending.value" @click="lookup">查询矩阵</WlButton></div>
      </section>
      <section v-if="lookupResults !== null" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">上次查询结果 · {{ lookupResults.length }} 条</h2><span class="wl-section-sub">{{ lastQuery }}</span></div><WlTable :columns="lookupColumns" :rows="lookupResults" :row-key="(row) => `${row.generation}-${row.profile.id}`" :page-size="15" aria-label="兼容查询结果" empty-icon="search" empty-text="没有匹配的 Profile" empty-description="调整版本、Backend、Profile ID 或目标后重新查询。"><template #empty-action><WlButton variant="outlined" size="sm" @click="clearLookup">清除条件</WlButton></template></WlTable></section>
    </template>
    <template v-else-if="activeTab === 'coverage'">
      <WlChartCard title="产物覆盖" subtitle="1 = 已有产物 · 0 = 没有产物；完整 Profile × Target 匹配" :option="artifactsTask.data.value && catalog ? heatmapOption : undefined" :loading="loading" :empty="!matrix.length || !artifactsTask.data.value" empty-title="覆盖数据尚不可用" empty-description="需要同时读取 Catalog 与产物列表，不能将读取失败当作缺少产物。" height="340px" />
      <WlChartCard title="Backend Epoch 数" subtitle="当前 backendEpoch 索引 + 1" :option="barOption" :empty="!matrix.length" height="300px" unit="count" />
    </template>
    <template v-else>
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">版本区间与 Generation</h2><span class="wl-section-sub">{{ ranges.length }} 个区间</span></div><WlTable :columns="rangeColumns" :rows="ranges" row-key="aotGeneration" :loading="catalogTask.pending.value" aria-label="版本区间" empty-text="没有版本区间" /></section>
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">不可变 Profiles</h2><span class="wl-section-sub">{{ profiles.length }} 个 Profile</span></div><WlTable :columns="profileColumns" :rows="profiles" row-key="id" searchable :page-size="15" aria-label="不可变 Profiles" search-placeholder="搜索 Profile、Backend 或 Wasmtime 版本" empty-text="没有 Profiles" /></section>
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">Profile 矩阵明细</h2></div><WlEmptyState v-if="!matrix.length" compact icon="matrix" title="没有矩阵明细" /><div v-else class="wl-grid-2"><article v-for="entry in matrix" :key="`${entry.generation}-${entry.profile.id}`" class="wl-matrix-card"><div class="wl-spread"><WlBadge variant="primary">G{{ entry.generation }}</WlBadge><WlBadge variant="neutral">{{ entry.profile.artifactBackend }}</WlBadge></div><h3 class="wl-matrix-card-title">Wasmtime {{ entry.profile.wasmtimeVersion }}</h3><p class="wl-section-sub">{{ entry.profile.wasmtimeDistributionVersion }} · epoch {{ entry.backendEpoch }}</p><div class="wl-matrix-profile-row" :title="entry.profile.id"><span class="wl-matrix-profile-id">{{ entry.profile.id }}</span><WlButton variant="icon" size="sm" icon="copy" aria-label="复制 Profile ID" @click="copy(entry.profile.id, 'Profile ID')" /></div><p class="wl-section-sub">Build hosts：{{ (entry.compilerAssets || []).map((asset) => asset.buildHost).join(', ') || '无' }}</p></article></div></section>
    </template>
  </WlVerticalTabs>
</template>
