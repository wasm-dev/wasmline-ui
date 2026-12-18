<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import WlIcon from '../components/WlIcon.vue'
import WlReveal from '../components/WlReveal.vue'
import WlDataTable, { type TableColumn } from '../components/WlDataTable.vue'
import { downloadBlob, getJson, uploadForm } from '../api/client'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

const toast = useToastStore()
const fileInput = ref<HTMLInputElement | null>(null)
const selectedFile = ref<File | null>(null)
const url = ref('')
const loading = ref(false)
const error = ref('')
const report = ref<any>(null)
const githubResult = ref<any>(null)
const packages = ref<any[]>([])

const packageColumns: TableColumn[] = [
  { key: 'pluginId', label: 'Plugin' },
  { key: 'version', label: 'Version' },
  { key: 'sizeBytes', label: '大小', align: 'right', format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) },
  { key: 'downloadUrl', label: '下载' },
]

const releaseTableRows = computed(() => {
  const result = githubResult.value
  if (!result) return []
  const releases = result.releases || []
  const rows = releases.map((release: any) => ({
    tagName: release.tagName,
    name: release.name,
    publishedAt: release.publishedAt,
    assets: release.assets,
    inspection: release.manifestInspection,
  }))
  if (result.manifestInspection && rows.length === 0) {
    rows.push({ tagName: result.assetName || result.kind, name: result.kind, publishedAt: '', assets: [], inspection: result.manifestInspection })
  }
  return rows
})

const releaseColumns: TableColumn[] = [
  { key: 'tagName', label: 'Tag' },
  { key: 'name', label: 'Release' },
  { key: 'publishedAt', label: '发布时间', format: (value) => formatTime(value) },
  { key: 'assets', label: '资产', format: (value) => `${(value || []).length} 个` },
  { key: 'inspection', label: 'manifest.wlm' },
]

function pickFile(event: Event) {
  const input = event.target as HTMLInputElement
  selectedFile.value = input.files?.[0] || null
}

async function inspectSelectedFile() {
  if (!selectedFile.value) {
    toast.show('请先选择 manifest.wlm')
    return
  }
  loading.value = true
  error.value = ''
  try {
    const form = new FormData()
    form.append('file', selectedFile.value)
    report.value = await uploadForm('/api/wlm/inspect', form)
    githubResult.value = null
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

async function inspectUrl() {
  if (!url.value.trim()) {
    toast.show('请输入 GitHub Release 或仓库 URL')
    return
  }
  loading.value = true
  error.value = ''
  report.value = null
  githubResult.value = null
  try {
    const form = new FormData()
    form.append('url', url.value.trim())
    const result = await uploadForm('/api/wlm/inspect', form)
    if (result.source === 'github') {
      githubResult.value = result.github
      const candidate = (result.github?.releases || []).map((release: any) => release.manifestInspection).find(Boolean) || result.github?.manifestInspection
      if (candidate) report.value = candidate
    } else {
      report.value = result
    }
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    loading.value = false
  }
}

function selectReleaseInspection(row: Record<string, any>) {
  if (row.inspection) report.value = row.inspection
}

async function downloadPackage(row: Record<string, any>) {
  try {
    const blob = await downloadBlob(row.downloadUrl)
    triggerDownload(blob, `manifest-${shortHash(row.sha256, 8)}.wlm`)
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  }
}

async function loadPackages() {
  try {
    const data = await getJson('/api/wlm/packages')
    packages.value = data.packages || []
  } catch (_) {}
}

onMounted(loadPackages)
</script>

<template>
  <div class="wl-page-head">
    <div>
      <div class="wl-section-index">Manifest Inspector</div>
      <h1 class="wl-page-title">manifest.wlm 检查器</h1>
      <p class="wl-section-desc">解析签名 Protobuf manifest，检查 Ed25519 签名状态、profile ID、artifact targets、大小组成以及与当前 catalog 的兼容性。</p>
    </div>
    <button class="wl-btn wl-btn-outlined" type="button" @click="loadPackages">刷新包列表</button>
  </div>
  <WlReveal :show="!!error"><div class="wl-alert">{{ error }}</div></WlReveal>

  <div class="wl-grid-2">
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>上传 manifest.wlm</span><span class="wl-card-sub">Protobuf envelope</span></div>
      <div class="wl-dropzone" @click="fileInput?.click()">
        <input ref="fileInput" type="file" accept=".wlm" @change="pickFile" />
        <WlIcon name="manifest" :size="24" />
        <span class="wl-dropzone-title">{{ selectedFile ? selectedFile.name : '点击选择 manifest.wlm' }}</span>
        <span class="wl-card-sub">{{ selectedFile ? formatBytes(selectedFile.size) : '最大 2 MiB · 只在本地解析，不上传到第三方' }}</span>
      </div>
      <button class="wl-btn wl-btn-primary wl-btn-block" type="button" :disabled="loading || !selectedFile" @click="inspectSelectedFile">
        <span v-if="loading" class="wl-spinner"></span>解析并验证
      </button>
    </div>
    <div class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>从 GitHub 解析</span><span class="wl-card-sub">仓库 / Release / raw URL</span></div>
      <div class="wl-field">
        <label>GitHub URL</label>
        <input v-model="url" class="wl-input" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" />
        <span class="wl-hint">仅支持 github.com、raw.githubusercontent.com；支持私有仓库通过服务端 GITHUB_TOKEN。</span>
      </div>
      <button class="wl-btn wl-btn-tonal wl-btn-block" type="button" :disabled="loading" @click="inspectUrl">
        <span v-if="loading" class="wl-spinner"></span>解析 GitHub
      </button>
      <WlReveal :show="!!githubResult">
        <div v-if="githubResult" class="wl-info-box">
          <div>仓库：{{ githubResult.owner || '—' }}/{{ githubResult.repo || '—' }}</div>
          <div>类型：{{ githubResult.kind }}</div>
        </div>
      </WlReveal>
    </div>
  </div>

  <WlReveal :show="!!(githubResult && releaseTableRows.length)">
    <div v-if="githubResult && releaseTableRows.length" class="wl-card wl-card-spaced">
      <div class="wl-card-title" style="margin: 0;"><span>GitHub Releases</span><span class="wl-card-sub">{{ releaseTableRows.length }} 条</span></div>
      <WlDataTable :columns="releaseColumns" :rows="releaseTableRows" row-key="tagName" empty-text="未发现 Release">
        <template #cell-inspection="{ row }">
          <button v-if="row.inspection" class="wl-btn wl-btn-tonal wl-btn-sm" type="button" @click="selectReleaseInspection(row)">查看解析</button>
          <span v-else class="wl-muted">无 manifest.wlm</span>
        </template>
      </WlDataTable>
    </div>
  </WlReveal>

  <WlmReport :report="report" />

  <div class="wl-card wl-card-spaced">
    <div class="wl-card-title" style="margin: 0;"><span>已签名包</span><span class="wl-card-sub">{{ packages.length }} 个</span></div>
    <WlDataTable :columns="packageColumns" :rows="packages" row-key="sha256" searchable empty-text="还没有通过 /api/wlm/sign 生成的包">
      <template #cell-downloadUrl="{ row }">
        <button class="wl-btn wl-btn-tonal wl-btn-sm" type="button" @click.stop="downloadPackage(row)">下载</button>
      </template>
    </WlDataTable>
  </div>
</template>
