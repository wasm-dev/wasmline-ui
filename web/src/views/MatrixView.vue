<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { WlBadge, WlButton, WlChartCard, WlEmptyState, WlErrorState, WlInput, WlKpiCard,
  WlPageHeader, WlSelect, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useClipboard } from '../composables/useClipboard'
import { useTabQuery } from '../composables/useTabQuery'
import { horizontalBars } from '../features/analysis/charts'
import { useHandoffStore } from '../stores/handoff'
import { useThemeStore } from '../stores/theme'
import { useToastStore } from '../stores/toast'
import { backendVariant, TARGET_OPTIONS, targetTagLabel, targetVariant } from '../utils/build'
import { shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

const router = useRouter()
const theme = useThemeStore()
const toast = useToastStore()
const handoff = useHandoffStore()
const copy = useClipboard()
const catalogTask = useAsyncTask((signal) => api.catalog(signal))
const validateTask = useAsyncTask((signal) => api.validateCatalog(signal))
const exportTask = useAsyncTask((signal, fmt: 'json' | 'csv' | 'markdown') => api.matrixExport(fmt, signal))
const artifactsTask = useAsyncTask((signal) => api.artifacts.list(signal))
const queryTask = useAsyncTask((signal, filters: Record<string, string>) => api.matrix(filters, signal))
const catalog = catalogTask.data
const info = computed(() => catalog.value?.catalog)
const ranges = computed(() => info.value?.ranges || [])
const profiles = computed(() => catalog.value?.lock.profiles || [])
const matrix = computed(() => catalog.value?.matrix || [])
const artifacts = computed(() => artifactsTask.data.value?.artifacts || [])
const loading = computed(() => catalogTask.pending.value || artifactsTask.pending.value)
const error = computed(() => [catalogTask.error.value, validateTask.error.value, exportTask.error.value, artifactsTask.error.value, queryTask.error.value].filter(Boolean).join('\n'))
const activeTab = useTabQuery('query', ['query', 'coverage', 'catalog'])
const lookupVersion = ref('')
const lookupBackend = ref('')
const lookupProfileId = ref('')
const lookupTarget = ref('')
const lastQuery = ref('')
const queryRevision = ref(0)
const lookupResults = computed(() => queryTask.data.value?.matrix ?? null)
const tabItems = computed(() => [
  { id: 'query', label: t('兼容查询', 'Compatibility lookup'), icon: 'search' },
  { id: 'coverage', label: t('产物覆盖', 'Artifact coverage'), icon: 'chart' },
  { id: 'catalog', label: t('Catalog 明细', 'Catalog details'), icon: 'catalog' },
])
const backendOptions = computed(() => [{ label: t('全部 Backend', 'All Backends'), value: '' }, { label: 'CRANELIFT', value: 'CRANELIFT' }, { label: 'PULLEY', value: 'PULLEY' }])
const targetOptions = computed(() => [{ label: t('全部目标', 'All targets'), value: '' }, ...TARGET_OPTIONS.map((value) => ({ label: value, value }))])
const aliases: Record<string, string> = { 'x86_64-linux': 'x86_64-unknown-linux-gnu', 'aarch64-linux': 'aarch64-unknown-linux-gnu', 'aarch64-android': 'aarch64-linux-android', 'aarch64-macos': 'aarch64-apple-darwin', 'x86_64-windows': 'x86_64-pc-windows-msvc' }
const heatmapOption = computed(() => ({
  tooltip: { formatter: (params: any) => `${matrix.value[params.value[1]]?.profile.artifactBackend}\n${TARGET_OPTIONS[params.value[0]]} · ${params.value[2] ? t('已有产物', 'Artifact available') : t('没有产物', 'No artifact')}` },
  visualMap: { show: false, min: 0, max: 1, inRange: { color: [theme.scheme.surfaceContainer, theme.scheme.primary] } },
  grid: { left: 8, right: 16, top: 12, bottom: 30, containLabel: true },
  xAxis: { type: 'category', data: TARGET_OPTIONS, axisLabel: { rotate: 24, interval: 0 } },
  yAxis: { type: 'category', data: matrix.value.map((entry) => `${entry.profile.artifactBackend} · G${entry.generation} · ${entry.profile.wasmtimeVersion}`), axisLabel: { width: 170, overflow: 'truncate' } },
  series: [{ type: 'heatmap', label: { show: true, formatter: (params: any) => params.value[2] ? t('有', 'Yes') : t('无', 'No'), color: theme.scheme.onSurface },
    data: matrix.value.flatMap((entry, y) => TARGET_OPTIONS.map((target, x) => {
      const available = artifacts.value.some((artifact) => artifact.profileId === entry.profile.id && [target, aliases[target]].includes(artifact.normalizedTarget || ''))
      return { value: [x, y, available ? 1 : 0], label: { color: available ? theme.scheme.onPrimary : theme.scheme.onSurface } }
    })),
  }],
}))
const barOption = computed(() => horizontalBars(matrix.value.map((entry) => ({ name: `${entry.profile.artifactBackend} · G${entry.generation}`, value: entry.backendEpoch + 1 })), false))
const lookupColumns = computed<TableColumn[]>(() => [
  { key: 'generation', label: 'Generation', align: 'right', sortable: true },
  { key: 'backend', label: 'Backend', compact: true, format: (_v, row) => row.profile?.artifactBackend || '' },
  { key: 'wasmtime', label: 'Wasmtime', compact: true, format: (_v, row) => row.profile?.wasmtimeVersion || '' },
  { key: 'backendEpoch', label: 'Backend epoch', align: 'right' },
  { key: 'fromWasmlineVersion', label: 'From', compact: true },
  { key: 'assets', label: t('编译器资产', 'Compiler assets'), format: (value, row) => t(`${(value || row.compilerAssets || []).length} 个 buildHost`, `${(value || row.compilerAssets || []).length} buildHosts`) },
  { key: 'profile', label: 'Profile ID', compact: true, format: (value) => value?.id || '' },
])
const rangeColumns = computed<TableColumn[]>(() => [
  { key: 'aotGeneration', label: 'Generation', align: 'right', sortable: true }, { key: 'fromWasmlineVersion', label: 'From Wasmline', compact: true }, { key: 'wasmtimeDistributionVersion', label: 'Distribution', compact: true },
  { key: 'changedBackends', label: 'Changed backends', format: (value) => (value || []).join(', ') }, { key: 'profileIdsByBackend', label: 'Profiles', format: (value) => Object.keys(value || {}).join(' · ') },
])
const profileColumns = computed<TableColumn[]>(() => [
  { key: 'artifactBackend', label: 'Backend', sortable: true, compact: true }, { key: 'wasmtimeVersion', label: 'Wasmtime', compact: true }, { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'compileProfileSchemaVersion', label: 'Schema', align: 'right' },
  { key: 'introducedInWasmlineVersion', label: 'Introduced', compact: true },
  { key: 'id', label: 'Profile ID', compact: true },
])
async function load() { await Promise.all([catalogTask.run(), artifactsTask.run()]) }
async function lookup() {
  const filters = { wasmlineVersion: lookupVersion.value.trim(), backend: lookupBackend.value, profileId: lookupProfileId.value.trim(), target: lookupTarget.value }
  const result = await queryTask.run(filters)
  if (result.ok) {
    queryRevision.value++
    lastQuery.value = Object.values(filters).filter(Boolean).join(' · ') || t('全部 Profile', 'All Profiles')
  }
}
function clearLookup() { queryTask.reset(); lookupVersion.value = ''; lookupBackend.value = ''; lookupProfileId.value = ''; lookupTarget.value = ''; lastQuery.value = '' }
async function validateCatalogNow() {
  const res = await validateTask.run()
  if (res.ok) {
    toast.show(
      res.value.ok
        ? t('Catalog 与 Lock 完整性校验通过', 'Catalog & Lock integrity validation passed')
        : t(`校验发现 ${res.value.errors.length} 个问题`, `Validation found ${res.value.errors.length} issue(s)`),
      { variant: res.value.ok ? 'success' : 'error' },
    )
  }
}
async function exportMatrix(format: 'json' | 'csv' | 'markdown') {
  const res = await exportTask.run(format)
  if (res.ok) {
    const ext = format === 'markdown' ? 'md' : format
    triggerDownload(res.value, `wasmline-matrix.${ext}`)
    toast.show(t(`已导出矩阵 (${ext.toUpperCase()})`, `Exported matrix (${ext.toUpperCase()})`), { variant: 'success' })
  }
}
function onHeatmapClick(params: any) {
  if (!Array.isArray(params?.value) || params.value.length < 3) return
  const [x, y, available] = params.value as [number, number, number]
  const target = TARGET_OPTIONS[x]
  const entry = matrix.value[y]
  if (!target || !entry) return
  if (available) {
    handoff.artifactFilters = { backend: entry.profile.artifactBackend, target: aliases[target] || target }
    void router.push('/artifacts')
  } else {
    handoff.buildConfig = { targets: [target], backends: [entry.profile.artifactBackend] }
    toast.show(t(`已预选目标 ${target}，可直接提交构建`, `Pre-selected ${target} in Build Center`), { variant: 'info' })
    void router.push('/builds')
  }
}
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Compatibility Matrix" :title="t('兼容矩阵', 'Compatibility Matrix')" :description="t('按 Wasmline 版本、完整 Profile ID、Backend 和目标查询兼容性。点击覆盖热力图单元格可直接跳转产物或新建构建。', 'Query compatibility by Wasmline version, full Profile ID, Backend, and target. Click coverage cells to jump to artifacts or start a build.')">
    <template #actions>
      <WlButton variant="text" size="sm" icon="shield" :loading="validateTask.pending.value" @click="validateCatalogNow">{{ t('校验完整性', 'Validate') }}</WlButton>
      <WlButton variant="text" size="sm" icon="download" :disabled="exportTask.pending.value" @click="exportMatrix('csv')">CSV</WlButton>
      <WlButton variant="text" size="sm" icon="download" :disabled="exportTask.pending.value" @click="exportMatrix('markdown')">Markdown</WlButton>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">{{ t('刷新', 'Refresh') }}</WlButton>
    </template>
  </WlPageHeader>
  <Transition name="wl-panel">
    <WlErrorState v-if="error" :title="t('兼容数据请求失败', 'Compatibility data request failed')" :message="error" @retry="load" />
  </Transition>
  <Transition name="wl-panel" mode="out-in">
    <WlSkeleton v-if="loading && !catalog" key="matrix-skel" variant="kpi" :count="4" />
    <div v-else key="matrix-kpi" class="wl-kpi-grid"><WlKpiCard :label="t('当前 Wasmline', 'Current Wasmline')" icon="catalog" :value="info?.currentWasmlineVersion || '—'" :sub="t(`最小支持 ${info?.minimumSupportedWasmlineVersion || '—'}`, `Minimum supported ${info?.minimumSupportedWasmlineVersion || '—'}`)" /><WlKpiCard label="Generation" icon="layers" :value="catalog ? ranges.length : '—'" :sub="t('保持 append-only', 'Append-only')" /><WlKpiCard label="AOT Profile" icon="shield" :value="catalog ? profiles.length : '—'" :sub="t('完整 SHA-256 ID 精确匹配', 'Exact match on full SHA-256 ID')" /><WlKpiCard :label="t('Catalog 校验', 'Catalog validation')" icon="check" :sub="catalog?.validation.error || t('Profile ID 与历史规则检查', 'Profile ID and history rule checks')"><template #value><WlBadge v-if="catalog" :variant="catalog.validation.ok ? 'success' : 'error'" dot>{{ catalog.validation.ok ? t('通过', 'Pass') : t('失败', 'Fail') }}</WlBadge><span v-else>{{ t('未加载', 'Not loaded') }}</span></template></WlKpiCard></div>
  </Transition>
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-matrix-tabs-collapsed" :aria-label="t('兼容矩阵视图', 'Compatibility Matrix views')">
    <template v-if="activeTab === 'query'">
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('兼容查询', 'Compatibility lookup') }}</h2><span class="wl-section-sub">{{ t('空条件表示查询全部，不会修改 Profile 或兼容规则。', 'Empty filters query everything and never modify Profiles or compatibility rules.') }}</span></div>
        <div class="wl-form-grid"><div class="wl-field"><label class="wl-field-label">{{ t('Wasmline 版本', 'Wasmline version') }}</label><WlInput v-model="lookupVersion" :aria-label="t('Wasmline 版本', 'Wasmline version')" :placeholder="t('例如 1.0.0-beta3', 'e.g. 1.0.0-beta3')" clearable @enter="lookup" /></div><div class="wl-field"><label class="wl-field-label">Backend</label><WlSelect v-model="lookupBackend" :options="backendOptions" :aria-label="t('Backend 筛选', 'Backend filter')" /></div><div class="wl-field"><label class="wl-field-label">{{ t('完整 Profile ID', 'Full Profile ID') }}</label><WlInput v-model="lookupProfileId" :aria-label="t('完整 Profile ID', 'Full Profile ID')" placeholder="sha256:…" clearable @enter="lookup" /></div><div class="wl-field"><label class="wl-field-label">{{ t('目标平台', 'Target') }}</label><WlSelect v-model="lookupTarget" :options="targetOptions" :aria-label="t('目标平台筛选', 'Target filter')" /></div></div>
        <div class="wl-form-actions"><WlButton variant="text" icon="close" @click="clearLookup">{{ t('清除条件与结果', 'Clear filters and results') }}</WlButton><WlButton variant="primary" icon="search" :loading="queryTask.pending.value" @click="lookup">{{ queryTask.pending.value ? t('查询中…', 'Querying…') : t('查询矩阵', 'Query matrix') }}</WlButton></div>
      </section>
      <Transition name="wl-panel" mode="out-in">
        <section v-if="lookupResults !== null" :key="queryRevision" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t(`上次查询结果 · ${lookupResults.length} 条`, `Last query result · ${lookupResults.length}`) }}</h2><span class="wl-section-sub">{{ lastQuery }}</span></div><WlTable :columns="lookupColumns" :rows="lookupResults" :row-key="(row) => `${row.generation}-${row.profile.id}`" :page-size="15" :aria-label="t('兼容查询结果', 'Compatibility query results')" empty-icon="search" :empty-text="t('没有匹配的 Profile', 'No matching Profiles')" :empty-description="t('调整版本、Backend、Profile ID 或目标后重新查询。', 'Adjust version, Backend, Profile ID, or target and query again.')">
          <template #cell-generation="{ row }"><WlBadge variant="primary">G{{ row.generation }}</WlBadge></template>
          <template #cell-backend="{ row }"><WlBadge :variant="backendVariant(row.profile.artifactBackend)">{{ row.profile.artifactBackend }}</WlBadge></template>
          <template #cell-assets="{ row }">
            <div v-if="(row.assets || row.compilerAssets || []).length" class="wl-tag-group">
              <WlBadge v-for="asset in (row.assets || row.compilerAssets || [])" :key="asset.buildHost" :variant="targetVariant(asset.buildHost)">{{ targetTagLabel(asset.buildHost) }}</WlBadge>
            </div>
            <span v-else class="wl-cell-empty">{{ t('无', 'None') }}</span>
          </template>
          <template #cell-profile="{ row }"><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.profile.id" data-wl-tooltip-mono="true" @click.stop="copy(row.profile.id, 'Profile ID')">{{ t('复制 ID', 'Copy ID') }}</WlButton></template>
          <template #empty-action><WlButton variant="outlined" size="sm" @click="clearLookup">{{ t('清除条件', 'Clear filters') }}</WlButton></template>
        </WlTable></section>
      </Transition>
    </template>
    <template v-else-if="activeTab === 'coverage'">
      <WlChartCard :title="t('产物覆盖', 'Artifact coverage')" :subtitle="t('点击单元格：已有产物跳转筛选产物仓库，缺失产物跳转新建构建', 'Click any cell: covered jumps to Artifact Store, missing pre-fills Build Center')" :option="artifactsTask.data.value && catalog ? heatmapOption : undefined" :loading="loading" :empty="!matrix.length || !artifactsTask.data.value" :empty-title="t('覆盖数据尚不可用', 'Coverage data is not available yet')" :empty-description="t('需要同时读取 Catalog 与产物列表，不能将读取失败当作缺少产物。', 'Both Catalog and artifact list must load; a failed request is not treated as missing artifacts.')" height="340px" @chart-click="onHeatmapClick" />
      <WlChartCard :title="t('Backend Epoch 数', 'Backend epoch count')" :subtitle="t('当前 backendEpoch 索引 + 1', 'Current backendEpoch index + 1')" :option="barOption" :empty="!matrix.length" height="300px" unit="count" />
    </template>
    <template v-else>
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('版本区间与 Generation', 'Version ranges and Generations') }}</h2><span class="wl-section-sub">{{ t(`${ranges.length} 个区间`, `${ranges.length} ranges`) }}</span></div><WlTable :columns="rangeColumns" :rows="ranges" row-key="aotGeneration" :loading="catalogTask.pending.value" :aria-label="t('版本区间', 'Version ranges')" :empty-text="t('没有版本区间', 'No version ranges')">
        <template #cell-aotGeneration="{ row }"><WlBadge variant="primary">G{{ row.aotGeneration }}</WlBadge></template>
        <template #cell-changedBackends="{ row }"><div v-if="(row.changedBackends || []).length" class="wl-tag-group"><WlBadge v-for="b in row.changedBackends" :key="b" :variant="backendVariant(b)">{{ b }}</WlBadge></div><span v-else class="wl-cell-empty">{{ t('无变更', 'None') }}</span></template>
        <template #cell-profileIdsByBackend="{ row }"><div class="wl-tag-group"><WlButton v-for="(id, name) in (row.profileIdsByBackend || {})" :key="name" variant="text" size="sm" icon="copy" :data-wl-tooltip="String(id)" data-wl-tooltip-mono="true" @click.stop="copy(String(id), `${name} Profile ID`)">{{ name }}</WlButton></div></template>
      </WlTable></section>
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('不可变 Profiles', 'Immutable Profiles') }}</h2><span class="wl-section-sub">{{ t(`${profiles.length} 个 Profile`, `${profiles.length} Profiles`) }}</span></div><WlTable :columns="profileColumns" :rows="profiles" row-key="id" searchable :page-size="15" :aria-label="t('不可变 Profiles', 'Immutable Profiles')" :search-placeholder="t('搜索 Profile、Backend 或 Wasmtime 版本', 'Search Profile, Backend, or Wasmtime version')" :empty-text="t('没有 Profiles', 'No Profiles')">
        <template #cell-artifactBackend="{ row }"><WlBadge :variant="backendVariant(row.artifactBackend)">{{ row.artifactBackend }}</WlBadge></template>
        <template #cell-id="{ row }"><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.id" data-wl-tooltip-mono="true" @click.stop="copy(row.id, 'Profile ID')">{{ t('复制 ID', 'Copy ID') }}</WlButton></template>
      </WlTable></section>
      <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('Profile 矩阵明细', 'Profile matrix details') }}</h2></div><WlEmptyState v-if="!matrix.length" compact icon="matrix" :title="t('没有矩阵明细', 'No matrix details')" /><div v-else class="wl-grid-2"><article v-for="entry in matrix" :key="`${entry.generation}-${entry.profile.id}`" class="wl-matrix-card"><div class="wl-spread"><WlBadge variant="primary">G{{ entry.generation }}</WlBadge><WlBadge :variant="backendVariant(entry.profile.artifactBackend)">{{ entry.profile.artifactBackend }}</WlBadge></div><h3 class="wl-matrix-card-title">Wasmtime {{ entry.profile.wasmtimeVersion }}</h3><p class="wl-section-sub">{{ entry.profile.wasmtimeDistributionVersion }} · epoch {{ entry.backendEpoch }}</p><div class="wl-tag-group"><WlBadge v-for="asset in (entry.compilerAssets || [])" :key="asset.buildHost" :variant="targetVariant(asset.buildHost)">{{ targetTagLabel(asset.buildHost) }}</WlBadge><span v-if="!(entry.compilerAssets || []).length" class="wl-kv-empty">{{ t('无构建宿主', 'No build hosts') }}</span></div><div class="wl-spread"><span class="wl-section-sub">{{ t('完整 Profile ID', 'Full Profile ID') }}</span><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="entry.profile.id" data-wl-tooltip-mono="true" @click="copy(entry.profile.id, 'Profile ID')">{{ shortHash(entry.profile.id, 14) }}</WlButton></div></article></div></section>
    </template>
  </WlVerticalTabs>
</template>
