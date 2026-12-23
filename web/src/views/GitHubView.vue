<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import { WlBadge, WlButton, WlEmptyState, WlErrorState, WlInput, WlKpiCard, WlPageHeader, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import type { ManifestInspection } from '../api/types'
import { errorMessage } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useTabQuery } from '../composables/useTabQuery'
import { validateGitHubUrl } from '../features/github/validateUrl'
import { formatBytes, formatTime } from '../utils/format'
import { readStored, writeStored } from '../utils/storage'
import { t } from '../i18n'

const HISTORY_KEY = 'wasmline_ui_github_history'
function loadHistory(): string[] {
  try {
    const parsed = JSON.parse(readStored(HISTORY_KEY, '[]'))
    return Array.isArray(parsed) ? parsed.filter((v): v is string => typeof v === 'string').slice(0, 8) : []
  } catch { return [] }
}
const recentUrls = ref<string[]>(loadHistory())
function rememberUrl(next: string) {
  const updated = [next, ...recentUrls.value.filter((u) => u !== next)].slice(0, 8)
  recentUrls.value = updated
  writeStored(HISTORY_KEY, JSON.stringify(updated))
}

const url = ref('')
const sourceUrl = ref('')
const validationError = ref('')
const resource = useAsyncTask((signal, value: string) => api.github(value, signal))
const result = resource.data
const loading = resource.pending
const error = computed(() => validationError.value || resource.error.value)
const selectedReport = shallowRef<ManifestInspection | null>(null)
const activeTab = useTabQuery('releases', ['releases', 'assets', 'manifest'])
const releases = computed(() => result.value?.releases || [])
const assets = computed(() => releases.value.flatMap((release) => release.assets.map((asset) => ({ ...asset, tagName: release.tagName }))))
const tabItems = computed(() => [
  { id: 'releases', label: 'Releases', icon: 'tag', count: releases.value.length },
  { id: 'assets', label: t('Release 资产', 'Release assets'), icon: 'package', count: assets.value.length },
  { id: 'manifest', label: t('manifest 报告', 'Manifest report'), icon: 'manifest' },
])
const releaseColumns = computed<TableColumn[]>(() => [
  { key: 'tagName', label: 'Tag', sortable: true }, { key: 'name', label: 'Release' },
  { key: 'publishedAt', label: t('发布时间', 'Published'), format: (value) => formatTime(value) },
  { key: 'assets', label: t('资产数', 'Assets'), align: 'right', format: (value) => String(value?.length || 0) }, { key: 'manifestInspection', label: 'manifest.wlm' },
])
const assetColumns = computed<TableColumn[]>(() => [
  { key: 'tagName', label: 'Release' }, { key: 'name', label: t('文件', 'File'), sortable: true },
  { key: 'size', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'contentType', label: t('类型', 'Type') }, { key: 'downloadUrl', label: t('下载', 'Download') },
])
async function resolve() {
  if (loading.value) return
  validationError.value = ''
  try {
    const value = validateGitHubUrl(url.value)
    if (value !== sourceUrl.value) { resource.reset(); selectedReport.value = null }
    const response = await resource.run(value)
    if (!response.ok) return
    sourceUrl.value = value
    rememberUrl(value)
    selectedReport.value = response.value.manifestInspection || response.value.releases?.find((release) => release.manifestInspection)?.manifestInspection || null
    activeTab.value = selectedReport.value ? 'manifest' : 'releases'
  } catch (cause) { validationError.value = errorMessage(cause) }
}
function select(inspection: ManifestInspection) { selectedReport.value = inspection; activeTab.value = 'manifest' }
</script>

<template>
  <WlPageHeader eyebrow="GitHub Resolver" :title="t('GitHub 解析', 'GitHub Resolver')" :description="t('解析仓库、Release、资产或 raw 文件地址，读取 manifest 签名与兼容信息。', 'Resolve repository, Release, asset, or raw file URLs and read manifest signature and compatibility information.')" />
  <WlErrorState v-if="error" :title="t('GitHub 解析失败', 'GitHub resolution failed')" :message="error" :show-retry="!!resource.error.value" @retry="resolve" />
  <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('输入 GitHub 地址', 'Enter GitHub URL') }}</h2><span class="wl-section-sub">{{ t('支持仓库、releases/tag、releases/download、blob 与 raw 链接', 'Supports repository, releases/tag, releases/download, blob, and raw links') }}</span></div><div class="wl-row"><div class="wl-row-grow"><WlInput v-model="url" prefix-icon="github" clearable aria-label="GitHub URL" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" :disabled="loading" @enter="resolve" /></div><WlButton variant="primary" icon="search" :loading="loading" @click="resolve">{{ t('解析地址', 'Resolve URL') }}</WlButton></div><div v-if="recentUrls.length" class="wl-pill-filter-row" style="margin-top: 10px;"><WlButton v-for="item in recentUrls" :key="item" variant="tonal" size="sm" icon="clock" @click="url = item; resolve()">{{ item.replace(/^https:\/\/github\.com\//, '') }}</WlButton></div><p class="wl-info-box">{{ t('私有仓库与更高请求额度通过服务端 ', 'Private repositories and higher rate limits are configured on the server via ') }}<code>--github-token</code> {{ t('或', 'or') }} <code>WASMLINE_UI_GITHUB_TOKEN</code>{{ t(' 配置。签名密钥和 GitHub token 不传到浏览器。', '. Signing keys and GitHub tokens never reach the browser.') }}</p></section>
  <Transition name="wl-panel" mode="out-in">
    <WlSkeleton v-if="loading && !result" key="gh-skel" variant="card" :count="4" />
    <WlEmptyState v-else-if="!result" key="gh-empty" icon="github" :title="t('输入地址开始解析', 'Enter a URL to start resolving')" :description="t('此处只展示服务端实际返回的 Release、资产和 manifest 报告。', 'Only Releases, assets, and manifest reports actually returned by the server are shown here.')" />
    <div v-else key="gh-result" class="wl-stack-lg">
      <div class="wl-kpi-grid"><WlKpiCard :label="t('资源类型', 'Resource type')" icon="github" :value="result.kind" size="sm" :sub="sourceUrl" /><WlKpiCard label="Owner / Repo" icon="folder" :value="`${result.owner || '—'} / ${result.repo || '—'}`" size="sm" :sub="t('解析后的仓库信息', 'Resolved repository information')" /><WlKpiCard :label="t('已读取 Releases', 'Releases loaded')" icon="tag" :value="releases.length" :sub="t('仓库地址最多读取最近 5 个', 'Repository URLs load up to the latest 5')" /><WlKpiCard :label="t('Release 资产', 'Release assets')" icon="package" :value="assets.length" :sub="result.assetName || t('已读取的附件数量', 'Number of attachments loaded')" /></div>
      <p class="wl-info-box">{{ t('当前显示上次成功解析的结果：', 'Showing the last successfully resolved result:') }}<span class="wl-break">{{ sourceUrl }}</span></p>
      <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-github-tabs-collapsed" :aria-label="t('GitHub 解析结果视图', 'GitHub resolution result views')">
        <section v-if="activeTab === 'releases'" class="wl-card wl-card-spaced"><h2 class="wl-section-title">Releases</h2><WlTable :columns="releaseColumns" :rows="releases" row-key="tagName" aria-label="GitHub Releases" :empty-text="t('没有 Release 记录', 'No Release records')" :empty-description="t('地址可能指向单个文件，或仓库尚未发布 Release。', 'The URL may point to a single file, or the repository has not published a Release.')"><template #cell-manifestInspection="{ row }"><WlButton v-if="row.manifestInspection" variant="tonal" size="sm" icon="manifest" @click="select(row.manifestInspection)">{{ t('查看报告', 'View report') }}</WlButton><WlBadge v-else variant="neutral">{{ t('未发现', 'Not found') }}</WlBadge></template></WlTable></section>
        <section v-else-if="activeTab === 'assets'" class="wl-card wl-card-spaced"><h2 class="wl-section-title">{{ t('Release 资产', 'Release assets') }}</h2><WlTable :columns="assetColumns" :rows="assets" row-key="downloadUrl" searchable :page-size="15" :aria-label="t('Release 资产', 'Release assets')" :search-placeholder="t('搜索文件或 Release', 'Search file or Release')" :empty-text="t('没有 Release 资产', 'No Release assets')"><template #cell-downloadUrl="{ row }"><WlButton v-if="row.downloadUrl" variant="tonal" size="sm" icon="external" :href="row.downloadUrl" target="_blank" rel="noopener noreferrer">{{ t('在 GitHub 下载', 'Download on GitHub') }}</WlButton><span v-else>—</span></template></WlTable></section>
        <WlmReport v-else :report="selectedReport" />
      </WlVerticalTabs>
    </div>
  </Transition>
</template>
