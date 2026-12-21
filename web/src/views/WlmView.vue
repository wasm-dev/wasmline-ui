<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import { WlBadge, WlButton, WlErrorState, WlFileDropzone, WlInput, WlPageHeader, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import type { GitHubResult, ManifestInspection, ManifestInspectResponse } from '../api/types'
import { errorMessage } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { validateGitHubUrl } from '../features/github/validateUrl'
import { useToastStore } from '../stores/toast'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'

type Source = { file: File } | { url: string }
const toast = useToastStore()
const activeTab = ref('file')
const selectedFile = ref<File | null>(null)
const url = ref('')
const report = shallowRef<ManifestInspection | null>(null)
const githubResult = shallowRef<GitHubResult | null>(null)
const validationError = ref('')
const sourceLabel = ref('')
const inspection = useAsyncTask<ManifestInspectResponse, [Source]>((signal, source) => 'file' in source ? api.manifests.inspectFile(source.file, signal) : api.manifests.inspectUrl(source.url, signal))
const packageTask = useAsyncTask((signal) => api.manifests.list(signal))
const downloadTask = useAsyncTask((signal, sha: string) => api.manifests.download(sha, signal))
const loading = inspection.pending
const packagesLoading = packageTask.pending
const packages = computed(() => packageTask.data.value?.packages || [])
const error = computed(() => [validationError.value, inspection.error.value, downloadTask.error.value].filter(Boolean).join('\n'))
let lastRequest: Source | undefined
const tabItems = computed(() => [{ id: 'file', label: '检查文件', icon: 'upload' }, { id: 'github', label: 'GitHub 地址', icon: 'github' }, { id: 'packages', label: '已签名包', icon: 'package', count: packages.value.length }])
const packageColumns: TableColumn[] = [{ key: 'pluginId', label: 'Plugin', sortable: true }, { key: 'version', label: '版本' }, { key: 'sizeBytes', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'createdAt', label: '创建时间', format: (value) => formatTime(value) }, { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) }, { key: 'downloadUrl', label: '下载' }]
const releaseRows = computed(() => {
  const result = githubResult.value
  if (!result) return []
  const rows = (result.releases || []).map((release) => ({ tagName: release.tagName, name: release.name, publishedAt: release.publishedAt, assets: release.assets, inspection: release.manifestInspection }))
  if (!rows.length && result.manifestInspection) rows.push({ tagName: result.assetName || result.kind, name: result.kind, publishedAt: undefined, assets: [], inspection: result.manifestInspection })
  return rows
})
const releaseColumns: TableColumn[] = [{ key: 'tagName', label: 'Tag' }, { key: 'name', label: 'Release' }, { key: 'publishedAt', label: '发布时间', format: (value) => formatTime(value) }, { key: 'assets', label: '资产数', align: 'right', format: (value) => String(value?.length || 0) }, { key: 'inspection', label: 'manifest.wlm' }]
async function inspect(source: Source) {
  if (loading.value) return
  validationError.value = ''
  report.value = null; githubResult.value = null; inspection.reset(); lastRequest = source
  const result = await inspection.run(source)
  if (!result.ok) return
  sourceLabel.value = 'file' in source ? source.file.name : source.url
  if ('github' in result.value) {
    githubResult.value = result.value.github
    report.value = result.value.github.manifestInspection || result.value.github.releases?.find((release) => release.manifestInspection)?.manifestInspection || null
  } else report.value = result.value
}
function inspectSelectedFile() {
  if (!selectedFile.value) { validationError.value = '请先选择 manifest.wlm 文件'; return }
  return inspect({ file: selectedFile.value })
}
function inspectUrl() {
  try { return inspect({ url: validateGitHubUrl(url.value) }) } catch (cause) { validationError.value = errorMessage(cause) }
}
function retryInspection() { if (lastRequest) return inspect(lastRequest) }
function loadPackages() { return packageTask.run() }
async function downloadPackage(sha: string) {
  if (downloadTask.pending.value) return
  const result = await downloadTask.run(sha)
  if (result.ok) { triggerDownload(result.value, `manifest-${shortHash(sha, 8).replace('…', '')}.wlm`); toast.show('已开始下载 manifest.wlm') }
}
onMounted(loadPackages)
</script>

<template>
  <WlPageHeader eyebrow="Manifest Inspector" title="manifest.wlm 检查器" description="检查签名信封、运行契约、产物目标和完整 Profile ID。文件解析与签名验证在当前服务端进行。"><template #actions><WlButton variant="outlined" icon="refresh" :loading="packagesLoading" @click="loadPackages">刷新包列表</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" title="检查或下载失败" :message="error" :show-retry="!!inspection.error.value" @retry="retryInspection" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-wlm-tabs-collapsed" aria-label="Manifest 检查来源">
    <section v-if="activeTab === 'file'" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">检查本地文件</h2><span class="wl-section-sub">Protobuf manifest envelope · 不上传至第三方</span></div><WlFileDropzone v-model="selectedFile" accept=".wlm" icon="manifest" title="选择或拖放 manifest.wlm" hint="上传大小限制以服务端配置为准" :disabled="loading" @reject="toast.show" /><div class="wl-form-actions"><p>报告区分结构有效性、签名状态与 Profile 兼容性。</p><WlButton variant="primary" icon="shield" :loading="loading" :disabled="!selectedFile" @click="inspectSelectedFile">解析并验证</WlButton></div></section>
    <section v-else-if="activeTab === 'github'" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">检查 GitHub 地址</h2><span class="wl-section-sub">仓库、Release、下载或 raw URL</span></div><WlInput v-model="url" prefix-icon="github" clearable aria-label="Manifest GitHub URL" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" :disabled="loading" @enter="inspectUrl" /><p class="wl-info-box">仅接受 GitHub 的 HTTPS 地址。私有仓库使用服务端 GitHub token；离线模式不能解析远程地址。</p><div class="wl-form-actions"><p>从响应中选择实际存在的 manifest。</p><WlButton variant="primary" icon="search" :loading="loading" @click="inspectUrl">解析 GitHub</WlButton></div></section>
    <section v-else class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">已签名包</h2><span class="wl-section-sub">{{ packages.length }} 个本地包 · 构建详情页可生成新包</span></div><WlErrorState v-if="packageTask.error.value" title="包列表读取失败" :message="packageTask.error.value" @retry="loadPackages" /><WlTable :columns="packageColumns" :rows="packages" row-key="sha256" :loading="packagesLoading" searchable :page-size="15" aria-label="已签名包" search-placeholder="搜索 Plugin、版本或摘要" empty-icon="manifest" empty-text="还没有已签名包" empty-description="构建成功后，在构建详情中签名并保存 manifest.wlm。"><template #cell-downloadUrl="{ row }"><WlButton variant="tonal" size="sm" icon="download" :disabled="downloadTask.pending.value" @click="downloadPackage(row.sha256)">下载</WlButton></template><template #empty-action><WlButton variant="tonal" size="sm" to="/builds">构建中心</WlButton></template></WlTable></section>
  </WlVerticalTabs>
  <section v-if="githubResult && releaseRows.length" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">GitHub manifest 结果</h2><span class="wl-section-sub">{{ githubResult.owner || '—' }} / {{ githubResult.repo || '—' }}</span></div><WlTable :columns="releaseColumns" :rows="releaseRows" row-key="tagName" aria-label="GitHub manifest 结果"><template #cell-inspection="{ row }"><WlButton v-if="row.inspection" variant="tonal" size="sm" icon="manifest" @click="report = row.inspection">查看报告</WlButton><WlBadge v-else variant="neutral">未发现 manifest</WlBadge></template></WlTable></section>
  <div v-if="report" class="wl-resource-notes">已完成检查的来源：<span class="wl-break">{{ sourceLabel }}</span></div>
  <WlmReport :report="report" />
</template>
