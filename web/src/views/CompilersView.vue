<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import { deleteJson, getJson, postJson } from '../api/client'
import { useToastStore } from '../stores/toast'
import { formatBytes, shortHash } from '../utils/format'

const toast = useToastStore()
const loading = ref(false)
const error = ref('')
const data = ref<any>({ assets: [] })
const busyKey = ref('')

const assets = computed(() => data.value.assets || [])
const installedCount = computed(() => assets.value.filter((asset: any) => asset.installed).length)

const columns: TableColumn[] = [
  { key: 'profile', label: 'Profile', format: (value) => `${value?.artifactBackend} · ${value?.wasmtimeVersion}` },
  { key: 'buildHost', label: 'Build host' },
  { key: 'archiveName', label: 'Archive' },
  { key: 'archiveSize', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'archiveSha256', label: 'Archive SHA', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'executableSha256', label: 'Exec SHA', mono: true, format: (value) => shortHash(value, 16) },
  { key: 'installed', label: '状态' },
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
  if (!window.confirm(`删除本地编译器缓存 ${asset.archiveName} (${asset.buildHost})？`)) return
  const key = keyFor(asset)
  busyKey.value = key
  try {
    await deleteJson(`/api/compilers/${encodeURIComponent(asset.profileId)}?buildHost=${encodeURIComponent(asset.buildHost)}`)
    toast.show('已删除编译器缓存')
    await load()
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    busyKey.value = ''
  }
}

onMounted(load)
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Compiler Assets</div>
      <h1 class="wl-page-title">编译器管理</h1>
      <p class="wl-section-desc">按 catalog lock 的 compilerAssets 管理 wasmline 定制 Wasmtime 编译器：下载、archive/executable SHA-256 校验、`--version` 与 `compile` 能力检查、按 buildHost 缓存。</p>
    </div>
    <button class="wl-btn wl-btn-outlined" type="button" :disabled="loading" @click="load"><span v-if="loading" class="wl-spinner"></span>刷新</button>
  </div>
  <div v-if="error" class="wl-alert">{{ error }}</div>
  <div class="wl-kpi-grid">
    <div class="wl-kpi-card"><span class="wl-kpi-label">当前 buildHost</span><span class="wl-kpi-value" style="font-size: 18px;">{{ data.buildHost || '—' }}</span><span class="wl-kpi-sub">{{ data.offline ? '离线模式：禁止下载' : '在线模式：可下载安装' }}</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">已安装 / 可用资产</span><span class="wl-kpi-value">{{ installedCount }} / {{ assets.length }}</span><span class="wl-kpi-sub">按 profile × buildHost 列出</span></div>
    <div class="wl-kpi-card"><span class="wl-kpi-label">缓存目录</span><span class="wl-kpi-value" style="font-size: 13px; word-break: break-all;">{{ data.cacheDir || '—' }}</span><span class="wl-kpi-sub">默认 ~/.wasmline/toolchains/wasmtime/compiler-assets</span></div>
  </div>
  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>编译器资产</span><span class="wl-card-sub">下载后写入内容寻址缓存并校验</span></div>
    <WlDataTable :columns="columns" :rows="assets" :row-key="keyFor" searchable search-placeholder="搜索 profile、asset 或 buildHost" :page-size="15" empty-text="没有编译器资产">
      <template #cell-installed="{ row }">
        <span class="wl-badge" :class="row.installed ? 'wl-badge-success' : 'wl-badge-warning'">{{ row.installed ? '已安装' : '未安装' }}</span>
      </template>
      <template #cell-archiveName="{ row }">
        <span class="wl-mono">{{ row.archiveName }}</span>
        <div class="wl-card-sub">{{ row.distribution }} · {{ row.archiveFormat }}</div>
      </template>
      <template #cell-actions="{ row }">
        <div class="wl-btn-row" style="gap: 6px;" @click.stop>
          <button v-if="!row.installed" class="wl-btn wl-btn-primary wl-btn-sm" type="button" :disabled="busyKey === keyFor(row) || data.offline" @click="install(row)">
            <span v-if="busyKey === keyFor(row)" class="wl-spinner"></span>下载安装
          </button>
          <button v-else class="wl-btn wl-btn-danger wl-btn-sm" type="button" :disabled="busyKey === keyFor(row)" @click="remove(row)">删除缓存</button>
        </div>
      </template>
    </WlDataTable>
  </div>
</template>
