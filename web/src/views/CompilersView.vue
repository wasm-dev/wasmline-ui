<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlErrorState, WlKpiCard, WlPageHeader, WlSelect, WlTable, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { formatBytes, shortHash } from '../utils/format'

const toast = useToastStore()
const { confirm } = useConfirm()
const resource = useAsyncTask((signal) => api.compilers.list(signal))
const installation = useAsyncTask((signal, profileId: string, buildHost: string) => api.compilers.install({ profileId, buildHost }, signal))
const removal = useAsyncTask((signal, profileId: string, buildHost: string) => api.compilers.remove({ profileId, buildHost }, signal))
const data = resource.data
const loading = resource.pending
const pending = computed(() => installation.pending.value || removal.pending.value)
const error = computed(() => [resource.error.value, installation.error.value, removal.error.value].filter(Boolean).join('\n'))
const assets = computed(() => data.value?.assets || [])
const installedCount = computed(() => assets.value.filter((asset) => asset.installed).length)
const busyKey = ref('')
const hostFilter = ref('ALL')
const hostOptions = computed(() => [{ label: '全部 build hosts', value: 'ALL' }, ...[...new Set(assets.value.map((asset) => asset.buildHost))].map((value) => ({ label: value, value }))])
const filtered = computed(() => assets.value.filter((asset) => hostFilter.value === 'ALL' || asset.buildHost === hostFilter.value))
const columns: TableColumn[] = [
  { key: 'profile', label: 'Profile', format: (value) => `${value?.artifactBackend || '—'} · ${value?.wasmtimeVersion || '—'}` },
  { key: 'buildHost', label: 'Build host', sortable: true }, { key: 'archiveName', label: 'Archive', sortable: true },
  { key: 'archiveSize', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'archiveSha256', label: 'Archive SHA', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'executableSha256', label: 'Executable SHA', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'installed', label: '状态', sortable: true }, { key: 'actions', label: '操作' },
]
function keyFor(profileId: string, buildHost: string) { return `${profileId}:${buildHost}` }
function load() { return resource.run() }
async function install(profileId: string, buildHost: string, archiveName: string) {
  if (pending.value || data.value?.offline) return
  busyKey.value = keyFor(profileId, buildHost)
  const result = await installation.run(profileId, buildHost)
  busyKey.value = ''
  if (result.ok) { toast.show(`已安装 ${archiveName}`); await load() }
}
async function remove(profileId: string, buildHost: string, archiveName: string) {
  if (pending.value) return
  await confirm({ title: '删除编译器缓存', message: '删除后再次使用该编译器时需要重新安装。离线模式不能重新下载。', detail: `${archiveName} · ${buildHost}`, confirmText: '删除缓存', cancelText: '取消', variant: 'danger',
    onConfirm: async () => {
      busyKey.value = keyFor(profileId, buildHost)
      const result = await removal.run(profileId, buildHost)
      busyKey.value = ''
      if (!result.ok) throw new Error(removal.error.value || '删除请求未完成')
      toast.show('编译器缓存已删除'); await load()
    },
  })
}
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Compiler Assets" title="编译器管理" description="管理 Catalog lock 中的 Wasmtime 编译器资产。安装时校验 archive、可执行文件摘要和编译能力。"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" title="编译器请求或操作失败" :message="error" @retry="load" />
  <div v-if="data?.offline" class="wl-info-box" role="status">服务端处于离线模式，只能使用已缓存编译器；下载按钮不可用。</div>
  <div class="wl-kpi-grid"><WlKpiCard label="当前 build host" icon="server" :value="data?.buildHost || '—'" size="sm" :sub="data ? data.offline ? '离线模式' : '在线模式' : '服务状态未加载'" /><WlKpiCard label="已安装 / 已加载资产" icon="shield" :value="data ? `${installedCount} / ${assets.length}` : '—'" sub="按 Profile 与 build host 区分" /><WlKpiCard label="缓存目录" icon="cache" :value="data?.cacheDir || '—'" :title="data?.cacheDir" size="mono" sub="服务端的实际缓存路径" /></div>
  <section class="wl-card wl-card-spaced"><div class="wl-toolbar"><div class="wl-section-head-main"><h2 class="wl-section-title">编译器资产</h2><span class="wl-section-sub">{{ filtered.length }} 个资产 · 服务端选定 host：{{ data?.buildHost || '未加载' }}</span></div><WlSelect :model-value="hostFilter" :options="hostOptions" size="small" aria-label="Build host 筛选" @update:model-value="hostFilter = String($event)" /></div>
    <WlTable :columns="columns" :rows="filtered" :row-key="(row) => keyFor(row.profileId, row.buildHost)" :loading="loading" searchable :page-size="15" aria-label="编译器资产" search-placeholder="搜索 Profile、Archive 或 build host" empty-icon="terminal" empty-text="没有匹配的编译器资产" empty-description="检查 Catalog lock，或修改 build host 筛选条件。">
      <template #cell-installed="{ row }"><WlBadge :variant="row.installed ? 'success' : 'warning'" dot>{{ row.installed ? '已安装' : '未安装' }}</WlBadge></template>
      <template #cell-archiveName="{ row }"><span class="wl-mono">{{ row.archiveName }}</span><p class="wl-section-sub">{{ row.distribution }} · {{ row.archiveFormat }}</p></template>
      <template #cell-actions="{ row }"><WlButton v-if="!row.installed" variant="primary" size="sm" icon="download" :loading="busyKey === keyFor(row.profileId, row.buildHost)" :disabled="pending || !!data?.offline" @click="install(row.profileId, row.buildHost, row.archiveName)">安装</WlButton><WlButton v-else variant="danger" size="sm" icon="delete" :loading="busyKey === keyFor(row.profileId, row.buildHost)" :disabled="pending" @click="remove(row.profileId, row.buildHost, row.archiveName)">删除缓存</WlButton></template>
    </WlTable>
  </section>
</template>
