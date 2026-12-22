<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import { WlBadge, WlButton, WlErrorState, WlFileDropzone, WlInput, WlPageHeader, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import type { GitHubResult, ManifestInspection, ManifestInspectResponse } from '../api/types'
import { errorMessage } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { validateGitHubUrl } from '../features/github/validateUrl'
import { useDownloadsStore } from '../stores/downloads'
import { useToastStore } from '../stores/toast'
import { useClipboard } from '../composables/useClipboard'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

type Source = { file: File } | { url: string }
const toast = useToastStore()
const copyText = useClipboard()
const downloads = useDownloadsStore()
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
const tabItems = computed(() => [
  { id: 'file', label: t('检查文件', 'Inspect file'), icon: 'upload' },
  { id: 'github', label: t('GitHub 地址', 'GitHub URL'), icon: 'github' },
  { id: 'packages', label: t('已签名包', 'Signed packages'), icon: 'package', count: packages.value.length },
])
const packageColumns = computed<TableColumn[]>(() => [
  { key: 'pluginId', label: 'Plugin', sortable: true }, { key: 'version', label: t('版本', 'Version'), compact: true },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'createdAt', label: t('创建时间', 'Created'), compact: true, format: (value) => formatTime(value) },
  { key: 'downloadUrl', label: t('操作', 'Actions'), compact: true },
])
const releaseRows = computed(() => {
  const result = githubResult.value
  if (!result) return []
  const rows = (result.releases || []).map((release) => ({ tagName: release.tagName, name: release.name, publishedAt: release.publishedAt, assets: release.assets, inspection: release.manifestInspection }))
  if (!rows.length && result.manifestInspection) rows.push({ tagName: result.assetName || result.kind, name: result.kind, publishedAt: undefined, assets: [], inspection: result.manifestInspection })
  return rows
})
const releaseColumns = computed<TableColumn[]>(() => [
  { key: 'tagName', label: 'Tag' }, { key: 'name', label: 'Release' },
  { key: 'publishedAt', label: t('发布时间', 'Published'), format: (value) => formatTime(value) },
  { key: 'assets', label: t('资产数', 'Assets'), align: 'right', format: (value) => String(value?.length || 0) }, { key: 'inspection', label: 'manifest.wlm' },
])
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
  if (!selectedFile.value) { validationError.value = t('请先选择 manifest.wlm 文件', 'Select a manifest.wlm file first'); return }
  return inspect({ file: selectedFile.value })
}
function inspectUrl() {
  try { return inspect({ url: validateGitHubUrl(url.value) }) } catch (cause) { validationError.value = errorMessage(cause) }
}
function retryInspection() { if (lastRequest) return inspect(lastRequest) }
function loadPackages() { return packageTask.run() }
async function downloadPackage(sha: string) {
  if (downloadTask.pending.value) return
  const filename = `manifest-${shortHash(sha, 8).replace('…', '')}.wlm`
  const dlId = downloads.begin({ kind: 'manifest', name: filename, detail: 'manifest.wlm' })
  const result = await downloadTask.run(sha)
  if (result.ok) {
    downloads.finish(dlId, { sizeBytes: result.value.size })
    triggerDownload(result.value, filename)
    toast.show(t('已开始下载 manifest.wlm', 'Started downloading manifest.wlm'))
  } else {
    downloads.fail(dlId, downloadTask.error.value || undefined)
  }
}
onMounted(loadPackages)
</script>

<template>
  <WlPageHeader eyebrow="Manifest Inspector" :title="t('manifest.wlm 检查器', 'manifest.wlm Inspector')" :description="t('检查签名信封、运行契约、产物目标和完整 Profile ID。文件解析与签名验证在当前服务端进行。', 'Inspect signature envelopes, runtime contracts, artifact targets, and full Profile IDs. File parsing and signature verification run on the current server.')"><template #actions><WlButton variant="outlined" icon="refresh" :loading="packagesLoading" @click="loadPackages">{{ t('刷新包列表', 'Refresh packages') }}</WlButton></template></WlPageHeader>
  <WlErrorState v-if="error" :title="t('检查或下载失败', 'Inspection or download failed')" :message="error" :show-retry="!!inspection.error.value" @retry="retryInspection" />
  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-wlm-tabs-collapsed" :aria-label="t('Manifest 检查来源', 'Manifest inspection source')">
    <section v-if="activeTab === 'file'" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('检查本地文件', 'Inspect local file') }}</h2><span class="wl-section-sub">{{ t('Protobuf manifest envelope · 不上传至第三方', 'Protobuf manifest envelope · never sent to third parties') }}</span></div><WlFileDropzone v-model="selectedFile" accept=".wlm" icon="manifest" :title="t('选择或拖放 manifest.wlm', 'Select or drop manifest.wlm')" :hint="t('上传大小限制以服务端配置为准', 'Upload size limit follows server configuration')" :disabled="loading" @reject="toast.show" /><div class="wl-form-actions"><p>{{ t('报告区分结构有效性、签名状态与 Profile 兼容性。', 'The report distinguishes structural validity, signature status, and Profile compatibility.') }}</p><WlButton variant="primary" icon="shield" :loading="loading" :disabled="!selectedFile" @click="inspectSelectedFile">{{ t('解析并验证', 'Parse and verify') }}</WlButton></div></section>
    <section v-else-if="activeTab === 'github'" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('检查 GitHub 地址', 'Inspect GitHub URL') }}</h2><span class="wl-section-sub">{{ t('仓库、Release、下载或 raw URL', 'Repository, release, download, or raw URL') }}</span></div><WlInput v-model="url" prefix-icon="github" clearable aria-label="Manifest GitHub URL" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" :disabled="loading" @enter="inspectUrl" /><p class="wl-info-box">{{ t('仅接受 GitHub 的 HTTPS 地址。私有仓库使用服务端 GitHub token；离线模式不能解析远程地址。', 'Only GitHub HTTPS URLs are accepted. Private repositories use the server-side GitHub token; offline mode cannot resolve remote URLs.') }}</p><div class="wl-form-actions"><p>{{ t('从响应中选择实际存在的 manifest。', 'Select an existing manifest from the response.') }}</p><WlButton variant="primary" icon="search" :loading="loading" @click="inspectUrl">{{ t('解析 GitHub', 'Resolve GitHub') }}</WlButton></div></section>
    <section v-else class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('已签名包', 'Signed packages') }}</h2><span class="wl-section-sub">{{ t(`${packages.length} 个本地包 · 构建详情页可生成新包`, `${packages.length} local packages · create new ones from a build detail page`) }}</span></div><WlErrorState v-if="packageTask.error.value" :title="t('包列表读取失败', 'Failed to load packages')" :message="packageTask.error.value" @retry="loadPackages" /><WlTable :columns="packageColumns" :rows="packages" row-key="sha256" :loading="packagesLoading" searchable :page-size="15" :aria-label="t('已签名包', 'Signed packages')" :search-placeholder="t('搜索 Plugin、版本或摘要', 'Search plugin, version, or digest')" empty-icon="manifest" :empty-text="t('还没有已签名包', 'No signed packages yet')" :empty-description="t('构建成功后，在构建详情中签名并保存 manifest.wlm。', 'After a successful build, sign and save manifest.wlm from the build details page.')"><template #cell-downloadUrl="{ row }"><div class="wl-btn-row-tight"><WlButton variant="tonal" size="sm" icon="download" :disabled="downloadTask.pending.value" @click="downloadPackage(row.sha256)">{{ t('下载', 'Download') }}</WlButton><WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.sha256" data-wl-tooltip-mono="true" :aria-label="t('复制 SHA-256', 'Copy SHA-256')" @click="copyText(row.sha256, 'Manifest SHA-256')" /></div></template><template #empty-action><WlButton variant="tonal" size="sm" to="/builds">{{ t('构建中心', 'Build Center') }}</WlButton></template></WlTable></section>
  </WlVerticalTabs>
  <Transition name="wl-panel">
    <section v-if="githubResult && releaseRows.length" class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('GitHub manifest 结果', 'GitHub manifest results') }}</h2><span class="wl-section-sub">{{ githubResult.owner || '—' }} / {{ githubResult.repo || '—' }}</span></div><WlTable :columns="releaseColumns" :rows="releaseRows" row-key="tagName" :aria-label="t('GitHub manifest 结果', 'GitHub manifest results')"><template #cell-inspection="{ row }"><WlButton v-if="row.inspection" variant="tonal" size="sm" icon="manifest" @click="report = row.inspection">{{ t('查看报告', 'View report') }}</WlButton><WlBadge v-else variant="neutral">{{ t('未发现 manifest', 'No manifest found') }}</WlBadge></template></WlTable></section>
  </Transition>
  <Transition name="wl-panel">
    <div v-if="report" class="wl-stack-lg">
      <div class="wl-resource-notes">{{ t('已完成检查的来源：', 'Inspected source:') }}<span class="wl-break">{{ sourceLabel }}</span></div>
      <WlmReport :report="report" />
    </div>
  </Transition>
</template>
