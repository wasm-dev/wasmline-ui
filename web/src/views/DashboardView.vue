<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import WlChart from '../components/WlChart.vue'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import WlReveal from '../components/WlReveal.vue'
import { getJson } from '../api/client'
import { formatBytes, formatTime, shortHash } from '../utils/format'

const loading = ref(true)
const error = ref('')
const status = ref<any>(null)
const catalog = ref<any>(null)
const builds = ref<any>({ jobs: [] })
const artifacts = ref<any>({ artifacts: [] })

const jobColumns: TableColumn[] = [
  { key: 'status', label: '状态' },
  { key: 'inputName', label: '输入' },
  { key: 'inputSize', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) },
  { key: 'id', label: 'ID', mono: true, format: (value) => shortHash(value, 12) },
]

const recentJobs = computed(() => (builds.value.jobs || []).slice(0, 8))

const matrixEntries = computed(() => catalog.value?.matrix || [])
const profileBarOption = computed(() => {
  const entries = matrixEntries.value
  const generations = [...new Set(entries.map((entry: any) => entry.generation))].sort((a: any, b: any) => a - b)
  const backends = [...new Set(entries.map((entry: any) => entry.profile.artifactBackend))].sort()
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' } },
    legend: { bottom: 0, textStyle: { fontSize: 11 } },
    grid: { left: 12, right: 18, top: 16, bottom: 40, containLabel: true },
    xAxis: { type: 'category', data: generations.map((generation: any) => `G${generation}`) },
    yAxis: { type: 'value', minInterval: 1 },
    series: backends.map((backend: any) => ({
      name: String(backend),
      type: 'bar',
      barMaxWidth: 28,
      data: generations.map((generation: any) => entries.filter((entry: any) => entry.generation === generation && entry.profile.artifactBackend === backend).length),
    })),
  }
})

const artifactDonutOption = computed(() => {
  const list = artifacts.value.artifacts || []
  const counts: Record<string, number> = {}
  for (const item of list) counts[item.format] = (counts[item.format] || 0) + 1
  return {
    tooltip: { trigger: 'item' },
    legend: { bottom: 0, textStyle: { fontSize: 11 } },
    series: [
      {
        type: 'pie',
        radius: ['46%', '72%'],
        center: ['50%', '44%'],
        label: { formatter: '{b}\n{c}', fontSize: 11 },
        data: Object.entries(counts).map(([name, value]) => ({ name, value })),
      },
    ],
  }
})

const artifactSizeOption = computed(() => {
  const list = [...(artifacts.value.artifacts || [])].slice(0, 12)
  return {
    tooltip: { trigger: 'axis', axisPointer: { type: 'shadow' }, valueFormatter: (value: number) => formatBytes(value) },
    grid: { left: 12, right: 18, top: 12, bottom: 28, containLabel: true },
    xAxis: { type: 'value', axisLabel: { formatter: (value: number) => formatBytes(value) } },
    yAxis: { type: 'category', data: list.map((item: any) => `${item.format} ${shortHash(item.sha256, 6)}`), axisLabel: { fontSize: 10 } },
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
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">wasmline-ui · Dashboard</div>
      <h1 class="wl-page-title">总览</h1>
      <p class="wl-section-desc">查看服务状态、catalog/generation 概览、编译器缓存、最近构建、产物与磁盘占用。</p>
    </div>
    <div class="wl-btn-row">
      <button class="wl-btn wl-btn-outlined" type="button" :disabled="loading" @click="load">
        <span v-if="loading" class="wl-spinner" aria-hidden="true"></span>刷新
      </button>
      <RouterLink class="wl-btn wl-btn-primary" to="/builds">新建构建</RouterLink>
    </div>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>
  <WlReveal :show="!!status">
  <div v-if="status" class="wl-stack" style="gap: 24px;">
    <div class="wl-kpi-grid">
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">Wasmline Catalog</span>
        <span class="wl-kpi-value">{{ status.catalog.currentWasmlineVersion }}</span>
        <span class="wl-kpi-sub">{{ status.catalog.generations }} generation · {{ status.catalog.profiles }} profiles</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">编译器缓存</span>
        <span class="wl-kpi-value">{{ status.compilers.installedAssets }} / {{ status.compilers.totalAssets }}</span>
        <span class="wl-kpi-sub">{{ formatBytes(status.compilers.cacheBytes) }} · {{ status.buildHost }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">构建任务</span>
        <span class="wl-kpi-value">{{ status.jobs.total }}</span>
        <span class="wl-kpi-sub">成功 {{ status.jobs.succeeded }} · 失败 {{ status.jobs.failed }} · 活跃 {{ status.jobs.active }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">内容寻址产物</span>
        <span class="wl-kpi-value">{{ status.artifacts.count }}</span>
        <span class="wl-kpi-sub">{{ formatBytes(status.artifacts.bytes) }} · 磁盘 {{ formatBytes(status.artifacts.bytesOnDisk) }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">签名 manifest.wlm 包</span>
        <span class="wl-kpi-value">{{ status.packages }}</span>
        <span class="wl-kpi-sub">{{ status.signingConfigured ? '签名密钥已配置' : '签名密钥未配置' }}</span>
      </div>
      <div class="wl-kpi-card">
        <span class="wl-kpi-label">运行模式</span>
        <span class="wl-kpi-value" style="font-size: 18px;">{{ status.offline ? '离线' : '在线' }}</span>
        <span class="wl-kpi-sub">认证 {{ status.authEnabled ? '开启' : '关闭' }} · 可信公钥 {{ status.trustedKeyCount }}</span>
      </div>
    </div>

    <div class="wl-grid-2">
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>Profile 矩阵概览</span><span class="wl-card-sub">generation × backend</span></div>
        <WlChart :option="profileBarOption" height="260px" aria-label="profile matrix" />
      </div>
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>产物格式分布</span><span class="wl-card-sub">CWASM / PWASM / RAW_WASM</span></div>
        <WlChart :option="artifactDonutOption" height="260px" aria-label="artifact format distribution" />
      </div>
    </div>

    <div class="wl-grid-2">
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>最近构建</span><RouterLink class="wl-card-sub" to="/builds">查看全部 →</RouterLink></div>
        <WlDataTable :columns="jobColumns" :rows="recentJobs" row-key="id" empty-text="还没有构建任务" @row-click="(row) => $router.push(`/builds/${row.id}`)">
          <template #cell-status="{ row }">
            <span class="wl-badge" :class="row.status === 'succeeded' ? 'wl-badge-success' : row.status === 'failed' ? 'wl-badge-error' : row.status === 'running' ? 'wl-badge-info' : 'wl-badge-neutral'">{{ row.status }}</span>
          </template>
        </WlDataTable>
      </div>
      <div class="wl-card wl-card-spaced">
        <div class="wl-card-title" style="margin: 0;"><span>产物大小 Top</span><RouterLink class="wl-card-sub" to="/artifacts">产物仓库 →</RouterLink></div>
        <WlChart v-if="(artifacts.artifacts || []).length" :option="artifactSizeOption" height="260px" aria-label="artifact sizes" />
        <div v-else class="wl-state-box"><div class="wl-state-title">暂无产物</div><div class="wl-state-hint">上传 wasm 或先解析 manifest.wlm。</div></div>
      </div>
    </div>

    <div class="wl-card">
      <div class="wl-card-title"><span>快捷入口</span></div>
      <div class="wl-grid-4">
        <RouterLink class="wl-kpi-card" to="/builds" style="text-decoration: none;"><span class="wl-kpi-label">构建中心</span><span class="wl-dropzone-title">上传 wasm → AOT 矩阵</span></RouterLink>
        <RouterLink class="wl-kpi-card" to="/matrix" style="text-decoration: none;"><span class="wl-kpi-label">兼容矩阵</span><span class="wl-dropzone-title">generation / profile / target</span></RouterLink>
        <RouterLink class="wl-kpi-card" to="/wlm" style="text-decoration: none;"><span class="wl-kpi-label">wlm 检查器</span><span class="wl-dropzone-title">解析签名与产物</span></RouterLink>
        <RouterLink class="wl-kpi-card" to="/wasm" style="text-decoration: none;"><span class="wl-kpi-label">Wasm 分析</span><span class="wl-dropzone-title">结构、函数与大小</span></RouterLink>
      </div>
    </div>
  </div>
  </WlReveal>
</template>
