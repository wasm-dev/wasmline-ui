<script setup lang="ts">
import { computed, ref } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import {
  WlBadge,
  WlButton,
  WlEmptyState,
  WlErrorState,
  WlInput,
  WlKpiCard,
  WlPageHeader,
  WlSkeleton,
  WlTable,
  type TableColumn,
} from '../components/ui'
import { postJson } from '../api/client'
import { formatBytes, formatTime } from '../utils/format'

const url = ref('')
const loading = ref(false)
const error = ref('')
const result = ref<any>(null)
const selectedReport = ref<any>(null)

const releases = computed(() => result.value?.releases || [])
const releaseColumns: TableColumn[] = [
  { key: 'tagName', label: 'Tag', sortable: true },
  { key: 'name', label: 'Release' },
  { key: 'publishedAt', label: '发布时间', sortable: true, format: (value) => formatTime(value) },
  { key: 'assets', label: '资产数', align: 'right', format: (value) => String((value || []).length) },
  { key: 'manifestInspection', label: 'manifest.wlm' },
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
  { key: 'name', label: '文件', sortable: true },
  { key: 'size', label: '大小', align: 'right', sortable: true, format: (value) => formatBytes(value) },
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
  <WlPageHeader
    eyebrow="GitHub Resolver"
    title="GitHub 仓库解析"
    description="解析 GitHub 仓库、Release、Release 资产或 raw URL，读取 manifest.wlm 并展示签名与兼容性；仅允许 HTTPS GitHub 域名，限制重定向与响应大小。"
  />

  <WlErrorState v-if="error" title="GitHub 解析失败" :message="error" @retry="resolve" />

  <section class="wl-card wl-card-spaced">
    <div class="wl-section-head">
      <div class="wl-section-head-main">
        <h2 class="wl-section-title">输入 GitHub URL</h2>
        <span class="wl-section-sub">支持仓库主页 / releases/tag / releases/download / blob / raw 链接</span>
      </div>
    </div>

    <div class="wl-row">
      <div class="wl-row-grow">
        <WlInput
          v-model="url"
          prefix-icon="github"
          clearable
          placeholder="https://github.com/owner/repo/releases/tag/v1.0.0"
          aria-label="GitHub URL"
          :disabled="loading"
          @enter="resolve"
        />
      </div>
      <WlButton variant="primary" icon="search" :loading="loading" :disabled="!url.trim()" @click="resolve">
        {{ loading ? '解析中…' : '解析' }}
      </WlButton>
    </div>

    <div class="wl-info-box">
      私有仓库请在服务端配置 <code>GITHUB_TOKEN</code> 或 <code>WASMLINE_UI_GITHUB_TOKEN</code>；单次响应大小上限 2 MiB。
    </div>
  </section>

  <template v-if="loading && !result">
    <WlSkeleton variant="kpi" :count="4" />
    <WlSkeleton variant="card" :count="4" />
  </template>

  <Transition name="wl-page" mode="out-in">
    <WlEmptyState
      v-if="!loading && !result"
      key="github-empty"
      icon="github"
      title="输入 GitHub 地址开始解析"
      description="支持仓库地址、指定 Tag 的 Release、Release Asset 下载链接或 raw.githubusercontent.com 文件链接。"
    />
    <div v-else-if="result" key="github-result" class="wl-stack-lg">
      <div class="wl-kpi-grid">
        <WlKpiCard
          label="资源类型"
          icon="github"
          :value="result.kind || '—'"
          size="sm"
          :sub="result.repositoryUrl || result.rawUrl || result.downloadUrl || '—'"
        />
        <WlKpiCard
          label="Owner / Repo"
          icon="folder"
          :value="`${result.owner || '—'} / ${result.repo || '—'}`"
          size="sm"
          sub="GitHub 仓库"
        />
        <WlKpiCard label="Releases" icon="tag" :value="releases.length" sub="最多展示最近 5 个" />
        <WlKpiCard label="资产数量" icon="package" :value="assets.length" :sub="result.assetName || 'Release 附件汇总'" />
      </div>

      <section v-if="releases.length" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">Releases</h2>
            <span class="wl-section-sub">{{ releases.length }} 条记录</span>
          </div>
        </div>
        <WlTable :columns="releaseColumns" :rows="releases" row-key="tagName" empty-text="没有发现 Release">
          <template #cell-manifestInspection="{ row }">
            <WlButton v-if="row.manifestInspection" variant="tonal" size="sm" icon="manifest" @click="inspectRelease(row)">
              查看解析
            </WlButton>
            <WlBadge v-else variant="neutral">未发现</WlBadge>
          </template>
        </WlTable>
      </section>

      <section v-if="assets.length" class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">Release 资产</h2>
            <span class="wl-section-sub">{{ assets.length }} 个附件</span>
          </div>
        </div>
        <WlTable :columns="assetColumns" :rows="assets" row-key="downloadUrl" searchable search-placeholder="搜索文件名或 Release" empty-text="没有资产文件">
          <template #cell-downloadUrl="{ row }">
            <WlButton
              v-if="row.downloadUrl"
              variant="tonal"
              size="sm"
              icon="external"
              :href="row.downloadUrl"
              target="_blank"
              rel="noreferrer"
            >
              下载
            </WlButton>
            <span v-else class="wl-muted">—</span>
          </template>
        </WlTable>
      </section>

      <WlmReport :report="selectedReport" />
    </div>
  </Transition>
</template>
