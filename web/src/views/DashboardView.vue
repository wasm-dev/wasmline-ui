<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { WlBadge, WlButton, WlChartCard, WlErrorState, WlIcon, WlKpiCard, WlPageHeader, WlSkeleton, WlTable, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { usePolling } from '../composables/usePolling'
import { createDashboardCharts } from '../features/analysis/charts'
import { useThemeStore } from '../stores/theme'
import { isActiveBuild, statusLabel, statusVariant } from '../utils/build'
import { formatBytes, formatTime, shortHash } from '../utils/format'
import { t } from '../i18n'

const router = useRouter()
const theme = useThemeStore()
const statusTask = useAsyncTask((signal) => api.status(signal))
const catalogTask = useAsyncTask((signal) => api.catalog(signal))
const buildsTask = useAsyncTask((signal) => api.builds.list(signal))
const artifactsTask = useAsyncTask((signal) => api.artifacts.list(signal))
const status = statusTask.data
const catalog = catalogTask.data
const artifactList = computed(() => artifactsTask.data.value?.artifacts || [])
const recentJobs = computed(() => buildsTask.data.value?.jobs.slice(0, 8) || [])
const matrixEntries = computed(() => catalog.value?.matrix || [])
const hasData = computed(() => !!(status.value || catalog.value || buildsTask.data.value || artifactsTask.data.value))
const loading = computed(() => [statusTask, catalogTask, buildsTask, artifactsTask].some((task) => task.pending.value))
const error = computed(() => {
  const groups = new Map<string, string[]>()
  for (const [name, message] of [[t('服务状态', 'Service status'), statusTask.error.value], ['Catalog', catalogTask.error.value], [t('构建记录', 'Build jobs'), buildsTask.error.value], [t('产物列表', 'Artifacts'), artifactsTask.error.value]]) {
    if (message) groups.set(message, [...(groups.get(message) || []), name])
  }
  return [...groups].map(([message, names]) => `${names.join(t('、', ', '))}${t('：', ': ')}${message}`).join('\n')
})
const charts = computed(() => { void theme.tone; void theme.palette; void theme.customSeeds; return createDashboardCharts(catalog.value, artifactList.value) })
const jobColumns = computed<TableColumn[]>(() => [
  { key: 'status', label: t('状态', 'Status'), format: (value) => statusLabel(value) }, { key: 'inputName', label: t('输入文件', 'Input file') },
  { key: 'inputSize', label: t('大小', 'Size'), align: 'right', format: (value) => formatBytes(value) },
  { key: 'createdAt', label: t('创建时间', 'Created'), format: (value) => formatTime(value) }, { key: 'id', label: 'ID', mono: true, format: (value) => shortHash(value, 12) },
])
const shortcuts = computed(() => [
  { to: '/builds', icon: 'build', title: t('构建中心', 'Build Center'), desc: t('上传 Wasm，生成 AOT 产物', 'Upload Wasm and generate AOT artifacts') },
  { to: '/matrix', icon: 'matrix', title: t('兼容矩阵', 'Compatibility Matrix'), desc: t('查询版本、Profile 与目标', 'Query versions, Profiles, and targets') },
  { to: '/wlm', icon: 'manifest', title: t('manifest 检查', 'manifest check'), desc: t('验证签名与产物清单', 'Verify signatures and artifact manifests') },
  { to: '/wasm', icon: 'wasm', title: t('Wasm 分析', 'Wasm analysis'), desc: t('查看结构和大小组成', 'Inspect structure and size composition') },
])
async function load() { await Promise.all([statusTask.run(), catalogTask.run(), buildsTask.run(), artifactsTask.run()]) }
onMounted(load)
usePolling(load, 5000, () => !loading.value && ((status.value?.jobs.active || 0) > 0 || Boolean(buildsTask.data.value?.jobs.some((job) => isActiveBuild(job.status)))))
</script>

<template>
  <WlPageHeader eyebrow="wasmline-ui · Workspace" :title="t('总览', 'Overview')" :description="t('构建 Wasm 插件，检查兼容性，管理产物与签名包。', 'Build Wasm plugins, check compatibility, and manage artifacts and signed packages.')">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">{{ t('刷新', 'Refresh') }}</WlButton><WlButton variant="primary" icon="plus" to="/builds">{{ t('新建构建', 'New build') }}</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" :title="hasData ? t('部分总览数据未能读取', 'Some overview data could not be loaded') : t('总览数据未能读取', 'Overview data could not be loaded')" :message="error" @retry="load" />
  <section class="wl-workflow-summary">
    <div><h2>{{ t('从 Wasm 到可分发的插件', 'From Wasm to a distributable plugin') }}</h2><p>{{ t('使用锁定的 wasmline 编译器生成 AOT 产物，再检查完整 Profile ID 并签名。所有任务和产物保存在当前服务端。', 'Generate AOT artifacts with the locked wasmline compiler, then check full Profile IDs and sign. All jobs and artifacts stay on this server.') }}</p></div>
    <div class="wl-workflow-steps" :aria-label="t('工作流程', 'Workflow')"><span class="wl-workflow-step"><WlIcon name="build" :size="16" />{{ t('构建', 'Build') }}</span><WlIcon name="arrow-right" :size="14" /><span class="wl-workflow-step"><WlIcon name="package" :size="16" />{{ t('产物', 'Artifacts') }}</span><WlIcon name="arrow-right" :size="14" /><span class="wl-workflow-step"><WlIcon name="sign" :size="16" />{{ t('签名', 'Sign') }}</span></div>
  </section>
  <template v-if="loading && !hasData"><WlSkeleton variant="kpi" :count="6" /><div class="wl-grid-2"><WlChartCard :title="t('Profile 矩阵', 'Profile matrix')" loading /><WlChartCard :title="t('产物分布', 'Artifact distribution')" loading /></div></template>
  <div v-if="hasData" class="wl-stack-lg">
    <div class="wl-kpi-grid wl-kpi-grid-3">
      <WlKpiCard label="Wasmline Catalog" icon="catalog" :value="status?.catalog?.currentWasmlineVersion || catalog?.catalog?.currentWasmlineVersion || '—'" :sub="status ? `${status.catalog.generations} generation · ${status.catalog.profiles} profiles` : t('服务状态未加载', 'Service status not loaded')" />
      <WlKpiCard :label="t('编译器缓存', 'Compiler cache')" icon="cache" :value="status ? `${status.compilers.installedAssets} / ${status.compilers.totalAssets}` : '—'" :sub="status ? `${formatBytes(status.compilers.cacheBytes)} · ${status.buildHost}` : t('服务状态未加载', 'Service status not loaded')" />
      <WlKpiCard :label="t('构建任务', 'Build jobs')" icon="jobs" :value="status?.jobs?.total ?? buildsTask.data.value?.jobs.length ?? '—'" :sub="status ? t(`成功 ${status.jobs.succeeded} · 失败 ${status.jobs.failed} · 活跃 ${status.jobs.active}`, `Succeeded ${status.jobs.succeeded} · Failed ${status.jobs.failed} · Active ${status.jobs.active}`) : t('服务状态未加载', 'Service status not loaded')" />
      <WlKpiCard :label="t('内容寻址产物', 'Content-addressed artifacts')" icon="artifacts" :value="status?.artifacts?.count ?? artifactsTask.data.value?.artifacts.length ?? '—'" :sub="status ? `${formatBytes(status.artifacts.bytes)} · ${t('磁盘', 'on disk')} ${formatBytes(status.artifacts.bytesOnDisk)}` : t('服务状态未加载', 'Service status not loaded')" />
      <WlKpiCard :label="t('签名 manifest.wlm 包', 'Signed manifest.wlm packages')" icon="sign" :value="status?.packages ?? '—'" :sub="status ? status.signingConfigured ? t('签名密钥已配置', 'Signing key configured') : t('签名密钥未配置', 'Signing key not configured') : t('服务状态未加载', 'Service status not loaded')" />
      <WlKpiCard :label="t('运行模式', 'Runtime mode')" icon="server" size="sm" :sub="status ? t(`认证 ${status.authEnabled ? '开启' : '关闭'} · 可信公钥 ${status.trustedKeyCount}`, `Auth ${status.authEnabled ? 'on' : 'off'} · Trusted keys ${status.trustedKeyCount}`) : t('服务状态未加载', 'Service status not loaded')"><template #value><WlBadge v-if="status" :variant="status.offline ? 'warning' : 'success'" dot>{{ status.offline ? t('离线模式', 'Offline mode') : t('在线模式', 'Online mode') }}</WlBadge><span v-else>—</span></template></WlKpiCard>
    </div>
    <div class="wl-grid-2">
      <WlChartCard :title="t('Profile 矩阵概览', 'Profile matrix overview')" :subtitle="t('Generation × Backend · 数量', 'Generation × Backend · count')" :option="catalog ? charts.profiles : undefined" :loading="catalogTask.pending.value" :empty="!matrixEntries.length" :empty-title="t('没有可展示的矩阵记录', 'No matrix records to show')" height="260px" unit="count" />
      <WlChartCard :title="t('产物格式分布', 'Artifact format distribution')" :subtitle="t('CWASM / PWASM / RAW_WASM · 数量', 'CWASM / PWASM / RAW_WASM · count')" :option="artifactsTask.data.value ? charts.formats : undefined" :loading="artifactsTask.pending.value" :empty="!artifactList.length" :empty-title="t('还没有产物', 'No artifacts yet')" height="260px" unit="count" />
    </div>
    <div class="wl-grid-2">
      <section class="wl-card wl-card-spaced"><div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('最近构建', 'Recent builds') }}</h2><span class="wl-section-sub">{{ t('最近 8 条任务 · 活跃时自动刷新', 'Latest 8 jobs · auto-refreshes while active') }}</span></div><WlButton variant="text" size="sm" icon-right="arrow-right" to="/builds">{{ t('全部任务', 'All jobs') }}</WlButton></div>
        <WlTable :columns="jobColumns" :rows="recentJobs" row-key="id" :loading="buildsTask.pending.value" clickable-rows :aria-label="t('最近构建', 'Recent builds')" empty-icon="build" :empty-text="t('还没有构建任务', 'No build jobs yet')" :empty-description="t('上传 Wasm 即可启动 AOT 编译。', 'Upload a Wasm file to start AOT compilation.')" @row-click="(row) => router.push(`/builds/${row.id}`)"><template #cell-status="{ row }"><WlBadge :variant="statusVariant(row.status)" dot>{{ statusLabel(row.status) }}</WlBadge></template><template #empty-action><WlButton variant="tonal" size="sm" icon="plus" to="/builds">{{ t('前往新建构建', 'Go to new build') }}</WlButton></template></WlTable>
      </section>
      <WlChartCard :title="t('最大产物', 'Largest artifacts')" :subtitle="t('按字节大小降序 · 前 12 件', 'Descending by byte size · top 12')" :option="charts.sizes" :empty="!artifactList.length" :empty-title="t('还没有产物', 'No artifacts yet')" height="280px" unit="bytes"><template #action><WlButton variant="text" size="sm" icon-right="arrow-right" to="/artifacts">{{ t('产物仓库', 'Artifact Store') }}</WlButton></template></WlChartCard>
    </div>
  </div>
  <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('工作台', 'Workspace') }}</h2><span class="wl-section-sub">{{ t('按当前任务选择入口', 'Choose an entry point for your task') }}</span></div><div class="wl-shortcut-grid"><RouterLink v-for="item in shortcuts" :key="item.to" :to="item.to" class="wl-shortcut-card"><span class="wl-shortcut-icon" aria-hidden="true"><WlIcon :name="item.icon" :size="20" /></span><span class="wl-shortcut-body"><span class="wl-shortcut-title">{{ item.title }}</span><span class="wl-shortcut-desc">{{ item.desc }}</span></span><WlIcon class="wl-shortcut-arrow" name="arrow-right" :size="16" /></RouterLink></div></section>
</template>
