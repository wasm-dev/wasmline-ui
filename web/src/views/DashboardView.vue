<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import {
  WlBadge,
  WlButton,
  WlChartCard,
  WlErrorState,
  WlIcon,
  WlKpiCard,
  WlPageHeader,
  WlSkeleton,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { getJson } from '../api/client'
import { useThemeStore } from '../stores/theme'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const router = useRouter()
const theme = useThemeStore()
const loading = ref(true)
const error = ref('')
const status = ref<any>(null)
const catalog = ref<any>(null)
const builds = ref<any>({ jobs: [] })
const artifacts = ref<any>({ artifacts: [] })

const jobColumns: TableColumn[] = [
  { key: 'status', label: '状态' },
  { key: 'inputName', label: '输入文件' },
  { key: 'inputSize', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) },
  { key: 'id', label: 'ID', mono: true, format: (value) => shortHash(value, 12) },
]

const shortcuts = [
  { to: '/builds', icon: 'build', title: '构建中心', desc: '上传 wasm 并生成 AOT 矩阵产物' },
  { to: '/matrix', icon: 'matrix', title: '兼容矩阵', desc: '按 generation / profile / target 查询' },
  { to: '/wlm', icon: 'manifest', title: 'wlm 检查器', desc: '验证 Ed25519 签名与产物清单' },
  { to: '/wasm', icon: 'wasm', title: 'Wasm 分析', desc: '解析段结构、函数体与体积分布' },
]

const recentJobs = computed(() => (builds.value.jobs || []).slice(0, 8))
const matrixEntries = computed(() => catalog.value?.matrix || [])
const artifactList = computed(() => artifacts.value.artifacts || [])

function jobBadgeVariant(s: string): 'success' | 'error' | 'info' | 'warning' | 'neutral' {
  if (s === 'succeeded') return 'success'
  if (s === 'failed') return 'error'
  if (s === 'running') return 'info'
  if (s === 'cancelled') return 'warning'
  return 'neutral'
}

const profileBarOption = computed(() => {
  const entries = matrixEntries.value
  const generations = [...new Set(entries.map((entry: any) => entry.generation))].sort((a: any, b: any) => a - b)
  const backends = [...new Set(entries.map((entry: any) => entry.profile.artifactBackend))].sort()
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } },
    legend: { bottom: 0, left: 'center' },
    grid: { left: 8, right: 16, top: 20, bottom: 44, containLabel: true },
    xAxis: { type: 'category', data: generations.map((generation: any) => `G${generation}`), axisLabel: { fontSize: 12 } },
    yAxis: { type: 'value', minInterval: 1 },
    series: backends.map((backend: any) => ({
      name: String(backend),
      type: 'bar',
      barMaxWidth: 26,
      barGap: '16%',
      label: { show: true, position: 'top', formatter: '{c}', fontSize: 11, color: theme.scheme.onSurfaceVariant || undefined },
      data: generations.map((generation: any) =>
        entries.filter((entry: any) => entry.generation === generation && entry.profile.artifactBackend === backend).length,
      ),
    })),
  }
})

const artifactDonutOption = computed(() => {
  const counts: Record<string, number> = {}
  for (const item of artifactList.value) counts[item.format] = (counts[item.format] || 0) + 1
  const total = artifactList.value.length
  return {
    tooltip: { trigger: 'item', formatter: '{b}: {c} 件 ({d}%)' },
    legend: { bottom: 0, left: 'center', itemGap: 12 },
    title: {
      text: String(total),
      subtext: '件产物',
      left: 'center',
      top: '27%',
      textAlign: 'center',
      textStyle: { fontSize: 26, fontWeight: 700, color: theme.scheme.onSurface || undefined },
      subtextStyle: { fontSize: 11, color: theme.scheme.onSurfaceVariant || undefined },
    },
    series: [
      {
        type: 'pie',
        radius: ['54%', '76%'],
        center: ['50%', '44%'],
        label: { show: false },
        labelLine: { show: false },
        data: Object.entries(counts).map(([name, value]) => ({ name, value })),
      },
    ],
  }
})

const artifactSizeOption = computed(() => {
  const list = [...artifactList.value].slice(0, 12)
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 8, right: 24, top: 12, bottom: 8, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) }, splitNumber: 3 },
    yAxis: {
      type: 'category',
      data: list.map((item: any) => `${item.format} ${shortHash(item.sha256, 6)}`),
      axisLabel: { fontSize: 11, width: 120, overflow: 'truncate' },
    },
    series: [{ type: 'bar', data: list.map((item: any) => item.sizeBytes), barMaxWidth: 16 }],
  }
})

async function load() {
  loading.value = true
  error.value = ''
  try {
    const [statusData, catalogData, buildsData, artifactsData] = await Promise.all([
      getJson('/api/status'),
      getJson('/api/catalog'),
      getJson('/api/builds'),
      getJson('/api/artifacts'),
    ])
    status.value = statusData
    catalog.value = catalogData
    builds.value = buildsData
    artifacts.value = artifactsData
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

onMounted(load)
</script>

<template>
  <WlPageHeader
    eyebrow="wasmline-ui · Dashboard"
    title="总览"
    description="查看服务状态、catalog / generation 概览、编译器缓存、最近构建、产物与磁盘占用。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton>
      <WlButton variant="primary" icon="plus" to="/builds">新建构建</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="无法加载总览数据" :message="error" @retry="load" />

  <template v-if="loading && !status">
    <WlSkeleton variant="kpi" :count="6" />
    <div class="wl-grid-2">
      <WlChartCard title="Profile 矩阵概览" subtitle="generation × backend" loading height="260px" />
      <WlChartCard title="产物格式分布" subtitle="CWASM / PWASM / RAW_WASM" loading height="260px" />
    </div>
  </template>

  <Transition name="wl-page" mode="out-in">
    <div v-if="status" key="dashboard-data" class="wl-stack-lg">
      <div class="wl-kpi-grid wl-kpi-grid-3">
        <WlKpiCard
          label="Wasmline Catalog"
          icon="catalog"
          :value="status.catalog?.currentWasmlineVersion || '—'"
          :sub="`${status.catalog?.generations ?? 0} generation · ${status.catalog?.profiles ?? 0} profiles`"
        />
        <WlKpiCard
          label="编译器缓存"
          icon="cache"
          :value="`${status.compilers?.installedAssets ?? 0} / ${status.compilers?.totalAssets ?? 0}`"
          :sub="`${formatBytes(status.compilers?.cacheBytes)} · ${status.buildHost || '—'}`"
        />
        <WlKpiCard
          label="构建任务"
          icon="jobs"
          :value="status.jobs?.total ?? 0"
          :sub="`成功 ${status.jobs?.succeeded ?? 0} · 失败 ${status.jobs?.failed ?? 0} · 活跃 ${status.jobs?.active ?? 0}`"
        />
        <WlKpiCard
          label="内容寻址产物"
          icon="artifacts"
          :value="status.artifacts?.count ?? 0"
          :sub="`${formatBytes(status.artifacts?.bytes)} · 磁盘 ${formatBytes(status.artifacts?.bytesOnDisk)}`"
        />
        <WlKpiCard
          label="签名 manifest.wlm 包"
          icon="sign"
          :value="status.packages ?? 0"
          :sub="status.signingConfigured ? '签名密钥已配置' : '签名密钥未配置'"
        />
        <WlKpiCard
          label="运行模式"
          icon="mode"
          size="sm"
          :sub="`认证 ${status.authEnabled ? '开启' : '关闭'} · 可信公钥 ${status.trustedKeyCount ?? 0}`"
        >
          <template #value>
            <WlBadge :variant="status.offline ? 'warning' : 'success'" dot>
              {{ status.offline ? '离线模式' : '在线模式' }}
            </WlBadge>
          </template>
        </WlKpiCard>
      </div>

      <div class="wl-grid-2">
        <WlChartCard
          title="Profile 矩阵概览"
          subtitle="generation × backend"
          :option="profileBarOption"
          :empty="matrixEntries.length === 0"
          empty-title="暂无矩阵数据"
          empty-description="当前 catalog 未包含可用的 profile 矩阵记录。"
          height="260px"
          aria-label="profile matrix"
        />
        <WlChartCard
          title="产物格式分布"
          subtitle="CWASM / PWASM / RAW_WASM"
          :option="artifactDonutOption"
          :empty="artifactList.length === 0"
          empty-title="暂无产物分布"
          empty-description="完成一次构建或解析后，产物格式统计将展示在此处。"
          height="260px"
          aria-label="artifact format distribution"
        />
      </div>

      <div class="wl-grid-2">
        <section class="wl-card wl-card-spaced">
          <div class="wl-section-head">
            <div class="wl-section-head-main">
              <h2 class="wl-section-title">最近构建</h2>
              <span class="wl-section-sub">展示最近 8 条任务</span>
            </div>
            <WlButton variant="text" size="sm" icon-right="arrow-right" to="/builds">查看全部</WlButton>
          </div>
          <WlTable
            :columns="jobColumns"
            :rows="recentJobs"
            row-key="id"
            :loading="loading"
            clickable-rows
            empty-icon="build"
            empty-text="还没有构建任务"
            empty-description="上传 .wasm 文件即可启动 AOT 编译任务。"
            @row-click="(row) => router.push(`/builds/${row.id}`)"
          >
            <template #cell-status="{ row }">
              <WlBadge :variant="jobBadgeVariant(row.status)" dot>{{ row.status }}</WlBadge>
            </template>
            <template #empty-action>
              <WlButton variant="primary" size="sm" icon="plus" to="/builds">前往新建构建</WlButton>
            </template>
          </WlTable>
        </section>

        <WlChartCard
          title="产物大小 Top"
          subtitle="按内容寻址产物排序"
          :option="artifactSizeOption"
          :empty="artifactList.length === 0"
          empty-title="暂无产物"
          empty-description="上传 wasm 进行编译，或先解析 manifest.wlm。"
          height="260px"
          aria-label="artifact sizes"
        >
          <template #action>
            <WlButton variant="text" size="sm" icon-right="arrow-right" to="/artifacts">产物仓库</WlButton>
          </template>
        </WlChartCard>
      </div>
    </div>
  </Transition>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">快捷入口</h2>
        <span class="wl-section-sub">直达常用工作台</span>
      </div>
    </div>
    <div class="wl-shortcut-grid">
      <RouterLink v-for="item in shortcuts" :key="item.to" :to="item.to" class="wl-shortcut-card">
        <span class="wl-shortcut-icon" aria-hidden="true">
          <WlIcon :name="item.icon" :size="20" />
        </span>
        <span class="wl-shortcut-body">
          <span class="wl-shortcut-title">{{ item.title }}</span>
          <span class="wl-shortcut-desc">{{ item.desc }}</span>
        </span>
        <WlIcon class="wl-shortcut-arrow" name="arrow-right" :size="16" />
      </RouterLink>
    </div>
  </section>
</template>
