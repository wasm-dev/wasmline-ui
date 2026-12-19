<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import {
  WlBadge,
  WlButton,
  WlErrorState,
  WlKpiCard,
  WlPageHeader,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { deleteJson, getJson, postJson } from '../api/client'
import { useConfirm } from '../stores/confirm'
import { useToastStore } from '../stores/toast'
import { formatBytes, shortHash } from '../utils/format'

const toast = useToastStore()
const { confirm } = useConfirm()

const loading = ref(true)
const error = ref('')
const data = ref<any>({ assets: [] })
const busyKey = ref('')

const assets = computed(() => data.value.assets || [])
const installedCount = computed(() => assets.value.filter((asset: any) => asset.installed).length)

const columns: TableColumn[] = [
  { key: 'profile', label: 'Profile', format: (value) => `${value?.artifactBackend || '—'} · ${value?.wasmtimeVersion || '—'}` },
  { key: 'buildHost', label: 'Build host', sortable: true },
  { key: 'archiveName', label: 'Archive', sortable: true },
  { key: 'archiveSize', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'archiveSha256', label: 'Archive SHA', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'executableSha256', label: 'Exec SHA', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'installed', label: '状态', sortable: true },
  { key: 'actions', label: '操作' },
]

function keyFor(asset: Record<string, any>) {
  return `${asset.profileId}:${asset.buildHost}`
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    data.value = await getJson('/api/compilers')
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function install(asset: Record<string, any>) {
  const key = keyFor(asset)
  busyKey.value = key
  error.value = ''
  try {
    await postJson(`/api/compilers/${encodeURIComponent(asset.profileId)}/install?buildHost=${encodeURIComponent(asset.buildHost)}`)
    toast.show(`已安装 ${asset.archiveName}`)
    await load()
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    busyKey.value = ''
  }
}

async function remove(asset: Record<string, any>) {
  const key = keyFor(asset)
  await confirm({
    title: '删除本地编译器缓存',
    message: '删除后如需再次使用该目标编译，需要重新下载安装编译器资产。确认删除？',
    detail: `${asset.archiveName} (${asset.buildHost})`,
    confirmText: '确认删除',
    cancelText: '取消',
    variant: 'danger',
    onConfirm: async () => {
      busyKey.value = key
      try {
        await deleteJson(`/api/compilers/${encodeURIComponent(asset.profileId)}?buildHost=${encodeURIComponent(asset.buildHost)}`)
        toast.show('已删除编译器缓存')
        await load()
      } finally {
        busyKey.value = ''
      }
    },
  })
}

onMounted(load)
</script>

<template>
  <WlPageHeader
    eyebrow="Compiler Assets"
    title="编译器管理"
    description="按 catalog lock 的 compilerAssets 管理 wasmline 定制 Wasmtime 编译器：下载、SHA-256 校验、能力检查与按 buildHost 缓存。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="loading" @click="load">刷新</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="无法读取编译器列表" :message="error" @retry="load" />

  <div v-if="data.offline" class="wl-info-box" role="status">
    当前服务端处于 <strong>离线模式</strong>：已禁止在线下载编译器，仅可使用本地已缓存的编译器资产。
  </div>

  <div class="wl-kpi-grid">
    <WlKpiCard
      label="当前 buildHost"
      icon="server"
      :value="data.buildHost || '—'"
      size="sm"
      :sub="data.offline ? '离线模式：禁止下载' : '在线模式：允许下载安装'"
    />
    <WlKpiCard
      label="已安装 / 可用资产"
      icon="shield"
      :value="`${installedCount} / ${assets.length}`"
      sub="按 profile × buildHost 列出"
    />
    <WlKpiCard
      label="缓存目录"
      icon="cache"
      :value="data.cacheDir || '—'"
      :title="data.cacheDir || ''"
      size="mono"
      sub="默认 ~/.wasmline/toolchains/wasmtime/compiler-assets"
    />
  </div>

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">编译器资产</h2>
        <span class="wl-section-sub">下载后写入内容寻址缓存并校验 archive 与可执行文件摘要</span>
      </div>
    </div>

    <WlTable
      :columns="columns"
      :rows="assets"
      :row-key="keyFor"
      :loading="loading && assets.length === 0"
      searchable
      search-placeholder="搜索 profile、archive 名称或 buildHost"
      :page-size="15"
      empty-icon="terminal"
      empty-text="没有编译器资产"
      empty-description="服务端 catalog lock 中未返回编译器资产清单。"
    >
      <template #cell-installed="{ row }">
        <WlBadge :variant="row.installed ? 'success' : 'warning'" dot>
          {{ row.installed ? '已安装' : '未安装' }}
        </WlBadge>
      </template>
      <template #cell-archiveName="{ row }">
        <div class="wl-mono">{{ row.archiveName }}</div>
        <div class="wl-section-sub">{{ row.distribution }} · {{ row.archiveFormat }}</div>
      </template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row-tight" @click.stop>
          <WlButton
            v-if="!row.installed"
            variant="primary"
            size="sm"
            icon="download"
            :loading="busyKey === keyFor(row)"
            :disabled="Boolean(data.offline)"
            @click="install(row)"
          >
            下载安装
          </WlButton>
          <WlButton
            v-else
            variant="danger"
            size="sm"
            icon="delete"
            :loading="busyKey === keyFor(row)"
            @click="remove(row)"
          >
            删除缓存
          </WlButton>
        </div>
      </template>
    </WlTable>
  </section>
</template>
