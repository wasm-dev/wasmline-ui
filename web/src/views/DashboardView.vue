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
  for (const [name, message] of [['服务状态', statusTask.error.value], ['Catalog', catalogTask.error.value], ['构建记录', buildsTask.error.value], ['产物列表', artifactsTask.error.value]]) {
    if (message) groups.set(message, [...(groups.get(message) || []), name])
  }
  return [...groups].map(([message, names]) => `${names.join('、')}：${message}`).join('\n')
})
const charts = computed(() => { void theme.tone; void theme.palette; void theme.customSeeds; return createDashboardCharts(catalog.value, artifactList.value) })
const jobColumns: TableColumn[] = [
  { key: 'status', label: '状态', format: (value) => statusLabel(value) }, { key: 'inputName', label: '输入文件' },
  { key: 'inputSize', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) }, { key: 'id', label: 'ID', mono: true, format: (value) => shortHash(value, 12) },
]
const shortcuts = [
  { to: '/builds', icon: 'build', title: '构建中心', desc: '上传 Wasm，生成 AOT 产物' }, { to: '/matrix', icon: 'matrix', title: '兼容矩阵', desc: '查询版本、Profile 与目标' },
  { to: '/wlm', icon: 'manifest', title: 'manifest 检查', desc: '验证签名与产物清单' }, { to: '/wasm', icon: 'wasm', title: 'Wasm 分析', desc: '查看结构和大小组成' },
]
async function load() { await Promise.all([statusTask.run(), catalogTask.run(), buildsTask.run(), artifactsTask.run()]) }
onMounted(load)
usePolling(load, 5000, () => !loading.value && ((status.value?.jobs.active || 0) > 0 || Boolean(buildsTask.data.value?.jobs.some((job) => isActiveBuild(job.status)))))
</script>

<template>
  <WlPageHeader eyebrow="wasmline-ui · Workspace" title="总览" description="构建 Wasm 插件，检查兼容性，管理产物与签名包。">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton><WlButton variant="primary" icon="plus" to="/builds">新建构建</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" :title="hasData ? '部分总览数据未能读取' : '总览数据未能读取'" :message="error" @retry="load" />
  <section class="wl-workflow-summary">
    <div><h2>从 Wasm 到可分发的插件</h2><p>使用锁定的 wasmline 编译器生成 AOT 产物，再检查完整 Profile ID 并签名。所有任务和产物保存在当前服务端。</p></div>
    <div class="wl-workflow-steps" aria-label="工作流程"><span class="wl-workflow-step"><WlIcon name="build" :size="16" />构建</span><WlIcon name="arrow-right" :size="14" /><span class="wl-workflow-step"><WlIcon name="package" :size="16" />产物</span><WlIcon name="arrow-right" :size="14" /><span class="wl-workflow-step"><WlIcon name="sign" :size="16" />签名</span></div>
  </section>
  <template v-if="loading && !hasData"><WlSkeleton variant="kpi" :count="6" /><div class="wl-grid-2"><WlChartCard title="Profile 矩阵" loading /><WlChartCard title="产物分布" loading /></div></template>
  <div v-if="hasData" class="wl-stack-lg">
    <div class="wl-kpi-grid wl-kpi-grid-3">
      <WlKpiCard label="Wasmline Catalog" icon="catalog" :value="status?.catalog?.currentWasmlineVersion || catalog?.catalog?.currentWasmlineVersion || '—'" :sub="status ? `${status.catalog.generations} generation · ${status.catalog.profiles} profiles` : '服务状态未加载'" />
      <WlKpiCard label="编译器缓存" icon="cache" :value="status ? `${status.compilers.installedAssets} / ${status.compilers.totalAssets}` : '—'" :sub="status ? `${formatBytes(status.compilers.cacheBytes)} · ${status.buildHost}` : '服务状态未加载'" />
      <WlKpiCard label="构建任务" icon="jobs" :value="status?.jobs?.total ?? buildsTask.data.value?.jobs.length ?? '—'" :sub="status ? `成功 ${status.jobs.succeeded} · 失败 ${status.jobs.failed} · 活跃 ${status.jobs.active}` : '服务状态未加载'" />
      <WlKpiCard label="内容寻址产物" icon="artifacts" :value="status?.artifacts?.count ?? artifactsTask.data.value?.artifacts.length ?? '—'" :sub="status ? `${formatBytes(status.artifacts.bytes)} · 磁盘 ${formatBytes(status.artifacts.bytesOnDisk)}` : '服务状态未加载'" />
      <WlKpiCard label="签名 manifest.wlm 包" icon="sign" :value="status?.packages ?? '—'" :sub="status ? status.signingConfigured ? '签名密钥已配置' : '签名密钥未配置' : '服务状态未加载'" />
      <WlKpiCard label="运行模式" icon="server" size="sm" :sub="status ? `认证 ${status.authEnabled ? '开启' : '关闭'} · 可信公钥 ${status.trustedKeyCount}` : '服务状态未加载'"><template #value><WlBadge v-if="status" :variant="status.offline ? 'warning' : 'success'" dot>{{ status.offline ? '离线模式' : '在线模式' }}</WlBadge><span v-else>—</span></template></WlKpiCard>
    </div>
    <div class="wl-grid-2">
      <WlChartCard title="Profile 矩阵概览" subtitle="Generation × Backend · 数量" :option="catalog ? charts.profiles : undefined" :loading="catalogTask.pending.value" :empty="!matrixEntries.length" empty-title="没有可展示的矩阵记录" height="260px" unit="count" />
      <WlChartCard title="产物格式分布" subtitle="CWASM / PWASM / RAW_WASM · 数量" :option="artifactsTask.data.value ? charts.formats : undefined" :loading="artifactsTask.pending.value" :empty="!artifactList.length" empty-title="还没有产物" height="260px" unit="count" />
    </div>
    <div class="wl-grid-2">
      <section class="wl-card wl-card-spaced"><div class="wl-section-head"><div class="wl-section-head-main"><h2 class="wl-section-title">最近构建</h2><span class="wl-section-sub">最近 8 条任务 · 活跃时自动刷新</span></div><WlButton variant="text" size="sm" icon-right="arrow-right" to="/builds">全部任务</WlButton></div>
        <WlTable :columns="jobColumns" :rows="recentJobs" row-key="id" :loading="buildsTask.pending.value" clickable-rows aria-label="最近构建" empty-icon="build" empty-text="还没有构建任务" empty-description="上传 Wasm 即可启动 AOT 编译。" @row-click="(row) => router.push(`/builds/${row.id}`)"><template #cell-status="{ row }"><WlBadge :variant="statusVariant(row.status)" dot>{{ statusLabel(row.status) }}</WlBadge></template><template #empty-action><WlButton variant="tonal" size="sm" icon="plus" to="/builds">前往新建构建</WlButton></template></WlTable>
      </section>
      <WlChartCard title="最大产物" subtitle="按字节大小降序 · 前 12 件" :option="charts.sizes" :empty="!artifactList.length" empty-title="还没有产物" height="280px" unit="bytes"><template #action><WlButton variant="text" size="sm" icon-right="arrow-right" to="/artifacts">产物仓库</WlButton></template></WlChartCard>
    </div>
  </div>
  <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">工作台</h2><span class="wl-section-sub">按当前任务选择入口</span></div><div class="wl-shortcut-grid"><RouterLink v-for="item in shortcuts" :key="item.to" :to="item.to" class="wl-shortcut-card"><span class="wl-shortcut-icon" aria-hidden="true"><WlIcon :name="item.icon" :size="20" /></span><span class="wl-shortcut-body"><span class="wl-shortcut-title">{{ item.title }}</span><span class="wl-shortcut-desc">{{ item.desc }}</span></span><WlIcon class="wl-shortcut-arrow" name="arrow-right" :size="16" /></RouterLink></div></section>
</template>
