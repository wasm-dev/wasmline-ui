<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { WlBadge, WlButton, WlErrorState, WlKpiCard, WlPageHeader, WlSelect, WlTable, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useConfirm } from '../stores/confirm'
import { useDownloadsStore } from '../stores/downloads'
import { useToastStore } from '../stores/toast'
import { backendVariant, targetTagLabel, targetVariant } from '../utils/build'
import { formatBytes } from '../utils/format'
import { t } from '../i18n'

const toast = useToastStore()
const downloads = useDownloadsStore()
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
const lastFailedInstall = ref<{ profileId: string; buildHost: string; archiveName: string } | null>(null)
const hostFilter = ref('ALL')
const hostOptions = computed(() => [{ label: t('全部 build hosts', 'All build hosts'), value: 'ALL' }, ...[...new Set(assets.value.map((asset) => asset.buildHost))].map((value) => ({ label: value, value }))])
const filtered = computed(() => assets.value.filter((asset) => hostFilter.value === 'ALL' || asset.buildHost === hostFilter.value))
const columns = computed<TableColumn[]>(() => [
  { key: 'profile', label: 'Profile', compact: true, format: (value) => `${value?.artifactBackend || '—'} · ${value?.wasmtimeVersion || '—'}` },
  { key: 'buildHost', label: 'Build host', sortable: true, compact: true }, { key: 'archiveName', label: 'Archive', sortable: true },
  { key: 'archiveSize', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'installed', label: t('状态', 'Status'), sortable: true, compact: true }, { key: 'actions', label: t('操作', 'Actions'), compact: true },
])
function keyFor(profileId: string, buildHost: string) { return `${profileId}:${buildHost}` }
function load() { return resource.run() }

async function install(profileId: string, buildHost: string, archiveName: string) {
  if (pending.value || data.value?.offline) return
  lastFailedInstall.value = null
  busyKey.value = keyFor(profileId, buildHost)
  const dlId = downloads.begin({
    kind: 'compiler',
    name: archiveName,
    detail: buildHost,
    profileId,
    buildHost,
    destinationPath: data.value?.cacheDir,
  })
  const result = await installation.run(profileId, buildHost)
  busyKey.value = ''
  if (result.ok) {
    downloads.finish(dlId)
    toast.show(t(`已安装 ${archiveName}`, `Installed ${archiveName}`))
    await load()
  } else {
    const errMsg = installation.error.value || undefined
    const cancelled = Boolean(errMsg && errMsg.toLowerCase().includes('cancelled'))
    downloads.fail(dlId, errMsg, cancelled)
    if (!cancelled) {
      lastFailedInstall.value = { profileId, buildHost, archiveName }
    }
  }
}

async function cancelInstall(profileId: string, buildHost: string) {
  try {
    await api.compilers.cancel({ profileId, buildHost })
    toast.show(t('已请求取消下载并清理临时文件', 'Cancellation requested; cleaning temp files'))
  } catch { /* ignore */ }
}

async function retryLastFailure() {
  const failed = lastFailedInstall.value
  installation.reset()
  removal.reset()
  if (failed) {
    await install(failed.profileId, failed.buildHost, failed.archiveName)
  } else {
    await load()
  }
}

async function remove(profileId: string, buildHost: string, archiveName: string) {
  if (pending.value) return
  await confirm({ title: t('删除编译器缓存', 'Delete compiler cache'), message: t('删除后再次使用该编译器时需要重新安装。离线模式不能重新下载。', 'Using this compiler again will require reinstalling it. Offline mode cannot download it again.'), detail: `${archiveName} · ${buildHost}`, confirmText: t('删除缓存', 'Delete cache'), cancelText: t('取消', 'Cancel'), variant: 'danger',
    onConfirm: async () => {
      busyKey.value = keyFor(profileId, buildHost)
      const result = await removal.run(profileId, buildHost)
      busyKey.value = ''
      if (!result.ok) throw new Error(removal.error.value || t('删除请求未完成', 'Delete request did not complete'))
      toast.show(t('编译器缓存已删除', 'Compiler cache deleted')); await load()
    },
  })
}
onMounted(load)
</script>

<template>
  <WlPageHeader eyebrow="Compiler Assets" :title="t('编译器管理', 'Compiler Assets')" :description="t('管理 Catalog lock 中的 Wasmtime 编译器资产。本机架构校验运行能力，跨架构资产校验归档与可执行文件 SHA-256。', 'Manage Wasmtime compiler assets in the Catalog lock. Native assets verify execution; cross-host assets verify archive & executable SHA-256.')"><template #actions><WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">{{ t('刷新', 'Refresh') }}</WlButton></template></WlPageHeader>
  <Transition name="wl-panel">
    <WlErrorState v-if="error" :title="t('编译器请求或操作失败', 'Compiler request or operation failed')" :message="error" @retry="retryLastFailure" />
  </Transition>
  <div v-if="data?.offline" class="wl-info-box" role="status">{{ t('服务端处于离线模式，只能使用已缓存编译器；下载按钮不可用。', 'The server is in offline mode; only cached compilers can be used and download buttons are disabled.') }}</div>
  <div class="wl-kpi-grid"><WlKpiCard :label="t('当前 build host', 'Current build host')" icon="server" :value="data?.buildHost || '—'" size="sm" :sub="data ? data.offline ? t('离线模式', 'Offline mode') : t('在线模式', 'Online mode') : t('服务状态未加载', 'Service status not loaded')" /><WlKpiCard :label="t('已安装 / 已加载资产', 'Installed / loaded assets')" icon="shield" :value="data ? `${installedCount} / ${assets.length}` : '—'" :sub="t('按 Profile 与 build host 区分', 'Distinct by Profile and build host')" /><WlKpiCard :label="t('缓存目录', 'Cache directory')" icon="cache" :value="data?.cacheDir || '—'" :title="data?.cacheDir" size="mono" :sub="t('服务端的实际缓存路径', 'Actual cache path on the server')" /></div>
  <section class="wl-card wl-card-spaced"><div class="wl-toolbar"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('编译器资产', 'Compiler assets') }}</h2><span class="wl-section-sub">{{ t(`${filtered.length} 个资产 · 服务端选定 host：${data?.buildHost || '未加载'}`, `${filtered.length} assets · server host: ${data?.buildHost || 'not loaded'}`) }}</span></div><WlSelect :model-value="hostFilter" :options="hostOptions" size="small" :aria-label="t('Build host 筛选', 'Build host filter')" @update:model-value="hostFilter = String($event)" /></div>
    <WlTable :columns="columns" :rows="filtered" :row-key="(row) => keyFor(row.profileId, row.buildHost)" :loading="loading" searchable :page-size="15" :aria-label="t('编译器资产', 'Compiler assets')" :search-placeholder="t('搜索 Profile、Archive 或 build host', 'Search Profile, Archive, or build host')" empty-icon="terminal" :empty-text="t('没有匹配的编译器资产', 'No matching compiler assets')" :empty-description="t('检查 Catalog lock，或修改 build host 筛选条件。', 'Check the Catalog lock or change the build host filter.')">
      <template #cell-profile="{ row }"><div class="wl-tag-group"><WlBadge :variant="backendVariant(row.profile?.artifactBackend)">{{ row.profile?.artifactBackend || '—' }}</WlBadge><span class="wl-section-sub wl-mono">{{ row.profile?.wasmtimeVersion || '—' }}</span></div></template>
      <template #cell-buildHost="{ row }"><WlBadge :variant="targetVariant(row.buildHost)">{{ targetTagLabel(row.buildHost) }}</WlBadge></template>
      <template #cell-installed="{ row }"><WlBadge :variant="row.installed ? 'success' : 'warning'" dot>{{ row.installed ? t('已安装', 'Installed') : t('未安装', 'Not installed') }}</WlBadge></template>
      <template #cell-archiveName="{ row }"><span class="wl-mono">{{ row.archiveName }}</span><p class="wl-section-sub">{{ row.distribution }} · {{ row.archiveFormat }}</p></template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row-tight">
          <template v-if="!row.installed">
            <WlButton
              v-if="busyKey === keyFor(row.profileId, row.buildHost) && installation.pending.value"
              variant="danger"
              size="sm"
              icon="close"
              @click="cancelInstall(row.profileId, row.buildHost)"
            >
              {{ t('取消', 'Cancel') }}
            </WlButton>
            <WlButton
              variant="primary"
              size="sm"
              icon="download"
              :loading="busyKey === keyFor(row.profileId, row.buildHost)"
              :disabled="pending || !!data?.offline"
              @click="install(row.profileId, row.buildHost, row.archiveName)"
            >
              {{ busyKey === keyFor(row.profileId, row.buildHost) ? t('下载中…', 'Downloading…') : t('安装', 'Install') }}
            </WlButton>
          </template>
          <WlButton v-else variant="danger" size="sm" icon="delete" :loading="busyKey === keyFor(row.profileId, row.buildHost)" :disabled="pending" @click="remove(row.profileId, row.buildHost, row.archiveName)">{{ t('删除缓存', 'Delete cache') }}</WlButton>
        </div>
      </template>
    </WlTable>
  </section>
</template>
