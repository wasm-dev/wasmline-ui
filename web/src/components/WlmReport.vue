<script setup lang="ts">
import { computed, ref } from 'vue'
import { WlBadge, WlButton, WlChartCard, WlEmptyState, WlErrorState, WlKpiCard, WlTable, WlVerticalTabs, type TableColumn } from './ui'
import type { ManifestInspection, RuntimeContract } from '../api/types'
import { useClipboard } from '../composables/useClipboard'
import { createManifestArtifactChart, horizontalBars } from '../features/analysis/charts'
import { formatBytes, formatTime, shortHash } from '../utils/format'
import { t } from '../i18n'

const props = defineProps<{ report: ManifestInspection | null }>()
const copyText = useClipboard()
const activeTab = ref('metadata')
const signature = computed(() => props.report?.signature)
const composition = computed(() => props.report?.sizeComposition)
const known = computed(() => props.report?.compatibility?.knownProfileIds.length || 0)
const unknown = computed(() => props.report?.compatibility?.unknownProfileIds.length || 0)
const signatureBadge = computed(() => {
  const status = signature.value?.status
  return status === 'valid' ? { text: t('签名有效', 'Valid signature'), variant: 'success' as const }
    : status === 'invalid' ? { text: t('签名无效', 'Invalid signature'), variant: 'error' as const }
    : status === 'unknown_key' ? { text: t('未知公钥', 'Unknown public key'), variant: 'warning' as const }
    : { text: t('未验证', 'Unverified'), variant: 'neutral' as const }
})
function formatExecution(contract?: RuntimeContract) {
  if (!contract) return '—'
  const models = ['CORE_WASM', 'COMPONENT_MODEL']
  const protocols = ['WASMLINE_SERVICE', 'COMPONENT_EXPORT', 'RAW_EXPORT']
  const model = typeof contract.executionModel === 'number' ? models[contract.executionModel] || contract.executionModel : contract.executionModel
  const protocol = typeof contract.invocationProtocol === 'number' ? protocols[contract.invocationProtocol] || contract.invocationProtocol : contract.invocationProtocol
  return `${model} / ${protocol}${contract.exportName ? ` · ${contract.exportName}` : ''}`
}
const targetRows = computed(() => (props.report?.targets || []).flatMap((target) => (target.variants || []).map((variant) => ({
  format: target.format, label: target.label, variants: target.variants, profileIds: variant.aotCompatibilityProfileIds,
  sha256: variant.sha256, sizeBytes: variant.sizeBytes, compatible: variant.compatible,
}))))
const profileColumns = computed<TableColumn[]>(() => [
  { key: 'id', label: 'Profile ID', mono: true }, { key: 'artifactBackend', label: 'Backend' }, { key: 'wasmtimeVersion', label: 'Wasmtime' },
  { key: 'wasmtimeDistributionVersion', label: 'Distribution' },
  { key: 'known', label: 'Catalog', format: (value) => value ? t('已知', 'Known') : t('未知', 'Unknown') },
])
const targetColumns = computed<TableColumn[]>(() => [
  { key: 'format', label: t('格式', 'Format') }, { key: 'label', label: t('目标', 'Target') },
  { key: 'variants', label: t('变体数', 'Variants'), align: 'right', format: (value) => String(value?.length || 0) },
  { key: 'profileIds', label: 'Profile IDs', mono: true, format: (value) => (value || []).join(', ') },
  { key: 'sha256', label: 'SHA-256', mono: true, format: (value) => shortHash(value, 20) },
  { key: 'sizeBytes', label: t('大小', 'Size'), align: 'right', sortable: true, format: (value) => formatBytes(value) },
  { key: 'compatible', label: t('兼容性', 'Compatibility') },
])
const tabItems = computed(() => [
  { id: 'metadata', label: t('元数据', 'Metadata'), icon: 'manifest' },
  { id: 'profiles', label: 'Profiles', icon: 'shield', count: props.report?.profiles?.length || 0 },
  { id: 'targets', label: t('产物目标', 'Artifact targets'), icon: 'package', count: targetRows.value.length },
  { id: 'size', label: t('大小组成', 'Size composition'), icon: 'chart' },
])
const compositionParts = computed(() => {
  const value = composition.value
  return value ? [
    { name: t('引用产物', 'Referenced artifacts'), value: value.artifactBytes },
    { name: 'Manifest payload', value: value.payloadBytes },
    { name: t('签名', 'Signature'), value: value.signatureBytes },
    { name: t('其他信封字段', 'Other envelope fields'), value: value.otherBytes },
  ].filter((part) => part.value > 0) : []
})
const compositionOption = computed(() => horizontalBars(compositionParts.value))
const artifactOption = computed(() => createManifestArtifactChart(composition.value?.artifacts || [], props.report?.targets || []))
const manifestSizeSub = computed(() =>
  composition.value
    ? `payload ${formatBytes(composition.value.payloadBytes)} · ${t('签名', 'sig')} ${formatBytes(composition.value.signatureBytes)}`
    : t('Protobuf 签名信封', 'Protobuf signed envelope'),
)
</script>

<template>
  <WlEmptyState v-if="!report" icon="manifest" :title="t('尚未解析 manifest.wlm', 'No manifest.wlm parsed yet')" :description="t('上传本地文件或解析 GitHub 地址后，查看元数据、签名、产物与兼容信息。', 'Upload a local file or resolve a GitHub URL to view metadata, signature, artifacts, and compatibility.')" />
  <div v-else class="wl-stack-lg">
    <WlErrorState v-if="report.error || report.validationError" :title="t('Manifest 检查告警', 'Manifest inspection warning')" :message="report.error || report.validationError || ''" :show-retry="false" />
    <div class="wl-kpi-grid">
      <WlKpiCard :label="t('Manifest 文件大小', 'Manifest file size')" icon="file" :value="formatBytes(report.sizeBytes)" :sub="manifestSizeSub" />
      <WlKpiCard :label="t('签名状态', 'Signature status')" icon="shield" :sub="`${signature?.algorithm || t('未知算法', 'Unknown algorithm')} · format ${signature?.formatVersion ?? '—'}`"><template #value><WlBadge :variant="signatureBadge.variant" dot>{{ signatureBadge.text }}</WlBadge></template></WlKpiCard>
      <WlKpiCard :label="t('已知 / 声明 Profiles', 'Known / declared Profiles')" icon="layers" :value="report.manifest ? `${known} / ${known + unknown}` : '—'" :sub="report.manifest ? t(`未知 ${unknown}`, `Unknown ${unknown}`) : t('Manifest 尚未解析', 'Manifest not parsed')" />
      <WlKpiCard :label="t('引用产物', 'Referenced artifacts')" icon="package" :value="composition ? composition.artifactCount : '—'" :sub="composition ? formatBytes(composition.artifactBytes) : t('尚未解析产物', 'Artifacts not parsed')" />
      <WlKpiCard :label="t('结构校验', 'Structure validation')" icon="check" :sub="report.validationError || report.error || t('信封与 Manifest 结构检查', 'Envelope and Manifest structure check')"><template #value><WlBadge :variant="report.valid ? 'success' : 'error'" dot>{{ report.valid ? t('有效', 'Valid') : t('无效', 'Invalid') }}</WlBadge></template></WlKpiCard>
    </div>
    <WlVerticalTabs v-model="activeTab" :items="tabItems" storage-key="wl-report-tabs-collapsed" :aria-label="t('Manifest 报告视图', 'Manifest report views')">
      <section v-if="activeTab === 'metadata'" class="wl-card wl-card-spaced">
        <div class="wl-section-head-main"><h2 class="wl-section-title">{{ t('Manifest 元数据', 'Manifest metadata') }}</h2><span class="wl-section-sub">{{ report.manifest?.pluginId || t('未提供 pluginId', 'No pluginId provided') }}</span></div>
        <dl v-if="report.manifest" class="wl-kv">
          <dt>pluginId</dt><dd>{{ report.manifest.pluginId }}</dd>
          <dt>{{ t('版本 / versionCode', 'Version / versionCode') }}</dt><dd>{{ report.manifest.version }} · {{ report.manifest.versionCode }}</dd>
          <dt>{{ t('显示名称', 'Display name') }}</dt><dd>{{ report.manifest.displayName || '—' }}</dd>
          <dt>{{ t('作者', 'Author') }}</dt><dd>{{ report.manifest.author || '—' }}</dd>
          <dt>{{ t('描述', 'Description') }}</dt><dd>{{ report.manifest.description || '—' }}</dd>
          <dt>{{ t('构建时间', 'Build time') }}</dt><dd>{{ formatTime(report.manifest.buildTimestamp) }}</dd>
          <dt>{{ t('执行契约', 'Runtime contract') }}</dt><dd>{{ formatExecution(report.runtimeContract) }}</dd>
          <dt>{{ t('公钥 ID', 'Public key ID') }}</dt><dd>{{ signature?.publicKeyId || '—' }}</dd>
          <dt>{{ t('信封大小', 'Envelope size') }}</dt><dd>{{ formatBytes(signature?.envelopeSizeBytes) }}</dd>
          <dt>SHA-256</dt>
          <dd class="wl-inline-digest">
            <span class="wl-mono" :data-wl-tooltip="report.sha256" data-wl-tooltip-mono="true">{{ shortHash(report.sha256, 20) }}</span>
            <WlButton variant="text" size="sm" icon="copy" @click="copyText(report.sha256, 'Manifest SHA-256')">{{ t('复制', 'Copy') }}</WlButton>
          </dd>
        </dl>
        <WlEmptyState v-else compact icon="manifest" :title="t('没有可解析的 Manifest 元数据', 'No Manifest metadata to parse')" :description="t('检查文件格式和上面的校验告警。', 'Check the file format and the validation warning above.')" />
      </section>
      <section v-else-if="activeTab === 'profiles'" class="wl-card wl-card-spaced">
        <h2 class="wl-section-title">{{ t('声明的 Profiles', 'Declared Profiles') }}</h2>
        <WlTable :columns="profileColumns" :rows="report.profiles || []" row-key="id" searchable :page-size="15" aria-label="Manifest Profiles" :empty-text="t('没有声明 AOT Profiles', 'No AOT Profiles declared')" :empty-description="t('包可能仅引用原始 Wasm。', 'The package may only reference raw Wasm.')" />
      </section>
      <section v-else-if="activeTab === 'targets'" class="wl-card wl-card-spaced">
        <h2 class="wl-section-title">{{ t('产物目标与变体', 'Artifact targets and variants') }}</h2>
        <WlTable :columns="targetColumns" :rows="targetRows" searchable :page-size="15" :aria-label="t('Manifest 产物目标', 'Manifest artifact targets')" :search-placeholder="t('搜索目标、格式或 SHA-256', 'Search target, format, or SHA-256')" :empty-text="t('没有声明产物目标', 'No artifact targets declared')">
          <template #cell-sha256="{ row }">
            <WlButton variant="text" size="sm" icon="copy" :data-wl-tooltip="row.sha256" data-wl-tooltip-mono="true" @click.stop="copyText(row.sha256, 'SHA-256')">{{ shortHash(row.sha256, 14) }}</WlButton>
          </template>
          <template #cell-compatible="{ row }"><WlBadge :variant="row.compatible ? 'success' : 'warning'" dot>{{ row.compatible ? t('已知 Profile', 'Known Profile') : t('包含未知 Profile', 'Contains unknown Profile') }}</WlBadge></template>
        </WlTable>
      </section>
      <template v-else>
        <p class="wl-info-box">{{ t('引用产物是 Manifest 描述的外部文件，不包含在 .wlm 本体中；以下分别显示这些大小，不将它们当成 .wlm 文件占比。', 'Referenced artifacts are external files described by the Manifest and are not part of the .wlm file itself; sizes are listed separately rather than as a share of the .wlm file.') }}</p>
        <WlChartCard :title="t('Manifest 与引用产物大小', 'Manifest and referenced artifact sizes')" :subtitle="t('按服务端报告的字节数列出', 'Bytes as reported by the server')" :option="compositionOption" :empty="!compositionParts.length" height="260px" unit="bytes" />
        <WlChartCard :title="t('引用产物大小', 'Referenced artifact sizes')" :subtitle="t('按大小降序', 'Sorted by size, descending')" :option="artifactOption" :empty="!composition?.artifacts.length" height="300px" unit="bytes" />
      </template>
    </WlVerticalTabs>
  </div>
</template>
