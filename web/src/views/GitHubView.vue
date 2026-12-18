<script setup lang="ts">
import { computed, ref } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import WlReveal from '../components/WlReveal.vue'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import { postJson } from '../api/client'
import { formatBytes, formatTime } from '../utils/format'

const url = ref('')
const loading = ref(false)
const error = ref('')
const result = ref<any>(null)
const selectedReport = ref<any>(null)

const releases = computed(() => result.value?.releases || [])
const releaseColumns: TableColumn[] = [
  { key: 'tagName', label: 'Tag' },
  { key: 'name', label: 'Release' },
  { key: 'publishedAt', label: '发布时间', format: (value) => formatTime(value) },
  { key: 'assets', label: '资产数', format: (value) => String((value || []).length) },
  { key: 'manifestInspection', label: 'manifest.wlm', format: (value) => (value ? '已解析' : '未找到') },
]

const assets = computed(() => {
  const list: any[] = []
  for (const release of releases.value) {
    for (const asset of release.assets || []) list.push({ ...asset, tagName: release.tagName })
  }
  return list
})

const assetColumns: TableColumn[] = [
  { key: 'tagName', label: 'Release' },
  { key: 'name', label: '文件' },
  { key: 'size', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'contentType', label: '类型' },
  { key: 'downloadUrl', label: '下载' },
]

async function resolve() {
  if (!url.value.trim()) return
  loading.value = true
  error.value = ''
  result.value = null
  selectedReport.value = null
  try {
    result.value = await postJson('/api/github/resolve', { url: url.value.trim() })
    if (result.value.manifestInspection) selectedReport.value = result.value.manifestInspection
    const first = (result.value.releases || []).find((release: any) => release.manifestInspection)
    if (!selectedReport.value && first) selectedReport.value = first.manifestInspection
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

function inspectRelease(release: any) {
  if (release.manifestInspection) selectedReport.value = release.manifestInspection
}
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">GitHub Resolver</div>
      <h1 class="wl-page-title">GitHub 仓库解析</h1>
      <p class="wl-section-desc">解析 GitHub 仓库、Release、Release 资产或 raw URL，读取 `manifest.wlm` 并展示签名与兼容性；仅允许 HTTPS GitHub 域名，限制重定向与响应大小。</p>
    </div>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>
  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>输入 GitHub URL</span><span class="wl-card-sub">仓库 / releases/tag / releases/download / blob / raw</span></div>
    <div class="wl-row">
      <input v-model="url" class="wl-input" style="flex: 1; min-width: 260px;" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" @keyup.enter="resolve" />
      <button class="wl-btn wl-btn-primary" type="button" :disabled="loading" @click="resolve"><span v-if="loading" class="wl-spinner"></span>解析</button>
    </div>
    <div class="wl-info-box">私有仓库请在服务端配置 <code>GITHUB_TOKEN</code> / <code>WASMLINE_UI_GITHUB_TOKEN</code>；响应大小上限 2 MiB。</div>
  </div>

  <WlReveal :show="!!result">
  <div v-if="result" class="wl-stack" style="gap: 24px;">
    <div class="wl-kpi-grid">
      <div class="wl-kpi-card"><span class="wl-kpi-label">类型</span><span class="wl-kpi-value" style="font-size: 18px;">{{ result.kind }}</span><span class="wl-kpi-sub">{{ result.repositoryUrl || result.rawUrl || result.downloadUrl || '—' }}</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">Owner / Repo</span><span class="wl-kpi-value" style="font-size: 18px;">{{ result.owner || '—' }} / {{ result.repo || '—' }}</span><span class="wl-kpi-sub">GitHub</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">Releases</span><span class="wl-kpi-value">{{ releases.length }}</span><span class="wl-kpi-sub">最近 5 个</span></div>
      <div class="wl-kpi-card"><span class="wl-kpi-label">资产</span><span class="wl-kpi-value">{{ assets.length }}</span><span class="wl-kpi-sub">{{ result.assetName || '—' }}</span></div>
    </div>

    <div v-if="releases.length" class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>Releases</span><span class="wl-card-sub">{{ releases.length }} 条</span></div>
      <WlDataTable :columns="releaseColumns" :rows="releases" row-key="tagName" empty-text="没有 Release">
        <template #cell-manifestInspection="{ row }">
          <button v-if="row.manifestInspection" class="wl-btn wl-btn-tonal wl-btn-sm" type="button" @click="inspectRelease(row)">查看 manifest 解析</button>
          <span v-else class="wl-muted">未发现</span>
        </template>
      </WlDataTable>
    </div>

    <div v-if="assets.length" class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>Release Assets</span><span class="wl-card-sub">{{ assets.length }} 个</span></div>
      <WlDataTable :columns="assetColumns" :rows="assets" row-key="downloadUrl" searchable empty-text="没有资产">
        <template #cell-downloadUrl="{ row }">
          <a v-if="row.downloadUrl" :href="row.downloadUrl" target="_blank" rel="noreferrer">下载</a>
          <span v-else>—</span>
        </template>
      </WlDataTable>
    </div>

    <WlmReport :report="selectedReport" />
  </div>
  </WlReveal>
</template>
