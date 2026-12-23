<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from 'vue'
import WlmReport from '../components/WlmReport.vue'
import {
  WlBadge, WlButton, WlCheckbox, WlErrorState, WlFileDropzone, WlInput, WlKpiCard,
  WlPageHeader, WlSelect, WlTable, WlVerticalTabs, type TableColumn,
} from '../components/ui'
import { api } from '../api/services'
import type {
  GeneratedKeyPair, GitHubResult, ManifestDiffReport, ManifestInspection, ManifestInspectResponse,
} from '../api/types'
import { errorMessage } from '../api/client'
import { useAsyncTask } from '../composables/useAsyncTask'
import { useTabQuery } from '../composables/useTabQuery'
import { validateGitHubUrl } from '../features/github/validateUrl'
import { useConfirm } from '../stores/confirm'
import { useDownloadsStore } from '../stores/downloads'
import { useHandoffStore } from '../stores/handoff'
import { useToastStore } from '../stores/toast'
import { useClipboard } from '../composables/useClipboard'
import { formatBytes, formatTime, shortHash, triggerDownload } from '../utils/format'
import { t } from '../i18n'

type Source = { file: File; extraKeys?: string[] } | { url: string }
const toast = useToastStore()
const copyText = useClipboard()
const downloads = useDownloadsStore()
const handoff = useHandoffStore()
const { confirm } = useConfirm()

const activeTab = useTabQuery('file', ['file', 'github', 'packages', 'diff', 'keys'])
const selectedFile = ref<File | null>(null)
const adHocKeys = ref('')
const url = ref('')
const report = shallowRef<ManifestInspection | null>(null)
const githubResult = shallowRef<GitHubResult | null>(null)
const validationError = ref('')
const sourceLabel = ref('')

const inspection = useAsyncTask<ManifestInspectResponse, [Source]>((signal, source) =>
  'file' in source ? api.manifests.inspectFile(source.file, signal, source.extraKeys) : api.manifests.inspectUrl(source.url, signal),
)
const packageTask = useAsyncTask((signal) => api.manifests.list(signal))
const downloadTask = useAsyncTask((signal, sha: string) => api.manifests.download(sha, signal))
const bundleTask = useAsyncTask((signal, sha: string) => api.manifests.bundle(sha, signal))
const deletePkgTask = useAsyncTask((signal, sha: string) => api.manifests.remove(sha, signal))
const keysTask = useAsyncTask((signal) => api.keys.list(signal))
const addKeyTask = useAsyncTask((signal, payload: { publicKeyHex: string; keyId?: string; label?: string }) => api.keys.add(payload, signal))
const deleteKeyTask = useAsyncTask((signal, hex: string) => api.keys.remove(hex, signal))
const genKeyTask = useAsyncTask((signal, payload: { label?: string; keyId?: string; trustPublicKey?: boolean }) => api.keys.generate(payload, signal))
const diffShaTask = useAsyncTask((signal, left: string, right: string) => api.diff.manifestsBySha(left, right, signal))
const diffFileTask = useAsyncTask((signal, left: File, right: File) => api.diff.manifestsUpload(left, right, signal))

// Diff state
const diffLeftSha = ref('')
const diffRightSha = ref('')
const diffLeftFile = ref<File | null>(null)
const diffRightFile = ref<File | null>(null)
const diffReport = computed<ManifestDiffReport | null>(() => diffShaTask.data.value || diffFileTask.data.value)

// Keys state
const newKeyHex = ref('')
const newKeyId = ref('')
const newKeyLabel = ref('')
const genLabel = ref('')
const genTrustPublic = ref(true)
const generatedPair = ref<GeneratedKeyPair | null>(null)

const loading = inspection.pending
const packagesLoading = packageTask.pending
const packages = computed(() => packageTask.data.value?.packages || [])
const trustedKeys = computed(() => keysTask.data.value?.keys || [])
const error = computed(() => [
  validationError.value, inspection.error.value, downloadTask.error.value, bundleTask.error.value,
  deletePkgTask.error.value, addKeyTask.error.value, deleteKeyTask.error.value, genKeyTask.error.value,
  diffShaTask.error.value, diffFileTask.error.value,
].filter(Boolean).join('\n'))

let lastRequest: Source | undefined
const tabItems = computed(() => [
  { id: 'file', label: t('检查文件', 'Inspect file'), icon: 'upload' },
  { id: 'github', label: t('GitHub 地址', 'GitHub URL'), icon: 'github' },
  { id: 'packages', label: t('已签名包', 'Signed packages'), icon: 'package', count: packages.value.length },
  { id: 'diff', label: t('Manifest 对比', 'Manifest Diff'), icon: 'sliders' },
  { id: 'keys', label: t('密钥管理', 'Key Manager'), icon: 'shield', count: trustedKeys.value.length },
])

const packageOptions = computed(() =>
  packages.value.map((p) => ({
    label: `${p.pluginId || shortHash(p.sha256, 10)} @ ${p.version || '—'} (${shortHash(p.sha256, 8)})`,
    value: p.sha256,
  })),
)

const packageColumns = computed<TableColumn[]>(() => [
  { key: 'pluginId', label: 'Plugin', sortable: true },
  { key: 'version', label: t('版本', 'Version'), compact: true },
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
  { key: 'assets', label: t('资产数', 'Assets'), align: 'right', format: (value) => String(value?.length || 0) },
  { key: 'inspection', label: 'manifest.wlm' },
])
const keyColumns = computed<TableColumn[]>(() => [
  { key: 'label', label: t('标签', 'Label'), sortable: true },
  { key: 'keyId', label: 'Key ID', compact: true },
  { key: 'publicKeyHex', label: t('公钥 (Ed25519)', 'Public key (Ed25519)'), mono: true, format: (v) => shortHash(v, 22) },
  { key: 'source', label: t('来源', 'Source'), compact: true },
  { key: 'actions', label: t('操作', 'Actions'), compact: true },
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
  const extraKeys = adHocKeys.value.split(/[\s,]+/).map((s) => s.trim()).filter(Boolean)
  return inspect({ file: selectedFile.value, extraKeys })
}
function inspectUrl() {
  try { return inspect({ url: validateGitHubUrl(url.value) }) } catch (cause) { validationError.value = errorMessage(cause) }
}
function retryInspection() { if (lastRequest) return inspect(lastRequest) }
function loadPackages() { return Promise.all([packageTask.run(), keysTask.run()]) }

function inspectLocalPackage(row: any) {
  if (row.report) {
    report.value = row.report
    sourceLabel.value = `${row.pluginId || shortHash(row.sha256, 10)} @ ${row.version || '—'}`
    toast.show(t('已打开本地签名包报告', 'Opened local signed package report'), { variant: 'info' })
  }
}

async function downloadPackage(sha: string) {
  if (downloadTask.pending.value) return
  const filename = `manifest-${shortHash(sha, 8).replace('…', '')}.wlm`
  const dlId = downloads.begin({ kind: 'manifest', name: filename, detail: 'manifest.wlm' })
  const result = await downloadTask.run(sha)
  if (result.ok) {
    downloads.finish(dlId, { sizeBytes: result.value.size })
    triggerDownload(result.value, filename)
    toast.show(t('已开始下载 manifest.wlm', 'Started downloading manifest.wlm'), { variant: 'success' })
  } else downloads.fail(dlId, downloadTask.error.value || undefined)
}

async function downloadPackageBundle(row: any) {
  if (bundleTask.pending.value) return
  const filename = `${row.pluginId || 'wasmline-plugin'}-${row.version || 'bundle'}.zip`
  const dlId = downloads.begin({ kind: 'manifest', name: filename, detail: 'Release Bundle (.zip)' })
  const result = await bundleTask.run(row.sha256)
  if (result.ok) {
    downloads.finish(dlId, { sizeBytes: result.value.size })
    triggerDownload(result.value, filename)
    toast.show(t('已开始下载发布包 (.zip)', 'Started downloading release bundle (.zip)'), { variant: 'success' })
  } else downloads.fail(dlId, bundleTask.error.value || undefined)
}

async function deletePackage(row: any) {
  await confirm({
    title: t('删除已签名包', 'Delete signed package'),
    message: t('将删除本地保存的 manifest.wlm 包（不影响内容寻址产物仓库）。', 'Deletes the locally stored manifest.wlm package (Artifact Store remains untouched).'),
    detail: `${row.pluginId || ''} @ ${row.version || ''} · ${shortHash(row.sha256, 12)}`,
    confirmText: t('删除', 'Delete'),
    variant: 'danger',
    onConfirm: async () => {
      const res = await deletePkgTask.run(row.sha256)
      if (!res.ok) throw new Error(deletePkgTask.error.value || t('删除失败', 'Delete failed'))
      toast.show(t('签名包已删除', 'Signed package deleted'), { variant: 'success' })
      await packageTask.run()
    },
  })
}

async function addTrustedKey() {
  if (!newKeyHex.value.trim()) return
  const res = await addKeyTask.run({
    publicKeyHex: newKeyHex.value.trim(),
    keyId: newKeyId.value.trim() || undefined,
    label: newKeyLabel.value.trim() || undefined,
  })
  if (res.ok) {
    newKeyHex.value = ''
    newKeyId.value = ''
    newKeyLabel.value = ''
    toast.show(t('可信公钥已添加', 'Trusted public key added'), { variant: 'success' })
    await keysTask.run()
  }
}

async function deleteTrustedKey(hex: string) {
  await confirm({
    title: t('移除可信公钥', 'Remove trusted key'),
    message: t('移除后使用该公钥签名的 manifest 将显示为不可信，直到重新添加。', 'Manifests signed by this key will no longer verify as trusted until re-added.'),
    detail: hex,
    confirmText: t('移除', 'Remove'),
    variant: 'danger',
    onConfirm: async () => {
      const res = await deleteKeyTask.run(hex)
      if (!res.ok) throw new Error(deleteKeyTask.error.value || t('移除失败', 'Remove failed'))
      toast.show(t('可信公钥已移除', 'Trusted key removed'), { variant: 'success' })
      await keysTask.run()
    },
  })
}

async function generateKeypair() {
  const res = await genKeyTask.run({
    label: genLabel.value.trim() || undefined,
    trustPublicKey: genTrustPublic.value,
  })
  if (res.ok) {
    generatedPair.value = res.value
    toast.show(t('已生成新的 Ed25519 密钥对（私钥仅展示这一次）', 'Generated new Ed25519 keypair (private seed shown once)'), { variant: 'success' })
    if (res.value.trusted) await keysTask.run()
  }
}

async function runDiffBySha() {
  if (!diffLeftSha.value || !diffRightSha.value) return
  diffFileTask.reset()
  await diffShaTask.run(diffLeftSha.value, diffRightSha.value)
}

async function runDiffByFiles() {
  if (!diffLeftFile.value || !diffRightFile.value) return
  diffShaTask.reset()
  await diffFileTask.run(diffLeftFile.value, diffRightFile.value)
}

onMounted(async () => {
  void loadPackages()
  const handedReport = handoff.consumeWlmReport()
  if (handedReport) {
    report.value = handedReport.report
    sourceLabel.value = handedReport.label
  }
  const handedFile = handoff.consumeWlmFile()
  if (handedFile) {
    selectedFile.value = handedFile
    activeTab.value = 'file'
    await inspect({ file: handedFile })
  }
})
</script>

<template>
  <WlPageHeader eyebrow="Manifest Inspector" :title="t('manifest.wlm 检查器', 'manifest.wlm Inspector')" :description="t('检查签名信封、对比两份 Manifest 差异、管理可信公钥并按需生成 Ed25519 密钥对。', 'Inspect signature envelopes, diff manifests, manage trusted Ed25519 public keys, and generate keypairs.')">
    <template #actions><WlButton variant="outlined" icon="refresh" :loading="packagesLoading" @click="loadPackages">{{ t('刷新', 'Refresh') }}</WlButton></template>
  </WlPageHeader>
  <WlErrorState v-if="error" :title="t('检查或操作失败', 'Inspection or operation failed')" :message="error" :show-retry="!!inspection.error.value" @retry="retryInspection" />

  <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-wlm-tabs-collapsed" :aria-label="t('Manifest 检查来源', 'Manifest inspection source')">
    <section v-if="activeTab === 'file'" class="wl-card wl-card-spaced">
      <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('检查本地文件', 'Inspect local file') }}</h2><span class="wl-section-sub">{{ t('Protobuf manifest envelope · 自动合并 CLI 与数据库可信公钥', 'Protobuf manifest envelope · verifies against CLI + database trusted keys') }}</span></div>
      <WlFileDropzone v-model="selectedFile" accept=".wlm" icon="manifest" :title="t('选择或拖放 manifest.wlm', 'Select or drop manifest.wlm')" :hint="t('上传大小限制以服务端配置为准', 'Upload size limit follows server configuration')" :disabled="loading" @reject="toast.show" />
      <div class="wl-field" style="margin-top: 12px;">
        <label class="wl-field-label">{{ t('临时附加验签公钥（可选，64 位 hex，多个用逗号分隔）', 'Ad-hoc verification public keys (optional, 64-char hex, comma-separated)') }}</label>
        <WlInput v-model="adHocKeys" placeholder="e.g. 0123abcd..." clearable :disabled="loading" />
      </div>
      <div class="wl-form-actions"><p>{{ t('报告区分结构有效性、签名状态与 Profile 兼容性。', 'The report distinguishes structural validity, signature status, and Profile compatibility.') }}</p><WlButton variant="primary" icon="shield" :loading="loading" :disabled="!selectedFile" @click="inspectSelectedFile">{{ t('解析并验证', 'Parse and verify') }}</WlButton></div>
    </section>

    <section v-else-if="activeTab === 'github'" class="wl-card wl-card-spaced">
      <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('检查 GitHub 地址', 'Inspect GitHub URL') }}</h2><span class="wl-section-sub">{{ t('仓库、Release、下载或 raw URL', 'Repository, release, download, or raw URL') }}</span></div>
      <WlInput v-model="url" prefix-icon="github" clearable aria-label="Manifest GitHub URL" placeholder="https://github.com/owner/repo/releases/tag/v1.0.0" :disabled="loading" @enter="inspectUrl" />
      <p class="wl-info-box">{{ t('仅接受 GitHub 的 HTTPS 地址。私有仓库使用服务端 GitHub token；离线模式不能解析远程地址。', 'Only GitHub HTTPS URLs are accepted. Private repositories use the server-side GitHub token; offline mode cannot resolve remote URLs.') }}</p>
      <div class="wl-form-actions"><p>{{ t('从响应中选择实际存在的 manifest。', 'Select an existing manifest from the response.') }}</p><WlButton variant="primary" icon="search" :loading="loading" @click="inspectUrl">{{ t('解析 GitHub', 'Resolve GitHub') }}</WlButton></div>
    </section>

    <section v-else-if="activeTab === 'packages'" class="wl-card wl-card-spaced">
      <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('已签名包', 'Signed packages') }}</h2><span class="wl-section-sub">{{ t(`${packages.length} 个本地包 · 可直接查看报告、打包下载或删除`, `${packages.length} local packages · inspect, download bundle, or delete`) }}</span></div>
      <WlErrorState v-if="packageTask.error.value" :title="t('包列表读取失败', 'Failed to load packages')" :message="packageTask.error.value" @retry="loadPackages" />
      <WlTable :columns="packageColumns" :rows="packages" row-key="sha256" :loading="packagesLoading" searchable :search-fields="['pluginId', 'version', 'sha256']" :page-size="15" :aria-label="t('已签名包', 'Signed packages')" :search-placeholder="t('搜索 Plugin、版本或摘要', 'Search plugin, version, or digest')" empty-icon="manifest" :empty-text="t('还没有已签名包', 'No signed packages yet')" :empty-description="t('构建成功后，在构建详情中签名并保存 manifest.wlm。', 'After a successful build, sign and save manifest.wlm from the build details page.')">
        <template #cell-downloadUrl="{ row }">
          <div class="wl-btn-row-tight">
            <WlButton variant="tonal" size="sm" icon="manifest" @click="inspectLocalPackage(row)">{{ t('检查', 'Inspect') }}</WlButton>
            <WlButton variant="outlined" size="sm" icon="download" :disabled="downloadTask.pending.value" @click="downloadPackage(row.sha256)">.wlm</WlButton>
            <WlButton variant="outlined" size="sm" icon="package" :disabled="bundleTask.pending.value" @click="downloadPackageBundle(row)">.zip</WlButton>
            <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.sha256" data-wl-tooltip-mono="true" :aria-label="t('复制 SHA-256', 'Copy SHA-256')" @click="copyText(row.sha256, 'Manifest SHA-256')" />
            <WlButton variant="text" size="sm" icon="delete" :aria-label="t('删除', 'Delete')" @click="deletePackage(row)" />
          </div>
        </template>
        <template #empty-action><WlButton variant="tonal" size="sm" to="/builds">{{ t('构建中心', 'Build Center') }}</WlButton></template>
      </WlTable>
    </section>

    <section v-else-if="activeTab === 'diff'" class="wl-card wl-card-spaced">
      <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('Manifest 对比 (Diff)', 'Manifest Diff') }}</h2><span class="wl-section-sub">{{ t('比较两份 manifest.wlm 的元数据、Profile 兼容集合与各目标产物大小变化。', 'Compare metadata, Profile compatibility sets, and target artifact size deltas between two manifests.') }}</span></div>
      <div class="wl-grid-2" style="margin: 12px 0;">
        <div class="wl-panel wl-stack">
          <strong>{{ t('对比已签名包', 'Compare local signed packages') }}</strong>
          <WlSelect v-model="diffLeftSha" :options="[{ label: t('选择基准包 (Left)', 'Select Left package'), value: '' }, ...packageOptions]" />
          <WlSelect v-model="diffRightSha" :options="[{ label: t('选择新版包 (Right)', 'Select Right package'), value: '' }, ...packageOptions]" />
          <WlButton variant="primary" size="sm" icon="sliders" :loading="diffShaTask.pending.value" :disabled="!diffLeftSha || !diffRightSha" @click="runDiffBySha">{{ t('对比已签名包', 'Diff packages') }}</WlButton>
        </div>
        <div class="wl-panel wl-stack">
          <strong>{{ t('上传两份 .wlm 文件对比', 'Upload two .wlm files') }}</strong>
          <WlFileDropzone v-model="diffLeftFile" accept=".wlm" icon="upload" :title="t('基准 manifest.wlm', 'Left manifest.wlm')" />
          <WlFileDropzone v-model="diffRightFile" accept=".wlm" icon="upload" :title="t('新版 manifest.wlm', 'Right manifest.wlm')" />
          <WlButton variant="primary" size="sm" icon="sliders" :loading="diffFileTask.pending.value" :disabled="!diffLeftFile || !diffRightFile" @click="runDiffByFiles">{{ t('上传并对比', 'Upload & diff') }}</WlButton>
        </div>
      </div>

      <div v-if="diffReport" class="wl-stack">
        <div class="wl-kpi-grid wl-kpi-grid-3">
          <WlKpiCard :label="t('Manifest 信封体积', 'Envelope delta')" icon="manifest" :value="`${diffReport.manifestSize.delta >= 0 ? '+' : ''}${formatBytes(diffReport.manifestSize.delta)}`" :sub="`${formatBytes(diffReport.manifestSize.left)} → ${formatBytes(diffReport.manifestSize.right)}`" />
          <WlKpiCard :label="t('引用产物总大小', 'Referenced artifacts delta')" icon="package" :value="`${diffReport.artifactSize.delta >= 0 ? '+' : ''}${formatBytes(diffReport.artifactSize.delta)}`" :sub="`${formatBytes(diffReport.artifactSize.left)} → ${formatBytes(diffReport.artifactSize.right)}`" />
          <WlKpiCard :label="t('Profile 变更', 'Profile changes')" icon="shield" :value="`+${diffReport.profiles.added.length} / -${diffReport.profiles.removed.length}`" :sub="t('新增 / 移除 Profile 数', 'Added / removed Profiles')" />
        </div>
        <WlTable :columns="[{ key: 'field', label: t('字段', 'Field') }, { key: 'left', label: 'Left' }, { key: 'right', label: 'Right' }, { key: 'changed', label: t('状态', 'Changed'), compact: true }]" :rows="diffReport.metadata" row-key="field">
          <template #cell-changed="{ row }"><WlBadge :variant="row.changed ? 'warning' : 'neutral'">{{ row.changed ? t('已变更', 'Changed') : t('一致', 'Same') }}</WlBadge></template>
        </WlTable>
        <WlTable :columns="[{ key: 'label', label: 'Target' }, { key: 'leftBytes', label: 'Left', align: 'right', format: (v) => formatBytes(v) }, { key: 'rightBytes', label: 'Right', align: 'right', format: (v) => formatBytes(v) }, { key: 'deltaBytes', label: t('变化', 'Delta'), align: 'right' }]" :rows="diffReport.targets" row-key="label">
          <template #cell-deltaBytes="{ row }"><span :class="row.deltaBytes > 0 ? 'wl-delta-pos' : row.deltaBytes < 0 ? 'wl-delta-neg' : ''">{{ row.deltaBytes >= 0 ? '+' : '' }}{{ formatBytes(row.deltaBytes) }}</span></template>
        </WlTable>
      </div>
    </section>

    <div v-else class="wl-stack-lg">
      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main">
            <h2 class="wl-section-title">{{ t('生成 Ed25519 签名密钥对', 'Generate Ed25519 keypair') }}</h2>
            <span class="wl-section-sub">{{ t('私钥种子仅在生成响应中展示一次，绝不写入服务端数据库；可选择自动信任派生公钥。', 'Private seed is displayed once and never saved in SQLite; optionally registers only the public key.') }}</span>
          </div>
          <WlBadge :variant="keysTask.data.value?.signingConfigured ? 'success' : 'warning'" dot>
            {{ keysTask.data.value?.signingConfigured ? t('服务端已配置签名密钥', 'Server signing key active') : t('服务端未配置签名密钥', 'No server signing key') }}
          </WlBadge>
        </div>
        <div class="wl-form-grid">
          <div class="wl-field"><label class="wl-field-label">{{ t('密钥备注标签（可选）', 'Key label (optional)') }}</label><WlInput v-model="genLabel" :placeholder="t('例如 Release Signing 2026', 'e.g. Release Signing 2026')" /></div>
          <div class="wl-field"><label class="wl-field-label">{{ t('信任设置', 'Trust option') }}</label><WlCheckbox v-model="genTrustPublic" :label="t('自动将生成的公钥加入可信公钥库', 'Add derived public key to trusted registry')" /></div>
        </div>
        <div class="wl-form-actions">
          <p>{{ t('生成后请安全保存 Private Seed 并通过 WASMLINE_UI_SIGNING_KEY 配置服务端。', 'Store the Private Seed safely and pass it via WASMLINE_UI_SIGNING_KEY.') }}</p>
          <WlButton variant="primary" icon="shield" :loading="genKeyTask.pending.value" @click="generateKeypair">{{ t('生成密钥对', 'Generate keypair') }}</WlButton>
        </div>
        <div v-if="generatedPair" class="wl-success-box" style="margin-top: 12px;">
          <div class="wl-spread">
            <strong>{{ t('已生成新密钥对（刷新页面后私钥不再可见）', 'New keypair generated (private seed will not be shown again)') }}</strong>
            <WlBadge variant="info">{{ generatedPair.keyId }}</WlBadge>
          </div>
          <dl class="wl-kv" style="margin-top: 8px;">
            <div class="wl-kv-item is-wide"><dt>{{ t('公钥 (Public Key Hex)', 'Public Key Hex') }}</dt><dd class="wl-inline-digest"><span class="wl-mono wl-break">{{ generatedPair.publicKeyHex }}</span><WlButton variant="text" size="sm" icon="copy" @click="copyText(generatedPair.publicKeyHex, 'Public key')" /></dd></div>
            <div class="wl-kv-item is-wide"><dt>{{ t('私钥种子 (Private Seed Hex)', 'Private Seed Hex') }}</dt><dd class="wl-inline-digest"><span class="wl-mono wl-break">{{ generatedPair.seedHex }}</span><WlButton variant="text" size="sm" icon="copy" @click="copyText(generatedPair.seedHex, 'Private seed')" /></dd></div>
            <div class="wl-kv-item is-wide"><dt>{{ t('环境变量配置示例', 'Environment variable snippet') }}</dt><dd class="wl-inline-digest"><code class="wl-mono wl-break">{{ generatedPair.envHint }}</code><WlButton variant="text" size="sm" icon="copy" @click="copyText(generatedPair.envHint, 'Env snippet')" /></dd></div>
          </dl>
        </div>
      </section>

      <section class="wl-card wl-card-spaced">
        <div class="wl-section-head">
          <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('可信公钥注册表', 'Trusted public key registry') }}</h2><span class="wl-section-sub">{{ t('用于验证本地与 GitHub 上的 manifest.wlm Ed25519 签名。', 'Used to verify Ed25519 signatures on local and GitHub manifests.') }}</span></div>
        </div>
        <div class="wl-form-grid" style="margin-bottom: 12px;">
          <div class="wl-field wl-span-2"><label class="wl-field-label">{{ t('Ed25519 公钥 (64 位 Hex)', 'Ed25519 Public Key (64-char hex)') }}</label><WlInput v-model="newKeyHex" placeholder="64-character hex public key" clearable /></div>
          <div class="wl-field"><label class="wl-field-label">{{ t('标签', 'Label') }}</label><WlInput v-model="newKeyLabel" :placeholder="t('例如 官方发布公钥', 'e.g. Official release key')" /></div>
          <div class="wl-field"><label class="wl-field-label">Key ID ({{ t('可选', 'optional') }})</label><WlInput v-model="newKeyId" placeholder="key-prod-1" /></div>
        </div>
        <div class="wl-form-actions" style="margin-bottom: 14px;">
          <span></span>
          <WlButton variant="tonal" icon="plus" :loading="addKeyTask.pending.value" :disabled="!newKeyHex.trim()" @click="addTrustedKey">{{ t('添加可信公钥', 'Add trusted key') }}</WlButton>
        </div>
        <WlTable :columns="keyColumns" :rows="trustedKeys" row-key="publicKeyHex" :loading="keysTask.pending.value" searchable :search-fields="['publicKeyHex', 'label', 'keyId']" :empty-text="t('尚未配置可信公钥', 'No trusted public keys configured')">
          <template #cell-source="{ row }"><WlBadge :variant="row.source === 'config' ? 'info' : 'neutral'">{{ row.source }}</WlBadge></template>
          <template #cell-actions="{ row }">
            <div class="wl-btn-row-tight">
              <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.publicKeyHex" data-wl-tooltip-mono="true" @click="copyText(row.publicKeyHex, 'Public key')" />
              <WlButton v-if="row.source === 'database'" variant="text" size="sm" icon="delete" @click="deleteTrustedKey(row.publicKeyHex)" />
            </div>
          </template>
        </WlTable>
      </section>
    </div>
  </WlVerticalTabs>

  <Transition name="wl-panel">
    <section v-if="githubResult && releaseRows.length" class="wl-card wl-card-spaced">
      <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('GitHub manifest 结果', 'GitHub manifest results') }}</h2><span class="wl-section-sub">{{ githubResult.owner || '—' }} / {{ githubResult.repo || '—' }}</span></div>
      <WlTable :columns="releaseColumns" :rows="releaseRows" row-key="tagName" :aria-label="t('GitHub manifest 结果', 'GitHub manifest results')">
        <template #cell-inspection="{ row }"><WlButton v-if="row.inspection" variant="tonal" size="sm" icon="manifest" @click="report = row.inspection">{{ t('查看报告', 'View report') }}</WlButton><WlBadge v-else variant="neutral">{{ t('未发现 manifest', 'No manifest found') }}</WlBadge></template>
      </WlTable>
    </section>
  </Transition>

  <Transition name="wl-panel">
    <div v-if="report" class="wl-stack-lg">
      <div class="wl-resource-notes">{{ t('已完成检查的来源：', 'Inspected source:') }}<span class="wl-break">{{ sourceLabel }}</span></div>
      <WlmReport :report="report" />
    </div>
  </Transition>
</template>
