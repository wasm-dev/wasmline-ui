<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import {
  WlBadge,
  WlButton,
  WlErrorState,
  WlFileDropzone,
  WlInput,
  WlPageHeader,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { downloadBlob, getJson, uploadForm } from '../api/client'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

const toast = useToastStore()
const selectedFile = ref<File | null>(null)
const url = ref('')
const loading = ref(false)
const packagesLoading = ref(true)
const error = ref('')
const report = ref<any>(null)
const githubResult = ref<any>(null)
const packages = ref<any[]>([])

const packageColumns: TableColumn[] = [
  { key: 'pluginId', label: 'Plugin', sortable: true },
  { key: 'version', label: '版本' },
  { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'createdAt', label: '创建时间', sortable: true, format: (value) => formatTime(value) },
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
    rows.push({
      tagName: result.assetName || result.kind,
      name: result.kind,
      publishedAt: '',
      assets: [],
      inspection: result.manifestInspection,
    })
  }
  return rows
})

const releaseColumns: TableColumn[] = [
  { key: 'tagName', label: 'Tag' },
  { key: 'name', label: 'Release' },
  { key: 'publishedAt', label: '发布时间', format: (value) => formatTime(value) },
  { key: 'assets', label: '资产', align: 'right', format: (value) => `${(value || []).length} 个` },
  { key: 'inspection', label: 'manifest.wlm' },
]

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
      const candidate =
        (result.github?.releases || []).map((release: any) => release.manifestInspection).find(Boolean) ||
        result.github?.manifestInspection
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
  packagesLoading.value = true
  try {
    const data = await getJson('/api/wlm/packages')
    packages.value = data.packages || []
  } catch (err) {
    error.value = err instanceof Error ? err.message : String(err)
  } finally {
    packagesLoading.value = false
  }
}

onMounted(loadPackages)
</script>

<template>
  <WlPageHeader
    eyebrow="Manifest Inspector"
    title="manifest.wlm 检查器"
    description="解析签名 Protobuf manifest，检查 Ed25519 签名状态、profile ID、artifact targets、大小组成以及与当前 catalog 的兼容性。"
  >
    <template #actions>
      <WlButton variant="outlined" icon="refresh" :loading="packagesLoading" @click="loadPackages">刷新包列表</WlButton>
    </template>
  </WlPageHeader>

  <WlErrorState v-if="error" title="解析或请求失败" :message="error" :show-retry="false" />

  <div class="wl-grid-2">
    <section class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">上传 manifest.wlm</h2>
          <span class="wl-section-sub">Protobuf envelope · 仅本地服务端解析</span>
        </div>
      </div>

      <WlFileDropzone
        v-model="selectedFile"
        accept=".wlm"
        icon="manifest"
        title="拖放或点击选择 manifest.wlm"
        hint="最大 2 MiB · 不会上传至第三方服务"
        :disabled="loading"
        @reject="(msg) => toast.show(msg)"
      />

      <WlButton
        variant="primary"
        icon="shield"
        block
        :loading="loading"
        :disabled="!selectedFile"
        @click="inspectSelectedFile"
      >
        {{ loading ? '解析验证中…' : '解析并验证' }}
      </WlButton>
    </section>

    <section class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">从 GitHub 解析</h2>
          <span class="wl-section-sub">仓库 / Release / raw URL</span>
        </div>
      </div>

      <div class="wl-field">
        <label class="wl-field-label">GitHub URL</label>
        <WlInput
          v-model="url"
          prefix-icon="github"
          clearable
          placeholder="https://github.com/owner/repo/releases/tag/v1.0.0"
          :disabled="loading"
          @enter="inspectUrl"
        />
        <span class="wl-field-hint">支持 github.com 与 raw.githubusercontent.com；私有仓库通过服务端 GITHUB_TOKEN 访问。</span>
      </div>

      <WlButton
        variant="tonal"
        icon="search"
        block
        :loading="loading"
        :disabled="!url.trim()"
        @click="inspectUrl"
      >
        解析 GitHub
      </WlButton>

      <Transition name="wl-page">
        <div v-if="githubResult" class="wl-info-box">
          <div>仓库：{{ githubResult.owner || '—' }}/{{ githubResult.repo || '—' }}</div>
          <div>类型：{{ githubResult.kind }}</div>
        </div>
      </Transition>
    </section>
  </div>

  <Transition name="wl-page">
    <section v-if="githubResult && releaseTableRows.length" class="wl-card wl-card-spaced">
      <div class="wl-section-head">
        <div class="wl-section-head-main">
          <h2 class="wl-section-title">GitHub Releases</h2>
          <span class="wl-section-sub">{{ releaseTableRows.length }} 条</span>
        </div>
      </div>
      <WlTable :columns="releaseColumns" :rows="releaseTableRows" row-key="tagName" empty-text="未发现 Release">
        <template #cell-inspection="{ row }">
          <WlButton v-if="row.inspection" variant="tonal" size="sm" icon="manifest" @click="selectReleaseInspection(row)">
            查看解析
          </WlButton>
          <WlBadge v-else variant="neutral">无 manifest.wlm</WlBadge>
        </template>
      </WlTable>
    </section>
  </Transition>

  <WlmReport :report="report" />

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">已签名包</h2>
        <span class="wl-section-sub">{{ packages.length }} 个本地签名包</span>
      </div>
    </div>
    <WlTable
      :columns="packageColumns"
      :rows="packages"
      row-key="sha256"
      :loading="packagesLoading && packages.length === 0"
      searchable
      search-placeholder="搜索 pluginId、版本或 SHA-256"
      empty-icon="manifest"
      empty-text="还没有已签名的 manifest.wlm 包"
      empty-description="在构建详情页完成构建后，可通过签名表单生成并保存 manifest.wlm。"
    >
      <template #cell-downloadUrl="{ row }">
        <WlButton variant="tonal" size="sm" icon="download" @click.stop="downloadPackage(row)">下载</WlButton>
      </template>
    </WlTable>
  </section>
</template>
