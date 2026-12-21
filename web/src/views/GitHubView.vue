<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import { WlBadge, WlButton, WlEmptyState, WlErrorState, WlInput, WlKpiCard, WlPageHeader, WlSkeleton, WlTable, WlVerticalTabs, type TableColumn } from '../components/ui'
import { api } from '../api/services'
import type { ManifestInspection } from '../api/types'
import { errorMessage } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { validateGitHubUrl } from '../features/github/validateUrl'
import { formatBytes, formatTime } from '../utils/format'

const url = ref('')
const sourceUrl = ref('')
const validationError = ref('')
const resource = useAsyncTask((signal, value: string) => api.github(value, signal))
const result = resource.data
const loading = resource.pending
const error = computed(() => validationError.value || resource.error.value)
const selectedReport = shallowRef<ManifestInspection | null>(null)
const activeTab = ref('releases')
const releases = computed(() => result.value?.releases || [])
const assets = computed(() => releases.value.flatMap((release) => release.assets.map((asset) => ({ ...asset, tagName: release.tagName }))))
const tabItems = computed(() => [{ id: 'releases', label: 'Releases', icon: 'tag', count: releases.value.length }, { id: 'assets', label: 'Release 资产', icon: 'package', count: assets.value.length }, { id: 'manifest', label: 'manifest 报告', icon: 'manifest' }])
const releaseColumns: TableColumn[] = [{ key: 'tagName', label: 'Tag', sortable: true }, { key: 'name', label: 'Release' }, { key: 'publishedAt', label: '发布时间', format: (value) => formatTime(value) }, { key: 'assets', label: '资产数', align: 'right', format: (value) => String(value?.length || 0) }, { key: 'manifestInspection', label: 'manifest.wlm' }]
const assetColumns: TableColumn[] = [{ key: 'tagName', label: 'Release' }, { key: 'name', label: '文件', sortable: true }, { key: 'size', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) }, { key: 'contentType', label: '类型' }, { key: 'downloadUrl', label: '下载' }]
async function resolve() {
  if (loading.value) return
  validationError.value = ''
  try {
    const value = validateGitHubUrl(url.value)
    if (value !== sourceUrl.value) { resource.reset(); selectedReport.value = null }
    const response = await resource.run(value)
    if (!response.ok) return
    sourceUrl.value = value
    selectedReport.value = response.value.manifestInspection || response.value.releases?.find((release) => release.manifestInspection)?.manifestInspection || null
    activeTab.value = selectedReport.value ? 'manifest' : 'releases'
  } catch (cause) { validationError.value = errorMessage(cause) }
}
function select(inspection: ManifestInspection) { selectedReport.value = inspection; activeTab.value = 'manifest' }
</script>

<template>
  <WlPageHeader eyebrow="GitHub Resolver" title="GitHub 解析" description="解析仓库、Release、资产或 raw 文件地址，读取 manifest 签名与兼容信息。" />
  <WlErrorState v-if="error" title="GitHub 解析失败" :message="error" :show-retry="!!resource.error.value" @retry="resolve" />
  <section class="wl-card wl-card-spaced"><div class="wl-section-head-main"><h2 class="wl-section-title">输入 GitHub 地址</h2><span class="wl-section-sub">支持仓库、releases/tag、releases/download、blob 与 raw 链接</span></div><div class="wl-row"><div class="wl-row-grow"><WlInput v-model="url" prefix-icon="github" clearable aria-label="GitHub URL" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" :disabled="loading" @enter="resolve" /></div><WlButton variant="primary" icon="search" :loading="loading" @click="resolve">解析地址</WlButton></div><p class="wl-info-box">私有仓库与更高请求额度通过服务端 <code>--github-token</code> 或 <code>WASMLINE_UI_GITHUB_TOKEN</code> 配置。签名密钥和 GitHub token 不传到浏览器。</p></section>
  <WlSkeleton v-if="loading && !result" variant="card" :count="4" />
  <WlEmptyState v-else-if="!result" icon="github" title="输入地址开始解析" description="此处只展示服务端实际返回的 Release、资产和 manifest 报告。" />
  <div v-if="result" class="wl-stack-lg">
    <div class="wl-kpi-grid"><WlKpiCard label="资源类型" icon="github" :value="result.kind" size="sm" :sub="sourceUrl" /><WlKpiCard label="Owner / Repo" icon="folder" :value="`${result.owner || '—'} / ${result.repo || '—'}`" size="sm" sub="解析后的仓库信息" /><WlKpiCard label="已读取 Releases" icon="tag" :value="releases.length" sub="仓库地址最多读取最近 5 个" /><WlKpiCard label="Release 资产" icon="package" :value="assets.length" :sub="result.assetName || '已读取的附件数量'" /></div>
    <p class="wl-info-box">当前显示上次成功解析的结果：<span class="wl-break">{{ sourceUrl }}</span></p>
    <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-github-tabs-collapsed" aria-label="GitHub 解析结果视图">
      <section v-if="activeTab === 'releases'" class="wl-card wl-card-spaced"><h2 class="wl-section-title">Releases</h2><WlTable :columns="releaseColumns" :rows="releases" row-key="tagName" aria-label="GitHub Releases" empty-text="没有 Release 记录" empty-description="地址可能指向单个文件，或仓库尚未发布 Release。"><template #cell-manifestInspection="{ row }"><WlButton v-if="row.manifestInspection" variant="tonal" size="sm" icon="manifest" @click="select(row.manifestInspection)">查看报告</WlButton><WlBadge v-else variant="neutral">未发现</WlBadge></template></WlTable></section>
      <section v-else-if="activeTab === 'assets'" class="wl-card wl-card-spaced"><h2 class="wl-section-title">Release 资产</h2><WlTable :columns="assetColumns" :rows="assets" row-key="downloadUrl" searchable :page-size="15" aria-label="Release 资产" search-placeholder="搜索文件或 Release" empty-text="没有 Release 资产"><template #cell-downloadUrl="{ row }"><WlButton v-if="row.downloadUrl" variant="tonal" size="sm" icon="external" :href="row.downloadUrl" target="_blank" rel="noopener noreferrer">在 GitHub 下载</WlButton><span v-else>—</span></template></WlTable></section>
      <WlmReport v-else :report="selectedReport" />
    </WlVerticalTabs>
  </div>
</template>
